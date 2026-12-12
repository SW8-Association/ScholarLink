//! The `IdentityProvider` port and the CamDigiKey OIDC-like client.
//!
//! Flow: the api sends the browser to [`IdentityProvider::authorize_url`];
//! CamDigiKey redirects back with `code` and `state`; the api calls
//! [`IdentityProvider::exchange_code`], which posts to `/oauth/token` and
//! verifies the returned `id_token`. Only this adapter changes when the
//! simulated CamDigiKey is swapped for the real one.

use std::time::Duration;

use async_trait::async_trait;
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation};
use reqwest::Url;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use time::Date;
use time::macros::format_description;

use domain::{Lang, LocalizedText, PersonName, PersonalId};
use shared::Gender;

/// Name of the identity provider, as shown to users.
pub const PROVIDER_NAME: &str = "CamDigiKey";

/// Claims in the CamDigiKey `id_token`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdTokenClaims {
    pub iss: String,
    pub aud: String,
    /// Stable CamDigiKey subject id.
    pub sub: String,
    pub iat: i64,
    pub exp: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nonce: Option<String>,
    pub personal_id: String,
    pub name_km: String,
    pub name_en: String,
    /// `YYYY-MM-DD`
    pub dob: String,
    pub gender: Gender,
}

/// A person whose identity CamDigiKey has confirmed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedIdentity {
    pub sub: String,
    pub personal_id: PersonalId,
    pub name: PersonName,
    pub dob: Date,
    pub gender: Gender,
}

/// What went wrong while confirming an identity.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum IdentityError {
    #[error("identity provider unreachable")]
    Unreachable,
    /// OAuth error from the token endpoint, e.g. `invalid_grant`.
    #[error("identity provider rejected the request: {0}")]
    Rejected(String),
    #[error("invalid id_token: {0}")]
    InvalidToken(String),
    #[error("id_token nonce does not match")]
    NonceMismatch,
    #[error("unexpected claim: {0}")]
    BadClaims(&'static str),
}

/// Parameters for the authorize redirect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthorizeRequest {
    /// Anti-CSRF value, echoed to the callback.
    pub state: String,
    /// Binds the `id_token` to this sign-in.
    pub nonce: String,
    /// UI language for the provider's page.
    pub lang: Lang,
}

/// An identity provider.
#[async_trait]
pub trait IdentityProvider: Send + Sync {
    /// Where to send the browser to sign in.
    fn authorize_url(&self, request: &AuthorizeRequest) -> String;

    /// Exchanges the callback `code` for a verified identity.
    async fn exchange_code(
        &self,
        code: &str,
        expected_nonce: Option<&str>,
    ) -> Result<VerifiedIdentity, IdentityError>;
}

/// Settings for [`CamDigiKeyClient`].
#[derive(Clone)]
pub struct CamDigiKeyConfig {
    /// Base URL the **browser** uses, e.g. `http://localhost:3001`.
    pub public_base_url: String,
    /// Base URL the **server** uses for `/oauth/token` (may differ in containers).
    pub backchannel_base_url: String,
    /// Expected `iss` claim.
    pub issuer: String,
    pub client_id: String,
    pub client_secret: Option<String>,
    pub redirect_uri: String,
    /// HS256 key for the simulated provider. The real CamDigiKey would use
    /// its published keys instead; only this adapter changes.
    pub id_token_secret: String,
    pub timeout: Duration,
}

impl std::fmt::Debug for CamDigiKeyConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CamDigiKeyConfig")
            .field("public_base_url", &self.public_base_url)
            .field("backchannel_base_url", &self.backchannel_base_url)
            .field("issuer", &self.issuer)
            .field("client_id", &self.client_id)
            .field("redirect_uri", &self.redirect_uri)
            .finish_non_exhaustive()
    }
}

/// Response of `POST /oauth/token`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenResponse {
    pub access_token: String,
    pub token_type: String,
    pub expires_in: u64,
    pub id_token: String,
}

/// OAuth error body.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OAuthError {
    pub error: String,
    #[serde(default)]
    pub error_description: Option<String>,
}

/// Signs an `id_token` (used by the simulated provider and tests).
pub fn sign_id_token(claims: &IdTokenClaims, secret: &str) -> Result<String, IdentityError> {
    jsonwebtoken::encode(
        &Header::new(Algorithm::HS256),
        claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| IdentityError::InvalidToken(e.to_string()))
}

/// Verifies signature, issuer, audience and expiry of an `id_token`.
pub fn verify_id_token(
    token: &str,
    secret: &str,
    issuer: &str,
    audience: &str,
) -> Result<IdTokenClaims, IdentityError> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.set_issuer(&[issuer]);
    validation.set_audience(&[audience]);
    validation.set_required_spec_claims(&["exp", "iss", "aud", "sub"]);
    jsonwebtoken::decode::<IdTokenClaims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation,
    )
    .map(|data| data.claims)
    .map_err(|e| IdentityError::InvalidToken(e.to_string()))
}

/// Turns verified claims into an identity, checking the nonce.
pub fn identity_from_claims(
    claims: IdTokenClaims,
    expected_nonce: Option<&str>,
) -> Result<VerifiedIdentity, IdentityError> {
    if let Some(expected) = expected_nonce {
        if claims.nonce.as_deref() != Some(expected) {
            return Err(IdentityError::NonceMismatch);
        }
    }
    if claims.personal_id.trim().is_empty() {
        return Err(IdentityError::BadClaims("personal_id"));
    }
    let dob = Date::parse(&claims.dob, format_description!("[year]-[month]-[day]"))
        .map_err(|_| IdentityError::BadClaims("dob"))?;
    Ok(VerifiedIdentity {
        sub: claims.sub,
        personal_id: PersonalId::new(claims.personal_id),
        name: LocalizedText::new(claims.name_km, claims.name_en),
        dob,
        gender: claims.gender,
    })
}

/// CamDigiKey client (OIDC authorization-code flow, simplified).
#[derive(Debug, Clone)]
pub struct CamDigiKeyClient {
    http: reqwest::Client,
    config: CamDigiKeyConfig,
}

impl CamDigiKeyClient {
    pub fn new(config: CamDigiKeyConfig) -> Result<Self, reqwest::Error> {
        let http = reqwest::Client::builder().timeout(config.timeout).build()?;
        Ok(Self { http, config })
    }

    pub fn config(&self) -> &CamDigiKeyConfig {
        &self.config
    }
}

#[async_trait]
impl IdentityProvider for CamDigiKeyClient {
    fn authorize_url(&self, request: &AuthorizeRequest) -> String {
        let base = format!(
            "{}/oauth/authorize",
            self.config.public_base_url.trim_end_matches('/')
        );
        match Url::parse(&base) {
            Ok(mut url) => {
                url.query_pairs_mut()
                    .append_pair("response_type", "code")
                    .append_pair("client_id", &self.config.client_id)
                    .append_pair("redirect_uri", &self.config.redirect_uri)
                    .append_pair("scope", "openid profile")
                    .append_pair("state", &request.state)
                    .append_pair("nonce", &request.nonce)
                    .append_pair("ui_locales", request.lang.tag());
                url.into()
            }
            Err(_) => base,
        }
    }

    async fn exchange_code(
        &self,
        code: &str,
        expected_nonce: Option<&str>,
    ) -> Result<VerifiedIdentity, IdentityError> {
        let url = format!(
            "{}/oauth/token",
            self.config.backchannel_base_url.trim_end_matches('/')
        );
        let mut form = vec![
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", self.config.redirect_uri.as_str()),
            ("client_id", self.config.client_id.as_str()),
        ];
        if let Some(secret) = &self.config.client_secret {
            form.push(("client_secret", secret.as_str()));
        }
        let resp = self
            .http
            .post(url)
            .form(&form)
            .send()
            .await
            .map_err(|_| IdentityError::Unreachable)?;
        if !resp.status().is_success() {
            let err = resp
                .json::<OAuthError>()
                .await
                .map_or_else(|_| "unknown_error".to_owned(), |e| e.error);
            tracing::warn!(error = %err, "camdigikey token exchange rejected");
            return Err(IdentityError::Rejected(err));
        }
        let token: TokenResponse = resp
            .json()
            .await
            .map_err(|_| IdentityError::InvalidToken("unreadable token response".into()))?;
        let claims = verify_id_token(
            &token.id_token,
            &self.config.id_token_secret,
            &self.config.issuer,
            &self.config.client_id,
        )?;
        identity_from_claims(claims, expected_nonce)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn claims() -> IdTokenClaims {
        let now = time::OffsetDateTime::now_utc().unix_timestamp();
        IdTokenClaims {
            iss: "http://localhost:3001".into(),
            aud: "scholarlink-dev".into(),
            sub: "cdk-0001-sophea".into(),
            iat: now,
            exp: now + 300,
            nonce: Some("n-1".into()),
            personal_id: "120845123".into(),
            name_km: "ចាន់ សុភា".into(),
            name_en: "Chan Sophea".into(),
            dob: "2008-04-14".into(),
            gender: Gender::Female,
        }
    }

    #[test]
    fn signed_tokens_verify_and_map_to_an_identity() {
        let token = sign_id_token(&claims(), "secret").unwrap();
        let verified =
            verify_id_token(&token, "secret", "http://localhost:3001", "scholarlink-dev").unwrap();
        let id = identity_from_claims(verified, Some("n-1")).unwrap();
        assert_eq!(id.sub, "cdk-0001-sophea");
        assert_eq!(id.personal_id.expose(), "120845123");
        assert_eq!(id.name.km, "ចាន់ សុភា");
        assert_eq!(id.dob, time::macros::date!(2008 - 04 - 14));
    }

    #[test]
    fn wrong_key_issuer_audience_or_expiry_is_rejected() {
        let token = sign_id_token(&claims(), "secret").unwrap();
        let verify = |secret, iss, aud| verify_id_token(&token, secret, iss, aud);
        assert!(verify("other", "http://localhost:3001", "scholarlink-dev").is_err());
        assert!(verify("secret", "https://evil.example", "scholarlink-dev").is_err());
        assert!(verify("secret", "http://localhost:3001", "someone-else").is_err());
        let mut old = claims();
        old.exp = old.iat - 3600;
        let expired = sign_id_token(&old, "secret").unwrap();
        assert!(
            verify_id_token(
                &expired,
                "secret",
                "http://localhost:3001",
                "scholarlink-dev"
            )
            .is_err()
        );
    }

    #[test]
    fn nonce_and_claims_are_checked() {
        assert_eq!(
            identity_from_claims(claims(), Some("other")),
            Err(IdentityError::NonceMismatch)
        );
        assert!(identity_from_claims(claims(), None).is_ok());
        let mut c = claims();
        c.dob = "14/04/2008".into();
        assert_eq!(
            identity_from_claims(c, None),
            Err(IdentityError::BadClaims("dob"))
        );
        let mut c = claims();
        c.personal_id = " ".into();
        assert_eq!(
            identity_from_claims(c, None),
            Err(IdentityError::BadClaims("personal_id"))
        );
    }

    #[test]
    fn authorize_url_carries_oidc_parameters() {
        let client = CamDigiKeyClient::new(CamDigiKeyConfig {
            public_base_url: "http://localhost:3001/".into(),
            backchannel_base_url: "http://localhost:3001".into(),
            issuer: "http://localhost:3001".into(),
            client_id: "scholarlink-dev".into(),
            client_secret: None,
            redirect_uri: "http://localhost:3000/api/v1/auth/camdigikey/callback".into(),
            id_token_secret: "secret".into(),
            timeout: Duration::from_secs(3),
        })
        .unwrap();
        let url = client.authorize_url(&AuthorizeRequest {
            state: "s 1".into(),
            nonce: "n".into(),
            lang: Lang::Km,
        });
        assert!(url.starts_with("http://localhost:3001/oauth/authorize?response_type=code"));
        assert!(url.contains("client_id=scholarlink-dev"));
        assert!(url.contains("state=s+1"));
        assert!(url.contains("ui_locales=km"));
        assert!(url.contains(
            "redirect_uri=http%3A%2F%2Flocalhost%3A3000%2Fapi%2Fv1%2Fauth%2Fcamdigikey%2Fcallback"
        ));
    }
}
