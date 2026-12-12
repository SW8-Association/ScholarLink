//! "Who viewed my data": the student's view of the data access log.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use domain::{AccessLogId, ApplicationId, ConsentId, LookupState, MsgKey, RecordKind, Role};

/// What was accessed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AccessAction {
    /// ScholarLink asked a ministry for a record through CamDX.
    CamdxFetch {
        record: RecordKind,
        /// X-Road message id, when the ministry answered.
        #[serde(default)]
        xroad_id: Option<String>,
        outcome: LookupState,
    },
    /// A committee member opened the application detail.
    CommitteeView,
}

impl AccessAction {
    /// The plain-language line for the access log.
    pub const fn label(&self) -> MsgKey {
        match self {
            AccessAction::CamdxFetch { record, .. } => record.access_fetch(),
            AccessAction::CommitteeView => MsgKey::AccessCommitteeView,
        }
    }
}

/// An item of `GET /me/access-log`, newest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccessLogEntry {
    pub id: AccessLogId,
    #[serde(with = "time::serde::rfc3339")]
    pub at: OffsetDateTime,
    pub application_id: ApplicationId,
    /// Who accessed: `system` for CamDX fetches, `reviewer` or `chair` for views.
    pub accessor_role: Role,
    pub action: AccessAction,
    /// The consent the access relied on (always set for CamDX fetches).
    #[serde(default)]
    pub consent_id: Option<ConsentId>,
}
