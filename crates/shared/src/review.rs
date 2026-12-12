//! Committee review: the queue, the detail view and decisions.

use serde::{Deserialize, Serialize};
use time::{Date, OffsetDateTime};

use domain::{
    ApplicationId, ApplicationStatus, Command, DecisionOutcome, Evaluation, Evidence, Flag,
    FlagKind, LocalizedText, LookupState, PersonName, PriorityBand, ProgramId, RecordKind, UserId,
};

use crate::applications::{ApplicationDto, DecisionDto, TimelineEntry};

/// Queue ordering.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QueueSort {
    /// Highest priority first, then oldest submission first.
    #[default]
    Priority,
    SubmittedOldest,
    SubmittedNewest,
    Name,
}

/// Query of `GET /review/applications?program=&status=&flag=&q=&sort=`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueueQuery {
    #[serde(default)]
    pub program: Option<ProgramId>,
    #[serde(default)]
    pub status: Option<ApplicationStatus>,
    #[serde(default)]
    pub flag: Option<FlagKind>,
    /// Free-text search over the student's name (Khmer or Latin).
    #[serde(default)]
    pub q: Option<String>,
    #[serde(default)]
    pub sort: Option<QueueSort>,
    /// Opaque keyset cursor from a previous page.
    #[serde(default)]
    pub cursor: Option<String>,
    /// Page size, 1–200 (default 50).
    #[serde(default)]
    pub limit: Option<u32>,
}

/// The state of each record, for the queue's compact evidence column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordStates {
    pub idpoor: LookupState,
    pub bacii: LookupState,
    pub enrollment: LookupState,
}

impl From<&Evidence> for RecordStates {
    fn from(ev: &Evidence) -> Self {
        Self {
            idpoor: ev.state_of(RecordKind::IdPoor),
            bacii: ev.state_of(RecordKind::BacII),
            enrollment: ev.state_of(RecordKind::Enrollment),
        }
    }
}

/// One row of the review queue.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueueItem {
    pub id: ApplicationId,
    pub student_name: PersonName,
    #[serde(default)]
    pub province: Option<LocalizedText>,
    pub program_id: ProgramId,
    pub program_code: String,
    pub status: ApplicationStatus,
    pub priority: PriorityBand,
    pub flags: Vec<Flag>,
    pub records: RecordStates,
    #[serde(with = "time::serde::rfc3339::option", default)]
    pub submitted_at: Option<OffsetDateTime>,
}

/// `GET /review/applications`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueuePage {
    pub items: Vec<QueueItem>,
    /// Matching applications across all pages.
    pub total: u64,
    #[serde(default)]
    pub next_cursor: Option<String>,
}

/// Gender as given by CamDigiKey.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Gender {
    Female,
    Male,
    Unspecified,
}

/// What the committee sees about the student (data minimised).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StudentProfile {
    pub id: UserId,
    pub name: PersonName,
    #[serde(default)]
    pub dob: Option<Date>,
    #[serde(default)]
    pub gender: Option<Gender>,
    #[serde(default)]
    pub province: Option<LocalizedText>,
    /// Last 4 characters only, e.g. `•••• 4512`.
    #[serde(default)]
    pub personal_id_masked: Option<String>,
}

/// `GET /review/applications/{id}`. Opening it writes the data access log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewDetail {
    pub application: ApplicationDto,
    pub student: StudentProfile,
    pub evaluation: Evaluation,
    pub timeline: Vec<TimelineEntry>,
    pub decisions: Vec<DecisionDto>,
}

/// What a reviewer can do from the decision bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewAction {
    Approve,
    Waitlist,
    Reject,
    RequestInfo,
}

impl ReviewAction {
    pub const ALL: [ReviewAction; 4] = [
        Self::Approve,
        Self::Waitlist,
        Self::Reject,
        Self::RequestInfo,
    ];

    /// The state-machine command for this action.
    pub fn to_command(self, reason: String) -> Command {
        match self {
            Self::Approve => Command::Decide {
                outcome: DecisionOutcome::Approve,
                reason,
            },
            Self::Waitlist => Command::Decide {
                outcome: DecisionOutcome::Waitlist,
                reason,
            },
            Self::Reject => Command::Decide {
                outcome: DecisionOutcome::Reject,
                reason,
            },
            Self::RequestInfo => Command::RequestInfo { reason },
        }
    }

    pub const fn label(self) -> domain::MsgKey {
        match self {
            Self::Approve => domain::MsgKey::DecisionApprove,
            Self::Waitlist => domain::MsgKey::DecisionWaitlist,
            Self::Reject => domain::MsgKey::DecisionReject,
            Self::RequestInfo => domain::MsgKey::DecisionRequestInfo,
        }
    }
}

/// `POST /review/applications/{id}/decision`. Responds with the updated
/// [`ReviewDetail`]; `409` with `conflict` if `expected_version` is stale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DecisionRequest {
    pub action: ReviewAction,
    /// Required, 1–2000 characters after trimming.
    pub reason: String,
    #[serde(default)]
    pub expected_version: Option<i64>,
}
