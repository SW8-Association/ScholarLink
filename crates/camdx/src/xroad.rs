//! X-Road REST client for a CamDX security server.
//!
//! `GET {base}/r1/{instance}/{class}/{member}/{subsystem}/{service}?personal_id=…`
//! with `X-Road-Client`, `X-ScholarLink-Consent` and `X-Road-Request-Id`
//! headers. The response's `X-Road-Id` becomes the record's message id.

use std::time::Duration;

use async_trait::async_trait;
use reqwest::header::{HeaderMap, RETRY_AFTER};
use serde::de::DeserializeOwned;
use time::OffsetDateTime;
use uuid::Uuid;

use domain::{
    ConsentId, Enrollment, ExamResult, IdPoorRecord, Lookup, RecordKind, SourceRef,
    UnavailableReason,
};

use crate::wire::{
    BaciiResultResponse, BaciiWire, EnrollmentResponse, EnrollmentWire, HouseholdStatusResponse,
    HouseholdWire,
};
use crate::{
    DEFAULT_RETRY_AFTER_SECS, DataExchange, HEADER_CONSENT, HEADER_XROAD_CLIENT, HEADER_XROAD_ID,
    HEADER_XROAD_REQUEST_ID, Subject, XROAD_CLIENT_ID,
};

/// Settings for [`XRoadRestClient`].
#[derive(Debug, Clone)]
pub struct XRoadConfig {
    /// Security server base URL, e.g. `http://localhost:3001`.
    pub base_url: String,
    /// `X-Road-Client` value, e.g. `CAMDX-DEV/COM/SCHOLARLINK/APP`.
    pub client_id: String,
    /// Per-request timeout. A slow ministry becomes `Unavailable { Timeout }`.
    pub timeout: Duration,
}

impl XRoadConfig {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
            client_id: XROAD_CLIENT_ID.into(),
            timeout: Duration::from_secs(3),
        }
    }
}

/// The X-Road REST adapter.
#[derive(Debug, Clone)]
pub struct XRoadRestClient {
    http: reqwest::Client,
    config: XRoadConfig,
}

/// A provider body that says found / not found and carries a payload.
pub trait ProviderBody: DeserializeOwned {
    type Wire;
    fn into_parts(self) -> (bool, Option<Self::Wire>);
}

impl ProviderBody for HouseholdStatusResponse {
    type Wire = HouseholdWire;
    fn into_parts(self) -> (bool, Option<HouseholdWire>) {
        (self.found, self.household)
    }
}

impl ProviderBody for BaciiResultResponse {
    type Wire = BaciiWire;
    fn into_parts(self) -> (bool, Option<BaciiWire>) {
        (self.found, self.result)
    }
}

impl ProviderBody for EnrollmentResponse {
    type Wire = EnrollmentWire;
    fn into_parts(self) -> (bool, Option<EnrollmentWire>) {
        (self.found, self.enrollment)
    }
}

/// Why a call produced no answer, before it becomes `Lookup::Unavailable`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoAnswer {
    pub reason: UnavailableReason,
    pub retry_after_secs: Option<u32>,
}

impl NoAnswer {
    const fn bad_response() -> Self {
        Self {
            reason: UnavailableReason::BadResponse,
            retry_after_secs: None,
        }
    }
}

/// Maps an HTTP response (status, headers, body) to a domain lookup. Pure, so
/// every branch is unit-tested without a server.
pub fn map_response<B, T>(
    source: SourceRef,
    status: u16,
    headers: &HeaderMap,
    body: &[u8],
    fetched_at: OffsetDateTime,
) -> Lookup<T>
where
    B: ProviderBody,
    T: TryFrom<B::Wire>,
{
    let unavailable = |no: NoAnswer| Lookup::Unavailable {
        source: source.clone(),
        reason: no.reason,
        retry_after_secs: no.retry_after_secs,
    };
    let retry_after = || {
        headers
            .get(RETRY_AFTER)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.trim().parse::<u32>().ok())
            .or(Some(DEFAULT_RETRY_AFTER_SECS))
    };

    match status {
        200 => {}
        504 => {
            return unavailable(NoAnswer {
                reason: UnavailableReason::Timeout,
                retry_after_secs: retry_after(),
            });
        }
        429 | 500..=599 => {
            return unavailable(NoAnswer {
                reason: UnavailableReason::ServiceError,
                retry_after_secs: retry_after(),
            });
        }
        // 4xx: our request or our membership is wrong. Not the student's
        // fault, and not fixed by retrying soon.
        _ => return unavailable(NoAnswer::bad_response()),
    }

    let Some(xroad_id) = headers
        .get(HEADER_XROAD_ID)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned)
        .filter(|v| !v.is_empty())
    else {
        return unavailable(NoAnswer::bad_response());
    };
    let Ok(parsed) = serde_json::from_slice::<B>(body) else {
        return unavailable(NoAnswer::bad_response());
    };
    match parsed.into_parts() {
        (false, _) => Lookup::NotFound {
            source,
            fetched_at,
            xroad_id,
        },
        (true, Some(wire)) => match T::try_from(wire) {
            Ok(data) => Lookup::Verified {
                data,
                source,
                fetched_at,
                xroad_id,
            },
            Err(_) => unavailable(NoAnswer::bad_response()),
        },
        (true, None) => unavailable(NoAnswer::bad_response()),
    }
}

/// Maps a transport error (no HTTP response at all).
pub fn map_transport_error(err: &reqwest::Error) -> NoAnswer {
    NoAnswer {
        reason: if err.is_timeout() {
            UnavailableReason::Timeout
        } else {
            UnavailableReason::ServiceError
        },
        retry_after_secs: Some(DEFAULT_RETRY_AFTER_SECS),
    }
}

impl XRoadRestClient {
    pub fn new(config: XRoadConfig) -> Result<Self, reqwest::Error> {
        let http = reqwest::Client::builder()
            .timeout(config.timeout)
            .connect_timeout(config.timeout)
            .build()?;
        Ok(Self { http, config })
    }

    pub fn config(&self) -> &XRoadConfig {
        &self.config
    }

    async fn call<B, T>(
        &self,
        record: RecordKind,
        subject: &Subject,
        consent: &ConsentId,
        extra: &[(&str, String)],
    ) -> Lookup<T>
    where
        B: ProviderBody,
        T: TryFrom<B::Wire>,
    {
        let service = record.xroad_service();
        let source = record.default_source();
        let url = format!(
            "{}{}",
            self.config.base_url.trim_end_matches('/'),
            service.rest_path()
        );
        let request_id = Uuid::now_v7().to_string();
        let mut query: Vec<(&str, String)> =
            vec![("personal_id", subject.personal_id.expose().to_owned())];
        query.extend_from_slice(extra);

        let response = self
            .http
            .get(&url)
            .query(&query)
            .header(HEADER_XROAD_CLIENT, &self.config.client_id)
            .header(HEADER_CONSENT, consent.to_string())
            .header(HEADER_XROAD_REQUEST_ID, &request_id)
            .send()
            .await;

        let lookup = match response {
            Err(err) => {
                let no = map_transport_error(&err);
                Lookup::Unavailable {
                    source,
                    reason: no.reason,
                    retry_after_secs: no.retry_after_secs,
                }
            }
            Ok(resp) => {
                let status = resp.status().as_u16();
                let headers = resp.headers().clone();
                match resp.bytes().await {
                    Ok(body) => map_response::<B, T>(
                        source,
                        status,
                        &headers,
                        &body,
                        OffsetDateTime::now_utc(),
                    ),
                    Err(err) => {
                        let no = map_transport_error(&err);
                        Lookup::Unavailable {
                            source,
                            reason: no.reason,
                            retry_after_secs: no.retry_after_secs,
                        }
                    }
                }
            }
        };

        // Ids only: never the personal id or names.
        tracing::info!(
            service = %service.id(),
            request_id = %request_id,
            xroad_id = lookup.xroad_id().unwrap_or("-"),
            consent_id = %consent,
            outcome = ?lookup.state(),
            "camdx call"
        );
        lookup
    }
}

#[async_trait]
impl DataExchange for XRoadRestClient {
    async fn idpoor(&self, subject: &Subject, consent: &ConsentId) -> Lookup<IdPoorRecord> {
        self.call::<HouseholdStatusResponse, IdPoorRecord>(
            RecordKind::IdPoor,
            subject,
            consent,
            &[],
        )
        .await
    }

    async fn bacii(
        &self,
        subject: &Subject,
        consent: &ConsentId,
        exam_year: u16,
    ) -> Lookup<ExamResult> {
        self.call::<BaciiResultResponse, ExamResult>(
            RecordKind::BacII,
            subject,
            consent,
            &[("year", exam_year.to_string())],
        )
        .await
    }

    async fn enrollment(&self, subject: &Subject, consent: &ConsentId) -> Lookup<Enrollment> {
        self.call::<EnrollmentResponse, Enrollment>(RecordKind::Enrollment, subject, consent, &[])
            .await
    }

    async fn ping(&self) -> Result<(), String> {
        let url = format!("{}/healthz", self.config.base_url.trim_end_matches('/'));
        match self.http.get(url).send().await {
            Ok(r) if r.status().is_success() => Ok(()),
            Ok(r) => Err(format!("status {}", r.status().as_u16())),
            Err(e) if e.is_timeout() => Err("timeout".into()),
            Err(_) => Err("unreachable".into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wire::HouseholdWire;
    use domain::{LookupState, fixtures};
    use reqwest::header::HeaderValue;
    use time::macros::datetime;

    const AT: OffsetDateTime = datetime!(2026-12-12 03:42 UTC);

    fn headers(xroad_id: Option<&str>, retry_after: Option<&str>) -> HeaderMap {
        let mut h = HeaderMap::new();
        if let Some(id) = xroad_id {
            h.insert(HEADER_XROAD_ID, HeaderValue::from_str(id).unwrap());
        }
        if let Some(r) = retry_after {
            h.insert(RETRY_AFTER, HeaderValue::from_str(r).unwrap());
        }
        h
    }

    fn idpoor(status: u16, h: &HeaderMap, body: &str) -> Lookup<IdPoorRecord> {
        map_response::<HouseholdStatusResponse, IdPoorRecord>(
            RecordKind::IdPoor.default_source(),
            status,
            h,
            body.as_bytes(),
            AT,
        )
    }

    fn found_body() -> String {
        let rec = fixtures::sophea().evidence.idpoor.data().unwrap().clone();
        serde_json::to_string(&HouseholdStatusResponse {
            found: true,
            household: Some(HouseholdWire::from(&rec)),
        })
        .unwrap()
    }

    #[test]
    fn found_maps_to_verified_with_message_id() {
        let l = idpoor(200, &headers(Some("xr-1"), None), &found_body());
        assert_eq!(l.state(), LookupState::Verified);
        assert_eq!(l.xroad_id(), Some("xr-1"));
        assert_eq!(l.data(), fixtures::sophea().evidence.idpoor.data());
    }

    #[test]
    fn not_found_keeps_the_message_id() {
        let l = idpoor(200, &headers(Some("xr-2"), None), r#"{"found":false}"#);
        assert!(matches!(l, Lookup::NotFound { ref xroad_id, .. } if xroad_id == "xr-2"));
    }

    #[test]
    fn server_errors_are_retryable_unavailable() {
        let l = idpoor(503, &headers(None, Some("12")), "");
        assert_eq!(
            l,
            Lookup::Unavailable {
                source: RecordKind::IdPoor.default_source(),
                reason: UnavailableReason::ServiceError,
                retry_after_secs: Some(12)
            }
        );
        let l = idpoor(500, &headers(None, None), "");
        assert!(matches!(
            l,
            Lookup::Unavailable { reason: UnavailableReason::ServiceError, retry_after_secs: Some(s), .. } if s == DEFAULT_RETRY_AFTER_SECS
        ));
        let l = idpoor(504, &headers(None, None), "");
        assert!(matches!(
            l,
            Lookup::Unavailable {
                reason: UnavailableReason::Timeout,
                ..
            }
        ));
        let l = idpoor(429, &headers(None, Some("soon")), "");
        assert!(matches!(
            l,
            Lookup::Unavailable {
                reason: UnavailableReason::ServiceError,
                retry_after_secs: Some(5),
                ..
            }
        ));
    }

    #[test]
    fn client_errors_and_garbage_are_bad_responses() {
        for status in [400, 401, 403, 404] {
            let l = idpoor(status, &headers(Some("x"), None), "{}");
            assert!(
                matches!(
                    l,
                    Lookup::Unavailable {
                        reason: UnavailableReason::BadResponse,
                        retry_after_secs: None,
                        ..
                    }
                ),
                "{status}"
            );
        }
        let bad = |l: Lookup<IdPoorRecord>| {
            matches!(
                l,
                Lookup::Unavailable {
                    reason: UnavailableReason::BadResponse,
                    ..
                }
            )
        };
        assert!(
            bad(idpoor(200, &headers(None, None), &found_body())),
            "missing X-Road-Id"
        );
        assert!(bad(idpoor(200, &headers(Some("x"), None), "not json")));
        assert!(bad(idpoor(
            200,
            &headers(Some("x"), None),
            r#"{"found":true}"#
        )));
        let wrong = found_body().replace("ELIGIBLE", "SOMETHING");
        assert!(bad(idpoor(200, &headers(Some("x"), None), &wrong)));
    }
}
