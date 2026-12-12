//! Student applications: create, edit, consent, verify, submit, read, timeline.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use domain::{
    ApplicationId, ApplicationStatus, Consent, DecisionId, DecisionOutcome, Declaration, EventId,
    EventKind, Evidence, LocalizedText, ProgramId, RecordKind, Role, UserId,
};

/// `POST /applications`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateApplicationRequest {
    pub program_id: ProgramId,
    #[serde(default)]
    pub declaration: Declaration,
}

/// `PATCH /applications/{id}` (Draft only). Absent fields are unchanged.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateApplicationRequest {
    #[serde(default)]
    pub declaration: Option<Declaration>,
}

/// `POST /applications/{id}/consent`. The purpose is always this
/// application's programme; expiry comes from the programme.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GrantConsentRequest {
    pub records: Vec<RecordKind>,
}

/// `202 Accepted` from `POST /applications/{id}/verify` and
/// `POST /review/applications/{id}/reverify`. Results arrive over SSE as
/// [`crate::ServerEvent::RecordResolved`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerifyResponse {
    pub application_id: ApplicationId,
    /// Records being fetched now.
    pub requested: Vec<RecordKind>,
}

/// `POST /applications/{id}/info` (stretch: reply to "request more info").
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvideInfoRequest {
    #[serde(default)]
    pub note: Option<String>,
}

/// A committee decision as shown to the student and the committee. The
/// reviewer is identified by role only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DecisionDto {
    pub id: DecisionId,
    pub outcome: DecisionOutcome,
    pub reason: String,
    pub decided_by_role: Role,
    #[serde(with = "time::serde::rfc3339")]
    pub decided_at: OffsetDateTime,
}

/// `GET /applications/{id}`, and the response of create, update and submit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApplicationDto {
    pub id: ApplicationId,
    pub program_id: ProgramId,
    pub program_name: LocalizedText,
    pub student_id: UserId,
    pub status: ApplicationStatus,
    pub declaration: Declaration,
    pub evidence: Evidence,
    /// The current consent, if one has been given.
    #[serde(default)]
    pub consent: Option<Consent>,
    #[serde(default)]
    pub latest_decision: Option<DecisionDto>,
    /// The committee's open question, when status is `needs_info`.
    #[serde(default)]
    pub info_request: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339::option", default)]
    pub submitted_at: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
    /// Optimistic-concurrency version; send it back as `expected_version`.
    pub version: i64,
}

/// One item of `GET /applications/{id}/timeline`, oldest first. Identical
/// for the student and the committee.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimelineEntry {
    pub id: EventId,
    #[serde(with = "time::serde::rfc3339")]
    pub at: OffsetDateTime,
    pub kind: EventKind,
    pub from: ApplicationStatus,
    pub to: ApplicationStatus,
    pub actor_role: Role,
}
