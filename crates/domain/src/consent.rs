//! Consent for each record and purpose. Every CamDX call needs a consent that
//! covers the record, is in force, and has not been revoked.

use serde::{Deserialize, Serialize};
use thiserror::Error;
use time::OffsetDateTime;

use crate::ids::{ApplicationId, ConsentId, ProgramId, UserId};
use crate::records::RecordKind;

/// What the data will be used for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Purpose {
    /// Assessing one application to one scholarship programme, and nothing else.
    ScholarshipApplication { program_id: ProgramId },
}

/// How consent was captured.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ConsentChannel {
    /// The student, signed in with CamDigiKey.
    #[serde(rename = "self")]
    SelfService,
    /// An officer at a school, university or commune, with the student present.
    Assisted { officer_id: UserId },
}

/// A consent record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Consent {
    pub id: ConsentId,
    pub application_id: ApplicationId,
    pub student_id: UserId,
    pub records: Vec<RecordKind>,
    pub purpose: Purpose,
    #[serde(with = "time::serde::rfc3339")]
    pub granted_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub expires_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339::option", default)]
    pub revoked_at: Option<OffsetDateTime>,
    pub channel: ConsentChannel,
}

/// Why a consent does not permit a CamDX call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConsentError {
    #[error("consent was revoked")]
    Revoked,
    #[error("consent has expired")]
    Expired,
    #[error("consent is not yet in force")]
    NotYetValid,
    #[error("consent does not cover this record")]
    RecordNotCovered,
    #[error("consent belongs to a different application")]
    WrongApplication,
}

impl Consent {
    /// Whether this consent permits fetching `record` for `application` at `now`.
    pub fn permits(
        &self,
        application: ApplicationId,
        record: RecordKind,
        now: OffsetDateTime,
    ) -> Result<(), ConsentError> {
        if self.application_id != application {
            return Err(ConsentError::WrongApplication);
        }
        if self.revoked_at.is_some_and(|at| at <= now) {
            return Err(ConsentError::Revoked);
        }
        if now < self.granted_at {
            return Err(ConsentError::NotYetValid);
        }
        if now >= self.expires_at {
            return Err(ConsentError::Expired);
        }
        if !self.records.contains(&record) {
            return Err(ConsentError::RecordNotCovered);
        }
        Ok(())
    }

    /// In force at `now` (not revoked, not expired).
    pub fn is_active(&self, now: OffsetDateTime) -> bool {
        self.revoked_at.is_none_or(|at| at > now) && self.granted_at <= now && now < self.expires_at
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::datetime;
    use uuid::Uuid;

    fn consent() -> Consent {
        Consent {
            id: ConsentId(Uuid::from_u128(1)),
            application_id: ApplicationId(Uuid::from_u128(2)),
            student_id: UserId(Uuid::from_u128(3)),
            records: vec![RecordKind::IdPoor, RecordKind::BacII],
            purpose: Purpose::ScholarshipApplication {
                program_id: ProgramId(Uuid::from_u128(4)),
            },
            granted_at: datetime!(2026-12-12 10:00 +7),
            expires_at: datetime!(2027-03-31 00:00 +7),
            revoked_at: None,
            channel: ConsentChannel::SelfService,
        }
    }

    #[test]
    fn permits_covered_record_while_in_force() {
        let c = consent();
        let now = datetime!(2026-12-12 10:42 +7);
        assert_eq!(c.permits(c.application_id, RecordKind::IdPoor, now), Ok(()));
        assert!(c.is_active(now));
    }

    #[test]
    fn rejects_uncovered_expired_revoked_and_foreign() {
        let mut c = consent();
        let now = datetime!(2026-12-12 10:42 +7);
        assert_eq!(
            c.permits(c.application_id, RecordKind::Enrollment, now),
            Err(ConsentError::RecordNotCovered)
        );
        assert_eq!(
            c.permits(ApplicationId(Uuid::from_u128(99)), RecordKind::IdPoor, now),
            Err(ConsentError::WrongApplication)
        );
        assert_eq!(
            c.permits(
                c.application_id,
                RecordKind::IdPoor,
                datetime!(2027-03-31 00:00 +7)
            ),
            Err(ConsentError::Expired)
        );
        assert_eq!(
            c.permits(
                c.application_id,
                RecordKind::IdPoor,
                datetime!(2026-12-12 09:00 +7)
            ),
            Err(ConsentError::NotYetValid)
        );
        c.revoked_at = Some(datetime!(2026-12-12 10:30 +7));
        assert_eq!(
            c.permits(c.application_id, RecordKind::IdPoor, now),
            Err(ConsentError::Revoked)
        );
        assert!(!c.is_active(now));
    }

    #[test]
    fn self_channel_serializes_as_self() {
        let v = serde_json::to_value(ConsentChannel::SelfService).unwrap();
        assert_eq!(v["kind"], "self");
    }
}
