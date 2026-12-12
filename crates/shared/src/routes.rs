//! Route paths, relative to [`crate::API_BASE_PATH`]. Templates use Axum 0.8
//! `{param}` syntax, so the server can mount them as-is; clients fill them
//! with the helper functions.

use domain::{ApplicationId, ConsentId, ProgramId};

// ---- Auth ----
pub const AUTH_CAMDIGIKEY_START: &str = "/auth/camdigikey/start";
pub const AUTH_CAMDIGIKEY_CALLBACK: &str = "/auth/camdigikey/callback";
pub const AUTH_COMMITTEE_LOGIN: &str = "/auth/committee/login";
pub const ME: &str = "/me";

// ---- Student ----
pub const PROGRAMS: &str = "/programs";
pub const PROGRAM: &str = "/programs/{id}";
pub const APPLICATIONS: &str = "/applications";
pub const APPLICATION: &str = "/applications/{id}";
pub const APPLICATION_CONSENT: &str = "/applications/{id}/consent";
pub const APPLICATION_VERIFY: &str = "/applications/{id}/verify";
pub const APPLICATION_SUBMIT: &str = "/applications/{id}/submit";
pub const APPLICATION_TIMELINE: &str = "/applications/{id}/timeline";
pub const APPLICATION_INFO: &str = "/applications/{id}/info";
pub const APPLICATION_WITHDRAW: &str = "/applications/{id}/withdraw";
pub const ME_ACCESS_LOG: &str = "/me/access-log";
pub const CONSENT_REVOKE: &str = "/consents/{id}/revoke";

// ---- Committee ----
pub const REVIEW_APPLICATIONS: &str = "/review/applications";
pub const REVIEW_APPLICATION: &str = "/review/applications/{id}";
pub const REVIEW_DECISION: &str = "/review/applications/{id}/decision";
pub const REVIEW_REVERIFY: &str = "/review/applications/{id}/reverify";

// ---- Realtime and ops ----
pub const EVENTS: &str = "/events";
pub const HEALTHZ: &str = "/healthz";
pub const READYZ: &str = "/readyz";

/// Replaces `{id}` in a template.
pub fn fill(template: &str, id: impl std::fmt::Display) -> String {
    template.replace("{id}", &id.to_string())
}

pub fn program(id: ProgramId) -> String {
    fill(PROGRAM, id)
}

pub fn application(id: ApplicationId) -> String {
    fill(APPLICATION, id)
}

pub fn application_consent(id: ApplicationId) -> String {
    fill(APPLICATION_CONSENT, id)
}

pub fn application_verify(id: ApplicationId) -> String {
    fill(APPLICATION_VERIFY, id)
}

pub fn application_submit(id: ApplicationId) -> String {
    fill(APPLICATION_SUBMIT, id)
}

pub fn application_timeline(id: ApplicationId) -> String {
    fill(APPLICATION_TIMELINE, id)
}

pub fn application_info(id: ApplicationId) -> String {
    fill(APPLICATION_INFO, id)
}

pub fn application_withdraw(id: ApplicationId) -> String {
    fill(APPLICATION_WITHDRAW, id)
}

pub fn consent_revoke(id: ConsentId) -> String {
    fill(CONSENT_REVOKE, id)
}

pub fn review_application(id: ApplicationId) -> String {
    fill(REVIEW_APPLICATION, id)
}

pub fn review_decision(id: ApplicationId) -> String {
    fill(REVIEW_DECISION, id)
}

pub fn review_reverify(id: ApplicationId) -> String {
    fill(REVIEW_REVERIFY, id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn helpers_fill_ids() {
        let id = ApplicationId(Uuid::from_u128(1));
        assert_eq!(
            application_verify(id),
            "/applications/00000000-0000-0000-0000-000000000001/verify"
        );
        assert_eq!(
            review_decision(id),
            "/review/applications/00000000-0000-0000-0000-000000000001/decision"
        );
    }
}
