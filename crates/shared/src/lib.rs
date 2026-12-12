//! API contracts shared by the api server and the app: request and response
//! DTOs for every route in CLAUDE.md section 6, the SSE event enum, and the
//! typed error body. Frozen after Phase 1: changes need a note in
//! `docs/DECISIONS.md`.
//!
//! Wire conventions: JSON, `snake_case` fields and enum values, timestamps in
//! RFC 3339, dates as `YYYY-MM-DD`, ids as UUID strings.

pub mod access;
pub mod applications;
pub mod auth;
pub mod error;
pub mod events;
pub mod ops;
pub mod programs;
pub mod review;
pub mod routes;

pub use domain;

pub use access::{AccessAction, AccessLogEntry};
pub use applications::{
    ApplicationDto, CreateApplicationRequest, DecisionDto, GrantConsentRequest, ProvideInfoRequest,
    TimelineEntry, UpdateApplicationRequest, VerifyResponse,
};
pub use auth::{
    CamDigiKeyCallbackQuery, ClientKind, CommitteeLoginRequest, Me, SessionResponse,
    StartCamDigiKeyRequest, StartCamDigiKeyResponse,
};
pub use error::{ApiError, ErrorCode, FieldError};
pub use events::{RecordLookup, ServerEvent};
pub use ops::{HealthResponse, ReadyCheck, ReadyResponse};
pub use programs::{MyApplicationRef, ProgramSummary};
pub use review::{
    DecisionRequest, Gender, QueueItem, QueuePage, QueueQuery, QueueSort, RecordStates,
    ReviewAction, ReviewDetail, StudentProfile,
};

/// Base path of the versioned REST API.
pub const API_BASE_PATH: &str = "/api/v1";

/// Header carrying a client-generated key that makes writes safe to retry.
pub const IDEMPOTENCY_KEY_HEADER: &str = "Idempotency-Key";

/// Header carrying the request id, echoed in logs and responses.
pub const REQUEST_ID_HEADER: &str = "x-request-id";

/// A list of items. Used where a route returns everything at once.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ListResponse<T> {
    pub items: Vec<T>,
}

impl<T> ListResponse<T> {
    pub fn new(items: Vec<T>) -> Self {
        Self { items }
    }
}
