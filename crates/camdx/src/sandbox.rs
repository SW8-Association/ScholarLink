//! Adapter for the official CamDX Hackathon Sandbox API
//! (`https://sbh-api.tsc.gov.kh`, synthetic data, bearer-token auth).
//!
//! - IDPoor: person → `/moi/open-api/v1/people/{id}/households` →
//!   `/mop/open-api/v1/coverages?programme_code=IDPOOR&household_id=…`
//! - BacII and enrollment: `/moeys/open-api/v1/education-records?person_id=…&record_type=…`
//! - Institution names: `/moc/open-api/v1/organizations/{id}`
//!
//! The sandbox has no X-Road message ids, so the message reference is the
//! sandbox's own record reference, prefixed `sandbox/`.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

use async_trait::async_trait;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use time::{Date, OffsetDateTime};

use domain::{
    ConsentId, Enrollment, EnrollmentStatus, ExamResult, IdPoorRecord, LocalizedText, Lookup,
    Ministry, RecordKind, SourceRef, UnavailableReason,
};

use crate::wire::{grade, idpoor_status};
use crate::xroad::{NoAnswer, map_transport_error};
use crate::{DEFAULT_RETRY_AFTER_SECS, DataExchange, Subject};

/// Settings for [`SandboxClient`].
#[derive(Debug, Clone)]
pub struct SandboxConfig {
    pub base_url: String,
    /// `camdx_` followed by 32 characters. Never logged.
    pub token: String,
    pub timeout: Duration,
    /// National id → sandbox person id (`PERSON-0048`). A personal id that is
    /// already a sandbox person id is used as is.
    pub person_ids: HashMap<String, String>,
}

/// The sandbox adapter.
pub struct SandboxClient {
    http: reqwest::Client,
    config: SandboxConfig,
    org_names: Mutex<HashMap<String, String>>,
}

impl std::fmt::Debug for SandboxClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SandboxClient")
            .field("base_url", &self.config.base_url)
            .finish_non_exhaustive()
    }
}

// ---- Sandbox wire types (subset of the OpenAPI schemas) ----

#[derive(Debug, Deserialize)]
struct List<T> {
    items: Vec<T>,
}

#[derive(Debug, Deserialize)]
struct HouseholdItem {
    household_id: String,
}

/// `Coverage` schema.
#[derive(Debug, Clone, Deserialize)]
pub struct Coverage {
    pub id: String,
    pub programme_code: String,
    pub status: String,
    #[serde(default)]
    pub household_id: Option<String>,
    #[serde(default)]
    pub assessed_on: Option<Date>,
    #[serde(default)]
    pub valid_until: Option<Date>,
    #[serde(default)]
    pub program_record_ref: Option<String>,
}

/// `EducationRecord` schema.
#[derive(Debug, Clone, Deserialize)]
pub struct EducationRecord {
    pub id: String,
    pub record_type: String,
    pub institution_id: String,
    #[serde(default)]
    pub exam_ref: Option<String>,
    pub academic_year: String,
    pub result: String,
    #[serde(default)]
    pub grade: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Organization {
    legal_name: String,
}

/// The record answer before it becomes a `Lookup`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mapped<T> {
    Found { data: T, reference: String },
    NotFound { reference: String },
    Bad,
}

fn source(record: RecordKind, resource: &str) -> SourceRef {
    SourceRef {
        record,
        ministry: match record {
            RecordKind::IdPoor => Ministry::Planning,
            RecordKind::BacII => Ministry::Education,
            RecordKind::Enrollment => Ministry::HigherEducation,
        },
        service: format!("CAMDX-SANDBOX/{resource}"),
    }
}

fn end_year(academic_year: &str) -> Option<u16> {
    academic_year.rsplit('-').next()?.parse().ok()
}

/// Picks the household's IDPoor coverage and maps it.
pub fn map_idpoor(coverages: &[Coverage]) -> Mapped<IdPoorRecord> {
    let Some(c) = coverages
        .iter()
        .filter(|c| c.programme_code == "IDPOOR")
        .max_by_key(|c| c.assessed_on)
    else {
        return Mapped::NotFound {
            reference: "no-idpoor-coverage".into(),
        };
    };
    let reference = c.program_record_ref.clone().unwrap_or_else(|| c.id.clone());
    if c.status == "UNKNOWN" {
        return Mapped::NotFound { reference };
    }
    let (Ok(status), Some(valid_until), Some(household_id)) = (
        idpoor_status(&c.status),
        c.valid_until,
        c.household_id.clone(),
    ) else {
        return Mapped::Bad;
    };
    Mapped::Found {
        data: IdPoorRecord {
            household_id,
            status,
            // The sandbox does not publish Level 1 / Level 2.
            level: None,
            assessed_on: c.assessed_on,
            valid_until,
        },
        reference,
    }
}

/// Picks the BacII record for `exam_year` and maps it.
pub fn map_bacii(records: &[EducationRecord], exam_year: u16) -> Mapped<ExamResult> {
    let Some(r) = records
        .iter()
        .find(|r| r.record_type == "BACII" && end_year(&r.academic_year) == Some(exam_year))
    else {
        return Mapped::NotFound {
            reference: format!("no-bacii-{exam_year}"),
        };
    };
    let letter = match (&r.grade, r.result.as_str()) {
        (Some(g), _) => grade(g),
        (None, "FAIL") => Ok(domain::BacIIGrade::F),
        (None, _) => return Mapped::Bad,
    };
    let Ok(letter) = letter else {
        return Mapped::Bad;
    };
    Mapped::Found {
        data: ExamResult {
            exam_year,
            candidate_number: r.exam_ref.clone().unwrap_or_else(|| r.id.clone()),
            grade: letter,
            subjects: Vec::new(),
        },
        reference: r.id.clone(),
    }
}

/// Picks the latest enrollment record and maps it. `institution_name` turns
/// an `ORGANIZATION-…` id into a name.
pub fn map_enrollment(
    records: &[EducationRecord],
    institution_name: impl Fn(&str) -> String,
) -> Mapped<Enrollment> {
    let Some(r) = records
        .iter()
        .filter(|r| r.record_type == "ENROLLMENT")
        .max_by(|a, b| a.academic_year.cmp(&b.academic_year))
    else {
        return Mapped::NotFound {
            reference: "no-enrollment".into(),
        };
    };
    let status = match r.result.as_str() {
        "ENROLLED" => EnrollmentStatus::Active,
        "NOT_ENROLLED" => EnrollmentStatus::Withdrawn,
        "UNKNOWN" => {
            return Mapped::NotFound {
                reference: r.id.clone(),
            };
        }
        _ => return Mapped::Bad,
    };
    let name = institution_name(&r.institution_id);
    Mapped::Found {
        data: Enrollment {
            institution: LocalizedText::new("", name),
            // Not published by the sandbox: empty text and year 0 mean "not provided".
            programme: LocalizedText::new("", ""),
            year_of_study: 0,
            status,
            academic_year: Some(r.academic_year.clone()),
        },
        reference: r.id.clone(),
    }
}

fn to_lookup<T>(mapped: Mapped<T>, source: SourceRef) -> Lookup<T> {
    let fetched_at = OffsetDateTime::now_utc();
    match mapped {
        Mapped::Found { data, reference } => Lookup::Verified {
            data,
            source,
            fetched_at,
            xroad_id: format!("sandbox/{reference}"),
        },
        Mapped::NotFound { reference } => Lookup::NotFound {
            source,
            fetched_at,
            xroad_id: format!("sandbox/{reference}"),
        },
        Mapped::Bad => Lookup::Unavailable {
            source,
            reason: UnavailableReason::BadResponse,
            retry_after_secs: None,
        },
    }
}

fn unavailable<T>(no: NoAnswer, source: SourceRef) -> Lookup<T> {
    Lookup::Unavailable {
        source,
        reason: no.reason,
        retry_after_secs: no.retry_after_secs,
    }
}

impl SandboxClient {
    pub fn new(config: SandboxConfig) -> Result<Self, reqwest::Error> {
        let http = reqwest::Client::builder()
            .timeout(config.timeout)
            .connect_timeout(config.timeout)
            .build()?;
        Ok(Self {
            http,
            config,
            org_names: Mutex::new(HashMap::new()),
        })
    }

    fn person_id(&self, subject: &Subject) -> Option<String> {
        let raw = subject.personal_id.expose();
        if let Some(mapped) = self.config.person_ids.get(raw) {
            return Some(mapped.clone());
        }
        raw.starts_with("PERSON-").then(|| raw.to_owned())
    }

    /// GET a sandbox path. `Ok(None)` is a 404.
    async fn get<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, &str)],
    ) -> Result<Option<T>, NoAnswer> {
        let url = format!("{}{path}", self.config.base_url.trim_end_matches('/'));
        let resp = self
            .http
            .get(url)
            .query(query)
            .bearer_auth(&self.config.token)
            .send()
            .await
            .map_err(|e| map_transport_error(&e))?;
        let status = resp.status().as_u16();
        match status {
            200 => resp.json::<T>().await.map(Some).map_err(|_| NoAnswer {
                reason: UnavailableReason::BadResponse,
                retry_after_secs: None,
            }),
            404 => Ok(None),
            429 | 500..=599 => Err(NoAnswer {
                reason: if status == 504 {
                    UnavailableReason::Timeout
                } else {
                    UnavailableReason::ServiceError
                },
                retry_after_secs: Some(DEFAULT_RETRY_AFTER_SECS),
            }),
            _ => {
                tracing::warn!(status, path, "camdx sandbox rejected the request");
                Err(NoAnswer {
                    reason: UnavailableReason::BadResponse,
                    retry_after_secs: None,
                })
            }
        }
    }

    async fn education_records(
        &self,
        person: &str,
        record_type: &str,
    ) -> Result<Vec<EducationRecord>, NoAnswer> {
        Ok(self
            .get::<List<EducationRecord>>(
                "/moeys/open-api/v1/education-records",
                &[("person_id", person), ("record_type", record_type)],
            )
            .await?
            .map(|l| l.items)
            .unwrap_or_default())
    }

    async fn institution_name(&self, org_id: &str) -> String {
        if let Ok(cache) = self.org_names.lock() {
            if let Some(name) = cache.get(org_id) {
                return name.clone();
            }
        }
        let name = match self
            .get::<Organization>(&format!("/moc/open-api/v1/organizations/{org_id}"), &[])
            .await
        {
            Ok(Some(org)) => org.legal_name,
            _ => org_id.to_owned(),
        };
        if let Ok(mut cache) = self.org_names.lock() {
            cache.insert(org_id.to_owned(), name.clone());
        }
        name
    }

    fn not_matched<T>(source: SourceRef) -> Lookup<T> {
        to_lookup(
            Mapped::NotFound {
                reference: "no-person-match".into(),
            },
            source,
        )
    }
}

#[async_trait]
impl DataExchange for SandboxClient {
    async fn idpoor(&self, subject: &Subject, consent: &ConsentId) -> Lookup<IdPoorRecord> {
        let src = source(RecordKind::IdPoor, "MOP/coverages");
        let Some(person) = self.person_id(subject) else {
            return Self::not_matched(src);
        };
        tracing::info!(consent_id = %consent, "camdx sandbox call: idpoor");
        let households = match self
            .get::<List<HouseholdItem>>(
                &format!("/moi/open-api/v1/people/{person}/households"),
                &[],
            )
            .await
        {
            Ok(Some(l)) => l.items,
            Ok(None) => Vec::new(),
            Err(no) => return unavailable(no, src),
        };
        let mut coverages = Vec::new();
        for h in &households {
            match self
                .get::<List<Coverage>>(
                    "/mop/open-api/v1/coverages",
                    &[
                        ("programme_code", "IDPOOR"),
                        ("household_id", &h.household_id),
                    ],
                )
                .await
            {
                Ok(Some(l)) => coverages.extend(l.items),
                Ok(None) => {}
                Err(no) => return unavailable(no, src),
            }
        }
        to_lookup(map_idpoor(&coverages), src)
    }

    async fn bacii(
        &self,
        subject: &Subject,
        consent: &ConsentId,
        exam_year: u16,
    ) -> Lookup<ExamResult> {
        let src = source(RecordKind::BacII, "MOEYS/education-records");
        let Some(person) = self.person_id(subject) else {
            return Self::not_matched(src);
        };
        tracing::info!(consent_id = %consent, "camdx sandbox call: bacii");
        match self.education_records(&person, "BACII").await {
            Ok(records) => to_lookup(map_bacii(&records, exam_year), src),
            Err(no) => unavailable(no, src),
        }
    }

    async fn enrollment(&self, subject: &Subject, consent: &ConsentId) -> Lookup<Enrollment> {
        let src = source(RecordKind::Enrollment, "MOEYS/education-records");
        let Some(person) = self.person_id(subject) else {
            return Self::not_matched(src);
        };
        tracing::info!(consent_id = %consent, "camdx sandbox call: enrollment");
        let records = match self.education_records(&person, "ENROLLMENT").await {
            Ok(records) => records,
            Err(no) => return unavailable(no, src),
        };
        let mut names = HashMap::new();
        for r in &records {
            if !names.contains_key(&r.institution_id) {
                let name = self.institution_name(&r.institution_id).await;
                names.insert(r.institution_id.clone(), name);
            }
        }
        let mapped = map_enrollment(&records, |id| {
            names.get(id).cloned().unwrap_or_else(|| id.to_owned())
        });
        to_lookup(mapped, src)
    }

    async fn ping(&self) -> Result<(), String> {
        match self
            .get::<serde_json::Value>("/moi/open-api/v1/people", &[("limit", "1")])
            .await
        {
            Ok(Some(_)) => Ok(()),
            Ok(None) => Err("not found".into()),
            Err(no) => Err(format!("{:?}", no.reason)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::IdPoorStatus;
    use time::macros::date;

    fn coverages() -> Vec<Coverage> {
        serde_json::from_str(
            r#"[
              {"id":"COVERAGE-0001","programme_code":"IDPOOR","household_id":"HOUSEHOLD-0001","status":"ELIGIBLE","assessed_on":"2026-11-25","valid_until":"2027-11-25","source_owner_id":"ORGANIZATION-0005","program_record_ref":"COVERAGE-REF-0001","basis":"HOUSEHOLD_ASSESSMENT"},
              {"id":"COVERAGE-0004","programme_code":"FAMILY_PACKAGE","household_id":"HOUSEHOLD-0001","status":"ELIGIBLE","assessed_on":"2026-11-25","valid_until":"2027-11-25","source_owner_id":"ORGANIZATION-0008","program_record_ref":"COVERAGE-REF-0004","basis":"FAMILY_BENEFIT_ASSESSMENT"}
            ]"#,
        )
        .unwrap()
    }

    fn education() -> Vec<EducationRecord> {
        serde_json::from_str(
            r#"[
              {"id":"EDUCATION-RECORD-0001","person_id":"PERSON-0048","record_type":"BACII","institution_id":"ORGANIZATION-0002","exam_ref":"EXAM-0001","academic_year":"2025-2026","result":"PASS","grade":"B","source_owner_id":"ORGANIZATION-0002","record_authority_id":"ORGANIZATION-0002"},
              {"id":"EDUCATION-RECORD-0002","person_id":"PERSON-0048","record_type":"ENROLLMENT","institution_id":"ORGANIZATION-0002","academic_year":"2025-2026","result":"ENROLLED","source_owner_id":"ORGANIZATION-0002","record_authority_id":"ORGANIZATION-0002"}
            ]"#,
        )
        .unwrap()
    }

    #[test]
    fn idpoor_coverage_maps_without_a_level() {
        let Mapped::Found { data, reference } = map_idpoor(&coverages()) else {
            panic!("expected found");
        };
        assert_eq!(reference, "COVERAGE-REF-0001");
        assert_eq!(data.status, IdPoorStatus::Eligible);
        assert_eq!(data.level, None);
        assert_eq!(data.valid_until, date!(2027 - 11 - 25));
        assert_eq!(data.household_id, "HOUSEHOLD-0001");
    }

    #[test]
    fn idpoor_without_coverage_or_unknown_is_not_found() {
        let only_family: Vec<Coverage> = coverages()
            .into_iter()
            .filter(|c| c.programme_code != "IDPOOR")
            .collect();
        assert!(matches!(map_idpoor(&only_family), Mapped::NotFound { .. }));
        let mut unknown = coverages();
        unknown[0].status = "UNKNOWN".into();
        assert!(matches!(map_idpoor(&unknown), Mapped::NotFound { .. }));
        let mut expired = coverages();
        expired[0].status = "EXPIRED".into();
        assert!(matches!(
            map_idpoor(&expired),
            Mapped::Found {
                data: IdPoorRecord {
                    status: IdPoorStatus::Expired,
                    ..
                },
                ..
            }
        ));
        let mut broken = coverages();
        broken[0].valid_until = None;
        assert_eq!(map_idpoor(&broken), Mapped::Bad);
    }

    #[test]
    fn bacii_maps_by_exam_year() {
        let Mapped::Found { data, .. } = map_bacii(&education(), 2026) else {
            panic!("expected found");
        };
        assert_eq!(data.grade, domain::BacIIGrade::B);
        assert_eq!(data.candidate_number, "EXAM-0001");
        assert_eq!(data.subjects, vec![]);
        assert!(matches!(
            map_bacii(&education(), 2025),
            Mapped::NotFound { .. }
        ));
        let mut failed = education();
        failed[0].grade = None;
        failed[0].result = "FAIL".into();
        assert!(matches!(
            map_bacii(&failed, 2026),
            Mapped::Found {
                data: ExamResult {
                    grade: domain::BacIIGrade::F,
                    ..
                },
                ..
            }
        ));
    }

    #[test]
    fn enrollment_maps_status_and_institution_name() {
        let Mapped::Found { data, .. } = map_enrollment(&education(), |_| {
            "Ministry of Education, Youth and Sport".into()
        }) else {
            panic!("expected found");
        };
        assert_eq!(data.status, EnrollmentStatus::Active);
        assert_eq!(
            data.institution.en,
            "Ministry of Education, Youth and Sport"
        );
        assert_eq!(data.year_of_study, 0);
        let mut not = education();
        not[1].result = "NOT_ENROLLED".into();
        assert!(matches!(
            map_enrollment(&not, str::to_owned),
            Mapped::Found {
                data: Enrollment {
                    status: EnrollmentStatus::Withdrawn,
                    ..
                },
                ..
            }
        ));
        not[1].result = "UNKNOWN".into();
        assert!(matches!(
            map_enrollment(&not, str::to_owned),
            Mapped::NotFound { .. }
        ));
        assert!(matches!(
            map_enrollment(&[], str::to_owned),
            Mapped::NotFound { .. }
        ));
    }

    /// Live check against the official sandbox. Needs `CAMDX_SANDBOX_TOKEN`:
    /// `cargo test -p camdx -- --ignored sandbox_live`
    #[tokio::test]
    #[ignore = "calls the live CamDX sandbox; needs CAMDX_SANDBOX_TOKEN"]
    async fn sandbox_live() {
        let token = std::env::var("CAMDX_SANDBOX_TOKEN").expect("CAMDX_SANDBOX_TOKEN");
        let client = SandboxClient::new(SandboxConfig {
            base_url: std::env::var("CAMDX_SANDBOX_BASE_URL")
                .unwrap_or_else(|_| "https://sbh-api.tsc.gov.kh".into()),
            token,
            timeout: Duration::from_secs(15),
            person_ids: HashMap::new(),
        })
        .unwrap();
        let subject = Subject::new(domain::PersonalId::new("PERSON-0048"));
        let consent = ConsentId(uuid::Uuid::now_v7());
        assert!(client.ping().await.is_ok());
        let exam = client.bacii(&subject, &consent, 2026).await;
        assert_eq!(exam.state(), domain::LookupState::Verified, "{exam:?}");
        let enr = client.enrollment(&subject, &consent).await;
        assert_eq!(enr.state(), domain::LookupState::Verified, "{enr:?}");
        let idp = client.idpoor(&subject, &consent).await;
        assert_ne!(idp.state(), domain::LookupState::Unavailable, "{idp:?}");
    }
}
