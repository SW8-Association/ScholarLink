//! `IdentityProvider` port and the CamDigiKey OIDC-like client.

/// Name of the identity provider, as shown to users.
pub const PROVIDER_NAME: &str = "CamDigiKey";

/// The sign-in label used by every surface.
pub fn sign_in_label() -> String {
    format!("Sign in to {} with {PROVIDER_NAME}", domain::PRODUCT_NAME)
}
