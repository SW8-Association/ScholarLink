//! Government records fetched through CamDX, and the `Lookup` envelope that
//! says whether each one was verified, not found, unavailable or still pending.

use serde::{Deserialize, Serialize};
use time::{Date, OffsetDateTime};

use crate::text::LocalizedText;

/// The three records the MVP fetches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecordKind {
    /// IDPoor household status, Ministry of Planning.
    #[serde(rename = "idpoor")]
    IdPoor,
    /// BacII (Grade 12) exam result, MoEYS.
    #[serde(rename = "bacii")]
    BacII,
    /// University enrollment, the institution or MoEYS higher-education data.
    Enrollment,
}

impl RecordKind {
    /// Every record kind, in the order screens show them.
    pub const ALL: [RecordKind; 3] = [
        RecordKind::IdPoor,
        RecordKind::BacII,
        RecordKind::Enrollment,
    ];

    /// The government body that holds this record.
    pub const fn ministry(self) -> Ministry {
        match self {
            RecordKind::IdPoor => Ministry::Planning,
            RecordKind::BacII => Ministry::Education,
            RecordKind::Enrollment => Ministry::HigherEducation,
        }
    }

    /// The X-Road service this record is fetched from on CamDX.
    pub const fn xroad_service(self) -> XRoadService {
        match self {
            RecordKind::IdPoor => XRoadService::IDPOOR_HOUSEHOLD_STATUS,
            RecordKind::BacII => XRoadService::MOEYS_BACII_RESULT,
            RecordKind::Enrollment => XRoadService::MOEYS_HEI_ENROLLMENT,
        }
    }

    /// Default source: the record's ministry and X-Road service.
    pub fn default_source(self) -> SourceRef {
        SourceRef {
            record: self,
            ministry: self.ministry(),
            service: self.xroad_service().id(),
        }
    }
}

/// Government bodies that act as CamDX data providers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ministry {
    /// Ministry of Planning (IDPoor).
    Planning,
    /// Ministry of Education, Youth and Sport (BacII).
    Education,
    /// Higher-education institutions, through MoEYS.
    HigherEducation,
}

/// An X-Road service address: `{instance}/{member_class}/{member_code}/{subsystem}/{service}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct XRoadService {
    pub instance: &'static str,
    pub member_class: &'static str,
    pub member_code: &'static str,
    pub subsystem: &'static str,
    pub service: &'static str,
}

impl XRoadService {
    pub const IDPOOR_HOUSEHOLD_STATUS: Self = Self {
        instance: "CAMDX-DEV",
        member_class: "GOV",
        member_code: "MOP",
        subsystem: "IDPOOR",
        service: "household-status",
    };
    pub const MOEYS_BACII_RESULT: Self = Self {
        instance: "CAMDX-DEV",
        member_class: "GOV",
        member_code: "MOEYS",
        subsystem: "EXAM",
        service: "bacii-result",
    };
    pub const MOEYS_HEI_ENROLLMENT: Self = Self {
        instance: "CAMDX-DEV",
        member_class: "GOV",
        member_code: "MOEYS",
        subsystem: "HEI",
        service: "enrollment",
    };

    /// The REST path on a security server, e.g. `/r1/CAMDX-DEV/GOV/MOP/IDPOOR/household-status`.
    pub fn rest_path(&self) -> String {
        format!(
            "/r1/{}/{}/{}/{}/{}",
            self.instance, self.member_class, self.member_code, self.subsystem, self.service
        )
    }

    /// The identifier shown in the UI, e.g. `CAMDX-DEV/GOV/MOP/IDPOOR/household-status`.
    pub fn id(&self) -> String {
        format!(
            "{}/{}/{}/{}/{}",
            self.instance, self.member_class, self.member_code, self.subsystem, self.service
        )
    }
}

/// Where a record came from.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SourceRef {
    pub record: RecordKind,
    pub ministry: Ministry,
    /// Service identifier, e.g. `CAMDX-DEV/GOV/MOP/IDPOOR/household-status`.
    pub service: String,
}

/// IDPoor poverty level. Shown as a neutral fact: "Level 1", never "very poor".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PovertyLevel {
    Level1,
    Level2,
}

/// The IDPoor programme's own status for the household.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IdPoorStatus {
    /// Assessed and covered (sandbox: `ELIGIBLE`).
    Eligible,
    /// Assessment in progress (sandbox: `PENDING`).
    Pending,
    /// Assessed and not covered (sandbox: `NOT_ELIGIBLE`).
    NotEligible,
    /// The card has lapsed (sandbox: `EXPIRED`).
    Expired,
}

/// IDPoor household record (data minimised: no household roster).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdPoorRecord {
    pub household_id: String,
    pub status: IdPoorStatus,
    /// `None` when the source gives no level (the official CamDX sandbox doesn't).
    pub level: Option<PovertyLevel>,
    pub assessed_on: Option<Date>,
    pub valid_until: Date,
}

impl IdPoorRecord {
    /// Covered and not yet past `valid_until` on `today`.
    pub fn is_valid_on(&self, today: Date) -> bool {
        self.status == IdPoorStatus::Eligible && today <= self.valid_until
    }

    /// Lapsed, either by status or because `valid_until` has passed.
    pub fn is_expired_on(&self, today: Date) -> bool {
        self.status == IdPoorStatus::Expired
            || (self.status == IdPoorStatus::Eligible && today > self.valid_until)
    }
}

/// BacII overall grade. A is the best, F is a fail.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum BacIIGrade {
    A,
    B,
    C,
    D,
    E,
    F,
}

impl BacIIGrade {
    pub const ALL: [BacIIGrade; 6] = [Self::A, Self::B, Self::C, Self::D, Self::E, Self::F];

    /// True when this grade is the same as or better than `minimum`.
    pub fn meets(self, minimum: BacIIGrade) -> bool {
        self <= minimum
    }

    pub const fn is_pass(self) -> bool {
        !matches!(self, BacIIGrade::F)
    }

    pub const fn letter(self) -> &'static str {
        match self {
            Self::A => "A",
            Self::B => "B",
            Self::C => "C",
            Self::D => "D",
            Self::E => "E",
            Self::F => "F",
        }
    }
}

/// One subject line on a BacII result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubjectGrade {
    pub subject: LocalizedText,
    pub grade: BacIIGrade,
}

/// BacII exam result from MoEYS.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExamResult {
    pub exam_year: u16,
    pub candidate_number: String,
    pub grade: BacIIGrade,
    /// May be empty: the official sandbox only gives the overall grade.
    #[serde(default)]
    pub subjects: Vec<SubjectGrade>,
}

/// Enrollment status at the institution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EnrollmentStatus {
    Active,
    Deferred,
    Withdrawn,
}

/// University enrollment record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Enrollment {
    pub institution: LocalizedText,
    pub programme: LocalizedText,
    pub year_of_study: u8,
    pub status: EnrollmentStatus,
    /// e.g. `2026-2027`.
    pub academic_year: Option<String>,
}

/// Why a ministry service could not answer. Never the student's fault.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UnavailableReason {
    Timeout,
    ServiceError,
    /// Our circuit breaker is open for this service; we are not calling it.
    CircuitOpen,
    /// The service answered with something we could not read.
    BadResponse,
}

/// The result of asking CamDX for one record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Lookup<T> {
    /// Not asked yet, or the request is in flight.
    Pending { source: SourceRef },
    /// The ministry returned the record.
    Verified {
        data: T,
        source: SourceRef,
        #[serde(with = "time::serde::rfc3339")]
        fetched_at: OffsetDateTime,
        xroad_id: String,
    },
    /// The ministry answered: no record for this person.
    NotFound {
        source: SourceRef,
        #[serde(with = "time::serde::rfc3339")]
        fetched_at: OffsetDateTime,
        xroad_id: String,
    },
    /// The ministry could not answer. We retry; the student is not blamed.
    Unavailable {
        source: SourceRef,
        reason: UnavailableReason,
        /// Seconds until the next automatic retry, if one is scheduled.
        retry_after_secs: Option<u32>,
    },
}

/// The four states a Verified Record row can show.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LookupState {
    Pending,
    Verified,
    NotFound,
    Unavailable,
}

impl<T> Lookup<T> {
    /// A pending lookup against the record's default source.
    pub fn pending(record: RecordKind) -> Self {
        Lookup::Pending {
            source: record.default_source(),
        }
    }

    pub const fn source(&self) -> &SourceRef {
        match self {
            Lookup::Pending { source }
            | Lookup::Verified { source, .. }
            | Lookup::NotFound { source, .. }
            | Lookup::Unavailable { source, .. } => source,
        }
    }

    pub const fn state(&self) -> LookupState {
        match self {
            Lookup::Pending { .. } => LookupState::Pending,
            Lookup::Verified { .. } => LookupState::Verified,
            Lookup::NotFound { .. } => LookupState::NotFound,
            Lookup::Unavailable { .. } => LookupState::Unavailable,
        }
    }

    /// The verified data, if any.
    pub const fn data(&self) -> Option<&T> {
        match self {
            Lookup::Verified { data, .. } => Some(data),
            _ => None,
        }
    }

    /// The ministry gave a definite answer (verified or not found).
    pub const fn is_settled(&self) -> bool {
        matches!(self, Lookup::Verified { .. } | Lookup::NotFound { .. })
    }

    /// The X-Road message id, when the ministry answered.
    pub fn xroad_id(&self) -> Option<&str> {
        match self {
            Lookup::Verified { xroad_id, .. } | Lookup::NotFound { xroad_id, .. } => Some(xroad_id),
            _ => None,
        }
    }
}

/// Evidence for one application: one lookup per record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Evidence {
    pub idpoor: Lookup<IdPoorRecord>,
    pub exam: Lookup<ExamResult>,
    pub enrollment: Lookup<Enrollment>,
}

impl Default for Evidence {
    fn default() -> Self {
        Self::pending()
    }
}

impl Evidence {
    /// All three records not yet fetched.
    pub fn pending() -> Self {
        Self {
            idpoor: Lookup::pending(RecordKind::IdPoor),
            exam: Lookup::pending(RecordKind::BacII),
            enrollment: Lookup::pending(RecordKind::Enrollment),
        }
    }

    pub const fn state_of(&self, record: RecordKind) -> LookupState {
        match record {
            RecordKind::IdPoor => self.idpoor.state(),
            RecordKind::BacII => self.exam.state(),
            RecordKind::Enrollment => self.enrollment.state(),
        }
    }

    /// Every record has a definite answer from its ministry.
    pub fn is_settled(&self) -> bool {
        self.idpoor.is_settled() && self.exam.is_settled() && self.enrollment.is_settled()
    }

    /// Records still waiting for a ministry (pending or unavailable).
    pub fn unsettled(&self) -> Vec<RecordKind> {
        RecordKind::ALL
            .into_iter()
            .filter(|r| {
                !matches!(
                    self.state_of(*r),
                    LookupState::Verified | LookupState::NotFound
                )
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::{date, datetime};

    #[test]
    fn xroad_paths_follow_rest_convention() {
        assert_eq!(
            XRoadService::IDPOOR_HOUSEHOLD_STATUS.rest_path(),
            "/r1/CAMDX-DEV/GOV/MOP/IDPOOR/household-status"
        );
        assert_eq!(
            XRoadService::MOEYS_BACII_RESULT.rest_path(),
            "/r1/CAMDX-DEV/GOV/MOEYS/EXAM/bacii-result"
        );
        assert_eq!(
            XRoadService::MOEYS_HEI_ENROLLMENT.rest_path(),
            "/r1/CAMDX-DEV/GOV/MOEYS/HEI/enrollment"
        );
    }

    #[test]
    fn grade_ordering_meets_minimum() {
        assert!(BacIIGrade::A.meets(BacIIGrade::C));
        assert!(BacIIGrade::C.meets(BacIIGrade::C));
        assert!(!BacIIGrade::D.meets(BacIIGrade::C));
        assert!(!BacIIGrade::F.is_pass());
        assert!(BacIIGrade::E.is_pass());
    }

    #[test]
    fn idpoor_validity_uses_status_and_date() {
        let mut rec = IdPoorRecord {
            household_id: "HH-1".into(),
            status: IdPoorStatus::Eligible,
            level: Some(PovertyLevel::Level1),
            assessed_on: None,
            valid_until: date!(2027 - 03 - 31),
        };
        assert!(rec.is_valid_on(date!(2026 - 12 - 12)));
        assert!(!rec.is_expired_on(date!(2026 - 12 - 12)));
        assert!(rec.is_valid_on(date!(2027 - 03 - 31)));
        assert!(rec.is_expired_on(date!(2027 - 04 - 01)));
        rec.status = IdPoorStatus::Expired;
        assert!(!rec.is_valid_on(date!(2026 - 12 - 12)));
        assert!(rec.is_expired_on(date!(2026 - 12 - 12)));
        rec.status = IdPoorStatus::NotEligible;
        assert!(!rec.is_expired_on(date!(2028 - 01 - 01)));
    }

    #[test]
    fn lookup_serializes_with_state_tag() {
        let l: Lookup<ExamResult> = Lookup::NotFound {
            source: RecordKind::BacII.default_source(),
            fetched_at: datetime!(2026-12-12 10:42 +7),
            xroad_id: "x-1".into(),
        };
        let v = serde_json::to_value(&l).unwrap();
        assert_eq!(v["state"], "not_found");
        assert_eq!(v["source"]["record"], "bacii");
        assert_eq!(
            v["source"]["service"],
            "CAMDX-DEV/GOV/MOEYS/EXAM/bacii-result"
        );
        assert_eq!(v["fetched_at"], "2026-12-12T10:42:00+07:00");
    }

    #[test]
    fn evidence_unsettled_lists_pending_and_unavailable() {
        let mut ev = Evidence::pending();
        assert_eq!(ev.unsettled().len(), 3);
        ev.exam = Lookup::Unavailable {
            source: RecordKind::BacII.default_source(),
            reason: UnavailableReason::Timeout,
            retry_after_secs: Some(5),
        };
        assert!(!ev.is_settled());
        assert_eq!(ev.unsettled(), RecordKind::ALL.to_vec());
    }
}
