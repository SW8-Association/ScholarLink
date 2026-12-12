//! Scholarship programmes as listed to students.

use serde::{Deserialize, Serialize};

use domain::{ApplicationId, ApplicationStatus, ScholarshipProgram};

/// The caller's own application to a programme, if any.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MyApplicationRef {
    pub id: ApplicationId,
    pub status: ApplicationStatus,
}

/// An item of `GET /programs`, and the body of `GET /programs/{id}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgramSummary {
    #[serde(flatten)]
    pub program: ScholarshipProgram,
    /// Set when the signed-in student has already started an application.
    #[serde(default)]
    pub my_application: Option<MyApplicationRef>,
}
