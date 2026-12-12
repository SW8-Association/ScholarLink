//! Server-Sent Events from `GET /events`, scoped to the caller: a student
//! gets events for their own applications, the committee gets queue events.
//!
//! Each SSE message has `event: <name>` (see [`ServerEvent::name`]) and
//! `data: <json>`; the JSON is the whole enum, tagged by `type`.

use serde::{Deserialize, Serialize};

use domain::{
    ApplicationId, ApplicationStatus, Enrollment, ExamResult, Flag, IdPoorRecord, Lookup,
    LookupState, PriorityBand, RecordKind,
};

use crate::applications::{DecisionDto, TimelineEntry};

/// One record's lookup, typed by record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "record", content = "lookup", rename_all = "snake_case")]
pub enum RecordLookup {
    #[serde(rename = "idpoor")]
    IdPoor(Lookup<IdPoorRecord>),
    #[serde(rename = "bacii")]
    BacII(Lookup<ExamResult>),
    Enrollment(Lookup<Enrollment>),
}

impl RecordLookup {
    pub const fn record(&self) -> RecordKind {
        match self {
            RecordLookup::IdPoor(_) => RecordKind::IdPoor,
            RecordLookup::BacII(_) => RecordKind::BacII,
            RecordLookup::Enrollment(_) => RecordKind::Enrollment,
        }
    }

    pub const fn state(&self) -> LookupState {
        match self {
            RecordLookup::IdPoor(l) => l.state(),
            RecordLookup::BacII(l) => l.state(),
            RecordLookup::Enrollment(l) => l.state(),
        }
    }
}

/// An event pushed to clients.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerEvent {
    /// One record came back from CamDX (or became unavailable). Drives the
    /// "records arriving one by one" moment.
    RecordResolved {
        application_id: ApplicationId,
        result: RecordLookup,
    },
    /// The application changed status. `entry` is the new timeline entry.
    StatusChanged {
        application_id: ApplicationId,
        status: ApplicationStatus,
        entry: TimelineEntry,
    },
    /// The committee decided. Sent to the student with the reason.
    DecisionMade {
        application_id: ApplicationId,
        decision: DecisionDto,
    },
    /// Priority or flags changed (committee queue).
    EvaluationUpdated {
        application_id: ApplicationId,
        priority: PriorityBand,
        flags: Vec<Flag>,
    },
}

impl ServerEvent {
    /// The SSE `event:` name.
    pub const fn name(&self) -> &'static str {
        match self {
            ServerEvent::RecordResolved { .. } => "record_resolved",
            ServerEvent::StatusChanged { .. } => "status_changed",
            ServerEvent::DecisionMade { .. } => "decision_made",
            ServerEvent::EvaluationUpdated { .. } => "evaluation_updated",
        }
    }

    pub const fn application_id(&self) -> ApplicationId {
        match self {
            ServerEvent::RecordResolved { application_id, .. }
            | ServerEvent::StatusChanged { application_id, .. }
            | ServerEvent::DecisionMade { application_id, .. }
            | ServerEvent::EvaluationUpdated { application_id, .. } => *application_id,
        }
    }
}
