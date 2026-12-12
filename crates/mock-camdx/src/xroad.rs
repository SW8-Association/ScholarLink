//! Simulated CamDX security server: X-Road REST paths and headers, realistic
//! latency, and failure injection.

use std::sync::Arc;
use std::time::Duration;

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use camdx::wire::{
    BaciiResultResponse, BaciiWire, EnrollmentResponse, EnrollmentWire, HouseholdStatusResponse,
    HouseholdWire, XRoadErrorBody,
};
use camdx::{HEADER_CONSENT, HEADER_XROAD_CLIENT, HEADER_XROAD_REQUEST_ID};
use domain::RecordKind;

use crate::AppState;
use crate::seed::{FailureMode, SeedPersona};

/// Query of a record service.
#[derive(Debug, Deserialize)]
pub struct RecordQuery {
    pub personal_id: Option<String>,
    pub year: Option<u16>,
    /// Failure injection for manual testing: `timeout | 503 | not_found`.
    pub fail: Option<String>,
    /// Latency override in milliseconds.
    pub latency_ms: Option<u64>,
}

fn header(name: &'static str) -> HeaderName {
    HeaderName::from_static(name)
}

fn header_value(v: &str) -> HeaderValue {
    HeaderValue::from_str(v).unwrap_or_else(|_| HeaderValue::from_static("-"))
}

/// Finds the record kind served at an X-Road service address.
fn service_for(path: &(String, String, String, String, String)) -> Option<RecordKind> {
    RecordKind::ALL.into_iter().find(|r| {
        let s = r.xroad_service();
        (
            s.instance,
            s.member_class,
            s.member_code,
            s.subsystem,
            s.service,
        ) == (
            path.0.as_str(),
            path.1.as_str(),
            path.2.as_str(),
            path.3.as_str(),
            path.4.as_str(),
        )
    })
}

/// An X-Road-level error (`X-Road-Error` header plus `{type, message}` body).
fn xroad_error(status: StatusCode, kind: &str, message: &str, request_id: &str) -> Response {
    let mut resp = (
        status,
        Json(XRoadErrorBody {
            kind: kind.to_owned(),
            message: message.to_owned(),
            detail: None,
        }),
    )
        .into_response();
    let h = resp.headers_mut();
    h.insert(header("x-road-error"), header_value(kind));
    h.insert(header("x-road-request-id"), header_value(request_id));
    resp
}

fn pick_latency(state: &AppState, query_override: Option<u64>) -> Duration {
    if let Some(ms) = query_override {
        return Duration::from_millis(ms.min(30_000));
    }
    let (lo, hi) = state.config.latency_ms;
    if hi <= lo {
        return Duration::from_millis(lo);
    }
    // Random enough for a demo, without another dependency.
    let span = u128::from(hi - lo + 1);
    let offset = u64::try_from(Uuid::new_v4().as_u128() % span).unwrap_or(0);
    Duration::from_millis(lo + offset)
}

/// Decides whether this call fails, consuming one failure from the persona's rule.
fn injected_failure(
    state: &AppState,
    record: RecordKind,
    persona: Option<&SeedPersona>,
    flag: Option<&str>,
) -> Option<FailureMode> {
    if state.is_down(record) {
        return Some(FailureMode::Unavailable);
    }
    if let Some(mode) = flag.and_then(FailureMode::from_flag) {
        return Some(mode);
    }
    let persona = persona?;
    let rule = persona.failures.get(&record)?;
    let used = state.take_failure(&persona.key, record);
    match rule.times {
        Some(times) if used >= times => None,
        _ => Some(rule.mode),
    }
}

fn found_body(
    record: RecordKind,
    persona: Option<&SeedPersona>,
    year: Option<u16>,
) -> serde_json::Value {
    let records = persona.map(|p| &p.records);
    let value = match record {
        RecordKind::IdPoor => {
            let household = records
                .and_then(|r| r.idpoor.as_ref())
                .map(HouseholdWire::from);
            serde_json::to_value(HouseholdStatusResponse {
                found: household.is_some(),
                household,
            })
        }
        RecordKind::BacII => {
            let result = records
                .and_then(|r| r.bacii.as_ref())
                .filter(|e| year.is_none_or(|y| y == e.exam_year))
                .map(BaciiWire::from);
            serde_json::to_value(BaciiResultResponse {
                found: result.is_some(),
                result,
            })
        }
        RecordKind::Enrollment => {
            let enrollment = records
                .and_then(|r| r.enrollment.as_ref())
                .map(EnrollmentWire::from);
            serde_json::to_value(EnrollmentResponse {
                found: enrollment.is_some(),
                enrollment,
            })
        }
    };
    value.unwrap_or(serde_json::Value::Null)
}

fn not_found_body() -> serde_json::Value {
    serde_json::json!({ "found": false })
}

/// A request that passed the security server's checks.
struct Validated<'a> {
    record: RecordKind,
    consent: Uuid,
    personal_id: &'a str,
}

/// The checks a security server makes before calling a provider: known
/// service, registered client, consent reference, subject.
fn validate<'a>(
    state: &AppState,
    path: &(String, String, String, String, String),
    query: &'a RecordQuery,
    headers: &HeaderMap,
    request_id: &str,
) -> Result<Validated<'a>, Response> {
    let Some(record) = service_for(path) else {
        return Err(xroad_error(
            StatusCode::NOT_FOUND,
            "Server.ServerProxy.UnknownService",
            "No such service is registered on this security server",
            request_id,
        ));
    };

    let client = headers
        .get(HEADER_XROAD_CLIENT)
        .and_then(|v| v.to_str().ok());
    if client != Some(state.config.xroad_client.as_str()) {
        return Err(xroad_error(
            StatusCode::UNAUTHORIZED,
            "Client.InvalidClientIdentifier",
            "Missing or unknown X-Road-Client header",
            request_id,
        ));
    }
    let consent = headers
        .get(HEADER_CONSENT)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| Uuid::parse_str(v).ok());
    let Some(consent) = consent else {
        return Err(xroad_error(
            StatusCode::FORBIDDEN,
            "Client.ConsentMissing",
            "X-ScholarLink-Consent must carry the consent id this request relies on",
            request_id,
        ));
    };
    let Some(personal_id) = query
        .personal_id
        .as_deref()
        .filter(|p| !p.trim().is_empty())
    else {
        return Err(xroad_error(
            StatusCode::BAD_REQUEST,
            "Client.InvalidRequest",
            "personal_id is required",
            request_id,
        ));
    };

    Ok(Validated {
        record,
        consent,
        personal_id,
    })
}

/// `GET /r1/{instance}/{member_class}/{member_code}/{subsystem}/{service}`
pub async fn record_service(
    State(state): State<Arc<AppState>>,
    Path(path): Path<(String, String, String, String, String)>,
    Query(query): Query<RecordQuery>,
    headers: HeaderMap,
) -> Response {
    let request_id = headers
        .get(HEADER_XROAD_REQUEST_ID)
        .and_then(|v| v.to_str().ok())
        .map_or_else(|| Uuid::now_v7().to_string(), str::to_owned);

    let Validated {
        record,
        consent,
        personal_id,
    } = match validate(&state, &path, &query, &headers, &request_id) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    let service = record.xroad_service();

    let persona = state.seed.persona_by_personal_id(personal_id);
    let xroad_id = Uuid::now_v7().to_string();
    let latency = pick_latency(&state, query.latency_ms);
    let failure = injected_failure(&state, record, persona, query.fail.as_deref());

    tokio::time::sleep(latency).await;

    let (status, body, outcome) = match failure {
        Some(FailureMode::Timeout) => {
            tokio::time::sleep(state.config.timeout_hang).await;
            tracing::info!(service = %service.id(), %request_id, consent_id = %consent, "camdx mock: timed out");
            return xroad_error(
                StatusCode::GATEWAY_TIMEOUT,
                "Server.ServerProxy.ServiceFailed.Timeout",
                "The provider did not answer in time",
                &request_id,
            );
        }
        Some(FailureMode::Unavailable) => {
            tracing::info!(service = %service.id(), %request_id, consent_id = %consent, "camdx mock: unavailable");
            let mut resp = xroad_error(
                StatusCode::SERVICE_UNAVAILABLE,
                "Server.ServerProxy.ServiceUnavailable",
                "The provider service is temporarily unavailable",
                &request_id,
            );
            resp.headers_mut().insert(
                axum::http::header::RETRY_AFTER,
                HeaderValue::from_static("5"),
            );
            return resp;
        }
        Some(FailureMode::NotFound) => (StatusCode::OK, not_found_body(), "not_found"),
        None => {
            let body = found_body(record, persona, query.year);
            let outcome = if body["found"] == serde_json::Value::Bool(true) {
                "found"
            } else {
                "not_found"
            };
            (StatusCode::OK, body, outcome)
        }
    };

    // Ids only in logs: no national id, no names.
    tracing::info!(
        service = %service.id(),
        %xroad_id,
        %request_id,
        consent_id = %consent,
        latency_ms = u64::try_from(latency.as_millis()).unwrap_or(u64::MAX),
        outcome,
        "camdx mock: answered"
    );

    let mut resp = (status, Json(body)).into_response();
    let h = resp.headers_mut();
    h.insert(header("x-road-id"), header_value(&xroad_id));
    h.insert(header("x-road-request-id"), header_value(&request_id));
    h.insert(
        header("x-road-client"),
        header_value(&state.config.xroad_client),
    );
    h.insert(header("x-road-service"), header_value(&service.id()));
    resp
}

/// Body of `GET /admin/state`.
#[derive(Debug, Serialize, Deserialize)]
pub struct AdminState {
    pub down: Vec<RecordKind>,
}

/// `POST /admin/reset`: clear failure counters, outages and pending codes.
pub async fn admin_reset(State(state): State<Arc<AppState>>) -> StatusCode {
    state.reset();
    tracing::info!("camdx mock: reset");
    StatusCode::NO_CONTENT
}

/// `POST /admin/services/{record}/{down|up}`: simulate a ministry outage (chaos demo).
pub async fn admin_toggle(
    State(state): State<Arc<AppState>>,
    Path((record, action)): Path<(String, String)>,
) -> Response {
    let Ok(record) = serde_json::from_value::<RecordKind>(serde_json::Value::String(record)) else {
        return (
            StatusCode::NOT_FOUND,
            "unknown record: use idpoor, bacii or enrollment",
        )
            .into_response();
    };
    match action.as_str() {
        "down" => state.set_down(record, true),
        "up" => state.set_down(record, false),
        _ => return (StatusCode::NOT_FOUND, "use /down or /up").into_response(),
    }
    tracing::info!(?record, %action, "camdx mock: service toggled");
    Json(AdminState {
        down: state.down_list(),
    })
    .into_response()
}

/// `GET /admin/state`
pub async fn admin_state(State(state): State<Arc<AppState>>) -> Json<AdminState> {
    Json(AdminState {
        down: state.down_list(),
    })
}
