//! Liveness and readiness.

use serde::{Deserialize, Serialize};

/// `GET /healthz`: the process is up.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HealthResponse {
    pub ok: bool,
    pub version: String,
}

/// One dependency check in `GET /readyz`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadyCheck {
    /// e.g. `database`, `camdx`, `camdigikey`.
    pub name: String,
    pub ok: bool,
    #[serde(default)]
    pub detail: Option<String>,
}

/// `GET /readyz`: 200 when every check is ok, 503 otherwise.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadyResponse {
    pub ready: bool,
    pub checks: Vec<ReadyCheck>,
}
