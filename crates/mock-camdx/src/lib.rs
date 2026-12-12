//! Simulated CamDX (X-Road style) and CamDigiKey, driven by
//! `seed/personas.json`. Runs as the `mock-camdx` binary on port 3001, or
//! in-process for tests via [`start`].
//!
//! | Route | What |
//! |---|---|
//! | `GET /r1/CAMDX-DEV/GOV/MOP/IDPOOR/household-status?personal_id=` | IDPoor |
//! | `GET /r1/CAMDX-DEV/GOV/MOEYS/EXAM/bacii-result?personal_id=&year=` | BacII |
//! | `GET /r1/CAMDX-DEV/GOV/MOEYS/HEI/enrollment?personal_id=` | Enrollment |
//! | `GET /oauth/authorize`, `POST /oauth/approve`, `POST /oauth/deny`, `POST /oauth/token` | CamDigiKey |
//! | `POST /admin/reset`, `POST /admin/services/{record}/{down,up}`, `GET /admin/state` | demo controls |
//! | `GET /healthz` | liveness |

use std::collections::{HashMap, HashSet};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use axum::extract::Path;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use tokio::net::TcpListener;
use tower_http::trace::TraceLayer;

use domain::RecordKind;

pub mod config;
pub mod oauth;
pub mod page;
pub mod seed;
pub mod xroad;

pub use config::MockConfig;
pub use seed::{Seed, SeedPersona};

/// Shared state: configuration, seed data and the demo's mutable knobs.
#[derive(Debug)]
pub struct AppState {
    pub config: MockConfig,
    pub seed: Seed,
    failures_used: Mutex<HashMap<(String, RecordKind), u32>>,
    down: Mutex<HashSet<RecordKind>>,
    codes: Mutex<HashMap<String, oauth::PendingCode>>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    // A panic while holding a lock must not take the demo down with it.
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl AppState {
    pub fn new(config: MockConfig, seed: Seed) -> Self {
        Self {
            config,
            seed,
            failures_used: Mutex::new(HashMap::new()),
            down: Mutex::new(HashSet::new()),
            codes: Mutex::new(HashMap::new()),
        }
    }

    /// Returns how many failures were already used for this persona and
    /// record, then counts one more.
    pub fn take_failure(&self, persona: &str, record: RecordKind) -> u32 {
        let mut used = lock(&self.failures_used);
        let n = used.entry((persona.to_owned(), record)).or_insert(0);
        let before = *n;
        *n = n.saturating_add(1);
        before
    }

    pub fn is_down(&self, record: RecordKind) -> bool {
        lock(&self.down).contains(&record)
    }

    pub fn set_down(&self, record: RecordKind, down: bool) {
        let mut set = lock(&self.down);
        if down {
            set.insert(record);
        } else {
            set.remove(&record);
        }
    }

    pub fn down_list(&self) -> Vec<RecordKind> {
        let mut v: Vec<_> = lock(&self.down).iter().copied().collect();
        v.sort();
        v
    }

    pub fn put_code(&self, code: String, pending: oauth::PendingCode) {
        let mut codes = lock(&self.codes);
        codes.retain(|_, p| p.issued.elapsed() <= oauth::CODE_TTL);
        codes.insert(code, pending);
    }

    pub fn take_code(&self, code: &str) -> Option<oauth::PendingCode> {
        lock(&self.codes).remove(code)
    }

    /// Back to the seeded starting point (used by `just seed`).
    pub fn reset(&self) {
        lock(&self.failures_used).clear();
        lock(&self.down).clear();
        lock(&self.codes).clear();
    }
}

const FONT_KHMER: &[u8] = include_bytes!("../../app/assets/fonts/KantumruyPro-khmer.woff2");
const FONT_LATIN: &[u8] = include_bytes!("../../app/assets/fonts/KantumruyPro-latin.woff2");
const FONT_LATIN_EXT: &[u8] = include_bytes!("../../app/assets/fonts/KantumruyPro-latin-ext.woff2");

async fn font(Path(file): Path<String>) -> Response {
    let bytes = match file.as_str() {
        "KantumruyPro-khmer.woff2" => FONT_KHMER,
        "KantumruyPro-latin.woff2" => FONT_LATIN,
        "KantumruyPro-latin-ext.woff2" => FONT_LATIN_EXT,
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    (
        [
            (header::CONTENT_TYPE, "font/woff2"),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        bytes,
    )
        .into_response()
}

async fn healthz() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "ok": true, "service": "mock-camdx" }))
}

/// All routes.
pub fn router(state: Arc<AppState>) -> Router {
    Router::new()
        .route(
            "/r1/{instance}/{member_class}/{member_code}/{subsystem}/{service}",
            get(xroad::record_service),
        )
        .route("/oauth/authorize", get(oauth::authorize))
        .route("/oauth/approve", post(oauth::approve))
        .route("/oauth/deny", post(oauth::deny))
        .route("/oauth/token", post(oauth::token))
        .route("/.well-known/openid-configuration", get(oauth::discovery))
        .route("/admin/reset", post(xroad::admin_reset))
        .route(
            "/admin/services/{record}/{action}",
            post(xroad::admin_toggle),
        )
        .route("/admin/state", get(xroad::admin_state))
        .route("/assets/fonts/{file}", get(font))
        .route("/healthz", get(healthz))
        // Spans carry the path only: query strings hold national IDs.
        .layer(TraceLayer::new_for_http().make_span_with(|req: &axum::http::Request<_>| {
            tracing::info_span!("http", method = %req.method(), path = %req.uri().path())
        }))
        .with_state(state)
}

/// A running mock server (for tests and in-process use).
#[derive(Debug)]
pub struct RunningMock {
    pub addr: SocketAddr,
    pub base_url: String,
    pub state: Arc<AppState>,
    pub task: tokio::task::JoinHandle<()>,
}

/// Starts the mock on `127.0.0.1` with an OS-assigned port. The issuer
/// (`public_url`) is set to the real address.
pub async fn start(mut config: MockConfig, seed: Seed) -> std::io::Result<RunningMock> {
    let listener = TcpListener::bind(("127.0.0.1", config.port)).await?;
    let addr = listener.local_addr()?;
    let base_url = format!("http://{addr}");
    config.public_url.clone_from(&base_url);
    let state = Arc::new(AppState::new(config, seed));
    let app = router(state.clone());
    let task = tokio::spawn(async move {
        if let Err(err) = axum::serve(listener, app).await {
            tracing::error!(%err, "mock-camdx stopped");
        }
    });
    Ok(RunningMock {
        addr,
        base_url,
        state,
        task,
    })
}
