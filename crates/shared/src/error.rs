//! The typed error body every route returns on failure:
//! `{ "code": "...", "message_key": "...", "details": ... }`.
//! Clients show `message_key` through i18n; `details` carries field errors or
//! context, never PII.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use domain::{ConsentError, MsgKey, TransitionError};

/// Machine-readable error code. Maps to one HTTP status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    Unauthorized,
    Forbidden,
    NotFound,
    Validation,
    InvalidCredentials,
    ConsentRequired,
    ConsentInactive,
    TransitionNotAllowed,
    ReasonRequired,
    Conflict,
    DeadlinePassed,
    AlreadyApplied,
    RateLimited,
    ServiceUnavailable,
    Internal,
}

impl ErrorCode {
    pub const fn http_status(self) -> u16 {
        match self {
            Self::Unauthorized | Self::InvalidCredentials => 401,
            Self::Forbidden => 403,
            Self::NotFound => 404,
            Self::Conflict | Self::AlreadyApplied | Self::TransitionNotAllowed => 409,
            Self::Validation | Self::ReasonRequired | Self::DeadlinePassed => 422,
            Self::ConsentRequired | Self::ConsentInactive => 428,
            Self::RateLimited => 429,
            Self::ServiceUnavailable => 503,
            Self::Internal => 500,
        }
    }

    /// The default user-facing message.
    pub const fn message_key(self) -> MsgKey {
        match self {
            Self::Unauthorized => MsgKey::ErrorUnauthorized,
            Self::Forbidden => MsgKey::ErrorForbidden,
            Self::NotFound => MsgKey::ErrorNotFound,
            Self::Validation => MsgKey::ErrorValidation,
            Self::InvalidCredentials => MsgKey::ErrorInvalidCredentials,
            Self::ConsentRequired => MsgKey::ErrorConsentRequired,
            Self::ConsentInactive => MsgKey::ErrorConsentInactive,
            Self::TransitionNotAllowed => MsgKey::ErrorTransitionNotAllowed,
            Self::ReasonRequired => MsgKey::ErrorReasonRequired,
            Self::Conflict => MsgKey::ErrorConflict,
            Self::DeadlinePassed => MsgKey::ErrorDeadlinePassed,
            Self::AlreadyApplied => MsgKey::ErrorAlreadyApplied,
            Self::RateLimited => MsgKey::ErrorRateLimited,
            Self::ServiceUnavailable => MsgKey::ErrorServiceUnavailable,
            Self::Internal => MsgKey::ErrorInternal,
        }
    }

    /// Safe to retry the same request later.
    pub const fn is_retryable(self) -> bool {
        matches!(
            self,
            Self::RateLimited | Self::ServiceUnavailable | Self::Internal
        )
    }
}

/// One invalid field, for `validation` errors (`details.fields`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldError {
    pub field: String,
    pub message_key: MsgKey,
}

/// The error body.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApiError {
    pub code: ErrorCode,
    pub message_key: MsgKey,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<Value>,
}

impl ApiError {
    pub const fn new(code: ErrorCode) -> Self {
        Self {
            code,
            message_key: code.message_key(),
            details: None,
        }
    }

    #[must_use]
    pub const fn with_message(mut self, key: MsgKey) -> Self {
        self.message_key = key;
        self
    }

    #[must_use]
    pub fn with_details(mut self, details: Value) -> Self {
        self.details = Some(details);
        self
    }

    /// A `validation` error listing the invalid fields.
    pub fn validation(fields: &[FieldError]) -> Self {
        let details = serde_json::json!({ "fields": fields });
        Self::new(ErrorCode::Validation).with_details(details)
    }

    pub const fn http_status(&self) -> u16 {
        self.code.http_status()
    }
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}: {}", self.code, self.message_key.en())
    }
}

impl std::error::Error for ApiError {}

impl From<TransitionError> for ApiError {
    fn from(err: TransitionError) -> Self {
        match err {
            TransitionError::Forbidden { .. } => Self::new(ErrorCode::Forbidden),
            TransitionError::NotAllowed { from, command } => {
                Self::new(ErrorCode::TransitionNotAllowed)
                    .with_details(serde_json::json!({ "from": from, "command": command }))
            }
            TransitionError::ReasonRequired => Self::new(ErrorCode::ReasonRequired),
            TransitionError::ReasonTooLong => Self::validation(&[FieldError {
                field: "reason".into(),
                message_key: MsgKey::ErrorReasonTooLong,
            }]),
        }
    }
}

impl From<ConsentError> for ApiError {
    fn from(err: ConsentError) -> Self {
        match err {
            ConsentError::Revoked | ConsentError::Expired | ConsentError::NotYetValid => {
                Self::new(ErrorCode::ConsentInactive)
                    .with_details(serde_json::json!({ "reason": err }))
            }
            ConsentError::RecordNotCovered | ConsentError::WrongApplication => {
                Self::new(ErrorCode::ConsentRequired)
                    .with_details(serde_json::json!({ "reason": err }))
            }
        }
    }
}
