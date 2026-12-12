//! Simulated CamDigiKey: an OIDC-like authorization-code flow.
//!
//! `GET /oauth/authorize` renders the persona picker; `POST /oauth/approve`
//! issues a single-use code and redirects back; `POST /oauth/token`
//! exchanges the code for a signed `id_token`.

use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::{Form, Json};
use reqwest::Url;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use time::macros::format_description;
use uuid::Uuid;

use domain::Lang;
use identity::{IdTokenClaims, OAuthError, TokenResponse, sign_id_token};

use crate::AppState;
use crate::page::{self, AuthorizeParams};

/// How long an authorization code stays valid.
pub const CODE_TTL: Duration = Duration::from_secs(120);

/// A code waiting to be exchanged.
#[derive(Debug, Clone)]
pub struct PendingCode {
    pub persona_key: String,
    pub client_id: String,
    pub redirect_uri: String,
    pub nonce: Option<String>,
    pub issued: Instant,
}

/// Query of `GET /oauth/authorize`.
#[derive(Debug, Deserialize)]
pub struct AuthorizeQuery {
    pub response_type: Option<String>,
    pub client_id: Option<String>,
    pub redirect_uri: Option<String>,
    pub state: Option<String>,
    pub nonce: Option<String>,
    pub ui_locales: Option<String>,
}

fn lang_of(ui_locales: Option<&str>) -> Lang {
    ui_locales
        .and_then(|l| l.split_whitespace().find_map(Lang::from_tag))
        .unwrap_or_default()
}

/// Validates the client and redirect, so we never redirect to an unknown site.
fn check_client(state: &AppState, client_id: Option<&str>, redirect_uri: Option<&str>) -> bool {
    client_id == Some(state.config.client_id.as_str())
        && redirect_uri.is_some_and(|r| state.config.allowed_redirects.iter().any(|a| a == r))
}

/// `GET /oauth/authorize`
pub async fn authorize(
    State(state): State<Arc<AppState>>,
    Query(q): Query<AuthorizeQuery>,
) -> Response {
    let lang = lang_of(q.ui_locales.as_deref());
    if q.response_type.as_deref() != Some("code")
        || !check_client(&state, q.client_id.as_deref(), q.redirect_uri.as_deref())
    {
        return (StatusCode::BAD_REQUEST, Html(page::error_page(lang))).into_response();
    }
    let params = AuthorizeParams {
        client_id: q.client_id.unwrap_or_default(),
        redirect_uri: q.redirect_uri.unwrap_or_default(),
        state: q.state.unwrap_or_default(),
        nonce: q.nonce,
        lang,
    };
    Html(page::authorize_page(&params, &state.seed.personas)).into_response()
}

/// Form of `POST /oauth/approve` and `POST /oauth/deny`.
#[derive(Debug, Deserialize)]
pub struct DecisionForm {
    pub persona: Option<String>,
    pub client_id: String,
    pub redirect_uri: String,
    pub state: String,
    #[serde(default)]
    pub nonce: Option<String>,
    #[serde(default)]
    pub lang: Option<String>,
}

fn redirect_with(redirect_uri: &str, pairs: &[(&str, &str)]) -> Response {
    match Url::parse(redirect_uri) {
        Ok(mut url) => {
            {
                let mut q = url.query_pairs_mut();
                for (k, v) in pairs {
                    q.append_pair(k, v);
                }
            }
            Redirect::to(url.as_str()).into_response()
        }
        Err(_) => StatusCode::BAD_REQUEST.into_response(),
    }
}

/// `POST /oauth/approve`: the person chose who they are.
pub async fn approve(
    State(state): State<Arc<AppState>>,
    Form(form): Form<DecisionForm>,
) -> Response {
    let lang = lang_of(form.lang.as_deref());
    if !check_client(&state, Some(&form.client_id), Some(&form.redirect_uri)) {
        return (StatusCode::BAD_REQUEST, Html(page::error_page(lang))).into_response();
    }
    let Some(persona) = form
        .persona
        .as_deref()
        .and_then(|k| state.seed.persona_by_key(k))
    else {
        return (StatusCode::BAD_REQUEST, Html(page::error_page(lang))).into_response();
    };
    let code = Uuid::new_v4().simple().to_string();
    state.put_code(
        code.clone(),
        PendingCode {
            persona_key: persona.key.clone(),
            client_id: form.client_id,
            redirect_uri: form.redirect_uri.clone(),
            nonce: form.nonce.filter(|n| !n.is_empty()),
            issued: Instant::now(),
        },
    );
    tracing::info!(persona = %persona.key, "camdigikey mock: approved");
    redirect_with(
        &form.redirect_uri,
        &[("code", &code), ("state", &form.state)],
    )
}

/// `POST /oauth/deny`: the person cancelled.
pub async fn deny(State(state): State<Arc<AppState>>, Form(form): Form<DecisionForm>) -> Response {
    if !check_client(&state, Some(&form.client_id), Some(&form.redirect_uri)) {
        let lang = lang_of(form.lang.as_deref());
        return (StatusCode::BAD_REQUEST, Html(page::error_page(lang))).into_response();
    }
    redirect_with(
        &form.redirect_uri,
        &[("error", "access_denied"), ("state", &form.state)],
    )
}

/// Form of `POST /oauth/token`.
#[derive(Debug, Deserialize)]
pub struct TokenForm {
    pub grant_type: String,
    pub code: String,
    pub redirect_uri: String,
    pub client_id: String,
    #[serde(default)]
    pub client_secret: Option<String>,
}

fn oauth_error(status: StatusCode, error: &str) -> Response {
    (
        status,
        Json(OAuthError {
            error: error.to_owned(),
            error_description: None,
        }),
    )
        .into_response()
}

/// `POST /oauth/token`
pub async fn token(State(state): State<Arc<AppState>>, Form(form): Form<TokenForm>) -> Response {
    if form.grant_type != "authorization_code" {
        return oauth_error(StatusCode::BAD_REQUEST, "unsupported_grant_type");
    }
    if form.client_id != state.config.client_id
        || state
            .config
            .client_secret
            .as_ref()
            .is_some_and(|s| form.client_secret.as_ref() != Some(s))
    {
        return oauth_error(StatusCode::UNAUTHORIZED, "invalid_client");
    }
    // Single use: the code is removed whether or not the rest checks out.
    let Some(pending) = state.take_code(&form.code) else {
        return oauth_error(StatusCode::BAD_REQUEST, "invalid_grant");
    };
    if pending.issued.elapsed() > CODE_TTL
        || pending.client_id != form.client_id
        || pending.redirect_uri != form.redirect_uri
    {
        return oauth_error(StatusCode::BAD_REQUEST, "invalid_grant");
    }
    let Some(persona) = state.seed.persona_by_key(&pending.persona_key) else {
        return oauth_error(StatusCode::BAD_REQUEST, "invalid_grant");
    };

    let now = OffsetDateTime::now_utc().unix_timestamp();
    let ttl = i64::try_from(state.config.id_token_ttl.as_secs()).unwrap_or(300);
    let dob = persona
        .dob
        .format(format_description!("[year]-[month]-[day]"))
        .unwrap_or_default();
    let claims = IdTokenClaims {
        iss: state.config.public_url.clone(),
        aud: form.client_id,
        sub: persona.sub.clone(),
        iat: now,
        exp: now + ttl,
        nonce: pending.nonce,
        personal_id: persona.personal_id.clone(),
        name_km: persona.name.km.clone(),
        name_en: persona.name.en.clone(),
        dob,
        gender: persona.gender,
    };
    let Ok(id_token) = sign_id_token(&claims, &state.config.id_token_secret) else {
        return oauth_error(StatusCode::INTERNAL_SERVER_ERROR, "server_error");
    };
    Json(TokenResponse {
        access_token: Uuid::new_v4().simple().to_string(),
        token_type: "Bearer".into(),
        expires_in: state.config.id_token_ttl.as_secs(),
        id_token,
    })
    .into_response()
}

/// `GET /.well-known/openid-configuration` (the subset we implement).
#[derive(Debug, Serialize)]
pub struct Discovery {
    issuer: String,
    authorization_endpoint: String,
    token_endpoint: String,
    response_types_supported: [&'static str; 1],
    id_token_signing_alg_values_supported: [&'static str; 1],
    claims_supported: [&'static str; 6],
}

pub async fn discovery(State(state): State<Arc<AppState>>) -> Json<Discovery> {
    let base = state.config.public_url.trim_end_matches('/').to_owned();
    Json(Discovery {
        authorization_endpoint: format!("{base}/oauth/authorize"),
        token_endpoint: format!("{base}/oauth/token"),
        issuer: base,
        response_types_supported: ["code"],
        id_token_signing_alg_values_supported: ["HS256"],
        claims_supported: ["sub", "personal_id", "name_km", "name_en", "dob", "gender"],
    })
}
