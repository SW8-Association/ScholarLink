//! Scholarship programmes, what they require, and what the student declares
//! on the application form.

use serde::{Deserialize, Serialize};
use time::Date;

use crate::ids::ProgramId;
use crate::records::{BacIIGrade, RecordKind};
use crate::text::LocalizedText;

/// Eligibility criteria for a programme. Evaluated by `eligibility::evaluate`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Criteria {
    /// The programme is for students from low-income families, so IDPoor is checked.
    pub low_income_targeted: bool,
    /// The lowest acceptable BacII grade (A is best).
    pub min_bacii_grade: BacIIGrade,
    /// Enrollment must be active.
    pub require_active_enrollment: bool,
}

/// A scholarship programme students can apply to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScholarshipProgram {
    pub id: ProgramId,
    /// Short stable code, e.g. `MOEYS-2027`.
    pub code: String,
    pub name: LocalizedText,
    pub provider: LocalizedText,
    /// Who it is for, in plain language.
    pub summary: LocalizedText,
    pub deadline: Date,
    pub seats: u32,
    /// Records ScholarLink will ask CamDX for, with consent.
    pub required_records: Vec<RecordKind>,
    pub criteria: Criteria,
    /// How long consent lasts for this programme's purpose.
    pub consent_valid_until: Date,
}

impl ScholarshipProgram {
    /// Applications are open on `today` (the deadline day included).
    pub fn is_open_on(&self, today: Date) -> bool {
        today <= self.deadline
    }
}

/// What the student declares on the form. Claims, not evidence: they are
/// compared with the verified records, never trusted on their own.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Declaration {
    /// The student says their household has a low income.
    pub low_income_household: bool,
    /// Optional short statement from the student.
    #[serde(default)]
    pub statement: Option<String>,
    /// Contact phone, if the student wants to be called.
    #[serde(default)]
    pub phone: Option<String>,
}
