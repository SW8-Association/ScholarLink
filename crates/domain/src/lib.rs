//! Pure `ScholarLink` domain: types, the application state machine,
//! eligibility rules and i18n keys. No IO and no async; compiles to `wasm32`
//! and native.
//!
//! - [`status::transition`] is the only way an application changes status.
//! - [`eligibility::evaluate`] turns evidence into an explainable checklist.
//! - [`i18n::MsgKey`] holds every UI message in Khmer and English.

pub mod consent;
pub mod eligibility;
pub mod i18n;
pub mod ids;
pub mod program;
pub mod records;
pub mod status;
pub mod text;

#[cfg(any(test, feature = "fixtures"))]
pub mod fixtures;

pub use consent::{Consent, ConsentChannel, ConsentError, Purpose};
pub use eligibility::{
    Check, CheckOutcome, Evaluation, Flag, FlagKind, FlagSeverity, PriorityBand, RuleId, evaluate,
};
pub use i18n::{Lang, MsgKey, format_date, format_date_time, format_time, t, tf};
pub use ids::{
    AccessLogId, ApplicationId, ConsentId, DecisionId, EventId, PersonalId, ProgramId, UserId,
};
pub use program::{Criteria, Declaration, ScholarshipProgram};
pub use records::{
    BacIIGrade, Enrollment, EnrollmentStatus, Evidence, ExamResult, IdPoorRecord, IdPoorStatus,
    Lookup, LookupState, Ministry, PovertyLevel, RecordKind, SourceRef, SubjectGrade,
    UnavailableReason, XRoadService,
};
pub use status::{
    Actor, ApplicationStatus, Command, CommandKind, DecisionOutcome, Event, EventKind, Role,
    TransitionError, transition,
};
pub use text::{LocalizedText, PersonName};

/// Product name, shared by every surface.
pub const PRODUCT_NAME: &str = "ScholarLink";
