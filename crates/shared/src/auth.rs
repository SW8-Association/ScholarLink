//! Auth: simulated CamDigiKey sign-in for students, password login for the
//! committee, and the current user.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use domain::{Lang, LocalizedText, PersonName, Role, UserId};

/// Which client started sign-in, so the callback can return to it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClientKind {
    #[default]
    Web,
    Mobile,
}

/// `POST /auth/camdigikey/start`
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartCamDigiKeyRequest {
    #[serde(default)]
    pub client: ClientKind,
    /// App path to return to after sign-in, e.g. `/programs`. Must be relative.
    #[serde(default)]
    pub return_to: Option<String>,
}

/// Response to `POST /auth/camdigikey/start`: send the browser to `authorize_url`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartCamDigiKeyResponse {
    pub authorize_url: String,
    /// Opaque anti-CSRF value; CamDigiKey echoes it to the callback.
    pub state: String,
}

/// Query of `GET /auth/camdigikey/callback`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CamDigiKeyCallbackQuery {
    pub code: String,
    pub state: String,
}

/// `POST /auth/committee/login`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommitteeLoginRequest {
    pub email: String,
    pub password: String,
}

/// A signed-in session. Returned by the callback and committee login.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionResponse {
    /// Bearer token for `Authorization: Bearer …`.
    pub token: String,
    #[serde(with = "time::serde::rfc3339")]
    pub expires_at: OffsetDateTime,
    pub me: Me,
}

/// `GET /me`: the signed-in user. No national id: never sent to the client.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Me {
    pub id: UserId,
    pub role: Role,
    pub name: PersonName,
    /// Committee members only.
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub province: Option<LocalizedText>,
    #[serde(default)]
    pub preferred_lang: Lang,
}
