//! The `DataExchange` port and its CamDX adapters.
//!
//! - [`XRoadRestClient`] talks X-Road REST to a CamDX security server (our
//!   `mock-camdx` in the demo; a real security server in production).
//! - [`SandboxClient`] talks to the official CamDX Hackathon sandbox API.
//!
//! Every call takes the [`ConsentId`] it relies on, and every result is a
//! [`Lookup`]: verified, not found, or unavailable. Infrastructure failures
//! become `Unavailable`, never an error the student is blamed for.

use async_trait::async_trait;

use domain::{ConsentId, Enrollment, ExamResult, IdPoorRecord, Lookup, PersonalId, RecordKind};
use shared::RecordLookup;

pub mod sandbox;
pub mod wire;
pub mod xroad;

pub use sandbox::SandboxClient;
pub use xroad::{XRoadConfig, XRoadRestClient};

/// X-Road client identifier ScholarLink presents to CamDX.
pub const XROAD_CLIENT_ID: &str = "CAMDX-DEV/COM/SCHOLARLINK/APP";

/// Request header naming the calling X-Road member subsystem.
pub const HEADER_XROAD_CLIENT: &str = "X-Road-Client";
/// Response header: the unique X-Road message id.
pub const HEADER_XROAD_ID: &str = "X-Road-Id";
/// Request/response header: correlates a request across systems.
pub const HEADER_XROAD_REQUEST_ID: &str = "X-Road-Request-Id";
/// Response header: the service that answered.
pub const HEADER_XROAD_SERVICE: &str = "X-Road-Service";
/// Response header set on X-Road-level errors.
pub const HEADER_XROAD_ERROR: &str = "X-Road-Error";
/// Request header carrying the consent the call relies on.
pub const HEADER_CONSENT: &str = "X-ScholarLink-Consent";

/// Seconds the caller should wait before retrying an unavailable service.
pub const DEFAULT_RETRY_AFTER_SECS: u32 = 5;

/// Who the records are about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subject {
    pub personal_id: PersonalId,
}

impl Subject {
    pub fn new(personal_id: PersonalId) -> Self {
        Self { personal_id }
    }
}

/// A government data exchange. One method per record; all take the consent
/// that authorises the call.
#[async_trait]
pub trait DataExchange: Send + Sync {
    /// IDPoor household status from the Ministry of Planning.
    async fn idpoor(&self, subject: &Subject, consent: &ConsentId) -> Lookup<IdPoorRecord>;

    /// BacII result for `exam_year` from MoEYS.
    async fn bacii(
        &self,
        subject: &Subject,
        consent: &ConsentId,
        exam_year: u16,
    ) -> Lookup<ExamResult>;

    /// University enrollment from the institution, via MoEYS.
    async fn enrollment(&self, subject: &Subject, consent: &ConsentId) -> Lookup<Enrollment>;

    /// Whether the exchange is reachable (for `/readyz`).
    async fn ping(&self) -> Result<(), String>;

    /// Fetches one record by kind.
    async fn fetch(
        &self,
        record: RecordKind,
        subject: &Subject,
        consent: &ConsentId,
        exam_year: u16,
    ) -> RecordLookup {
        match record {
            RecordKind::IdPoor => RecordLookup::IdPoor(self.idpoor(subject, consent).await),
            RecordKind::BacII => RecordLookup::BacII(self.bacii(subject, consent, exam_year).await),
            RecordKind::Enrollment => {
                RecordLookup::Enrollment(self.enrollment(subject, consent).await)
            }
        }
    }
}
