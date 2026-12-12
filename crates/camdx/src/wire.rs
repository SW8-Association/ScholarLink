//! Provider wire formats for the three X-Road services, as the ministries'
//! REST services return them (what `mock-camdx` serves). Ministry-style
//! uppercase codes on the wire, mapped to domain types here, in one place.

use serde::{Deserialize, Serialize};
use time::Date;

use domain::{
    BacIIGrade, Enrollment, EnrollmentStatus, ExamResult, IdPoorRecord, IdPoorStatus,
    LocalizedText, PovertyLevel, SubjectGrade,
};

/// A wire value the client could not map.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unexpected {field}: {value}")]
pub struct WireError {
    pub field: &'static str,
    pub value: String,
}

fn bad(field: &'static str, value: impl Into<String>) -> WireError {
    WireError {
        field,
        value: value.into(),
    }
}

// ---- GOV/MOP/IDPOOR/household-status ----

/// Body of `household-status`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HouseholdStatusResponse {
    pub found: bool,
    #[serde(default)]
    pub household: Option<HouseholdWire>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HouseholdWire {
    pub household_id: String,
    /// `ELIGIBLE | PENDING | NOT_ELIGIBLE | EXPIRED`
    pub status: String,
    /// 1 or 2; absent when not assessed.
    #[serde(default)]
    pub poverty_level: Option<u8>,
    #[serde(default)]
    pub assessed_on: Option<Date>,
    pub valid_until: Date,
}

impl From<&IdPoorRecord> for HouseholdWire {
    fn from(r: &IdPoorRecord) -> Self {
        Self {
            household_id: r.household_id.clone(),
            status: match r.status {
                IdPoorStatus::Eligible => "ELIGIBLE",
                IdPoorStatus::Pending => "PENDING",
                IdPoorStatus::NotEligible => "NOT_ELIGIBLE",
                IdPoorStatus::Expired => "EXPIRED",
            }
            .into(),
            poverty_level: r.level.map(|l| match l {
                PovertyLevel::Level1 => 1,
                PovertyLevel::Level2 => 2,
            }),
            assessed_on: r.assessed_on,
            valid_until: r.valid_until,
        }
    }
}

impl TryFrom<HouseholdWire> for IdPoorRecord {
    type Error = WireError;

    fn try_from(w: HouseholdWire) -> Result<Self, WireError> {
        Ok(IdPoorRecord {
            household_id: w.household_id,
            status: idpoor_status(&w.status)?,
            level: match w.poverty_level {
                None => None,
                Some(1) => Some(PovertyLevel::Level1),
                Some(2) => Some(PovertyLevel::Level2),
                Some(other) => return Err(bad("poverty_level", other.to_string())),
            },
            assessed_on: w.assessed_on,
            valid_until: w.valid_until,
        })
    }
}

/// Maps the IDPoor status code (shared with the official sandbox).
pub fn idpoor_status(code: &str) -> Result<IdPoorStatus, WireError> {
    match code {
        "ELIGIBLE" => Ok(IdPoorStatus::Eligible),
        "PENDING" => Ok(IdPoorStatus::Pending),
        "NOT_ELIGIBLE" => Ok(IdPoorStatus::NotEligible),
        "EXPIRED" => Ok(IdPoorStatus::Expired),
        other => Err(bad("idpoor status", other)),
    }
}

// ---- GOV/MOEYS/EXAM/bacii-result ----

/// Body of `bacii-result`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BaciiResultResponse {
    pub found: bool,
    #[serde(default)]
    pub result: Option<BaciiWire>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BaciiWire {
    pub exam_year: u16,
    pub candidate_number: String,
    /// `A`–`F`
    pub overall_grade: String,
    #[serde(default)]
    pub subjects: Vec<SubjectWire>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubjectWire {
    pub name_km: String,
    pub name_en: String,
    pub grade: String,
}

/// Parses a BacII grade letter.
pub fn grade(letter: &str) -> Result<BacIIGrade, WireError> {
    BacIIGrade::ALL
        .into_iter()
        .find(|g| g.letter().eq_ignore_ascii_case(letter.trim()))
        .ok_or_else(|| bad("grade", letter))
}

impl From<&ExamResult> for BaciiWire {
    fn from(r: &ExamResult) -> Self {
        Self {
            exam_year: r.exam_year,
            candidate_number: r.candidate_number.clone(),
            overall_grade: r.grade.letter().into(),
            subjects: r
                .subjects
                .iter()
                .map(|s| SubjectWire {
                    name_km: s.subject.km.clone(),
                    name_en: s.subject.en.clone(),
                    grade: s.grade.letter().into(),
                })
                .collect(),
        }
    }
}

impl TryFrom<BaciiWire> for ExamResult {
    type Error = WireError;

    fn try_from(w: BaciiWire) -> Result<Self, WireError> {
        Ok(ExamResult {
            exam_year: w.exam_year,
            candidate_number: w.candidate_number,
            grade: grade(&w.overall_grade)?,
            subjects: w
                .subjects
                .into_iter()
                .map(|s| {
                    Ok(SubjectGrade {
                        subject: LocalizedText::new(s.name_km, s.name_en),
                        grade: grade(&s.grade)?,
                    })
                })
                .collect::<Result<_, WireError>>()?,
        })
    }
}

// ---- GOV/MOEYS/HEI/enrollment ----

/// Body of `enrollment`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnrollmentResponse {
    pub found: bool,
    #[serde(default)]
    pub enrollment: Option<EnrollmentWire>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnrollmentWire {
    pub institution_name_km: String,
    pub institution_name_en: String,
    pub programme_name_km: String,
    pub programme_name_en: String,
    pub year_of_study: u8,
    /// `ACTIVE | DEFERRED | WITHDRAWN`
    pub status: String,
    #[serde(default)]
    pub academic_year: Option<String>,
}

impl From<&Enrollment> for EnrollmentWire {
    fn from(r: &Enrollment) -> Self {
        Self {
            institution_name_km: r.institution.km.clone(),
            institution_name_en: r.institution.en.clone(),
            programme_name_km: r.programme.km.clone(),
            programme_name_en: r.programme.en.clone(),
            year_of_study: r.year_of_study,
            status: match r.status {
                EnrollmentStatus::Active => "ACTIVE",
                EnrollmentStatus::Deferred => "DEFERRED",
                EnrollmentStatus::Withdrawn => "WITHDRAWN",
            }
            .into(),
            academic_year: r.academic_year.clone(),
        }
    }
}

impl TryFrom<EnrollmentWire> for Enrollment {
    type Error = WireError;

    fn try_from(w: EnrollmentWire) -> Result<Self, WireError> {
        Ok(Enrollment {
            institution: LocalizedText::new(w.institution_name_km, w.institution_name_en),
            programme: LocalizedText::new(w.programme_name_km, w.programme_name_en),
            year_of_study: w.year_of_study,
            status: match w.status.as_str() {
                "ACTIVE" => EnrollmentStatus::Active,
                "DEFERRED" => EnrollmentStatus::Deferred,
                "WITHDRAWN" => EnrollmentStatus::Withdrawn,
                other => return Err(bad("enrollment status", other)),
            },
            academic_year: w.academic_year,
        })
    }
}

/// X-Road-style error body (`{type, message, detail}`), sent with the
/// `X-Road-Error` header.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct XRoadErrorBody {
    #[serde(rename = "type")]
    pub kind: String,
    pub message: String,
    #[serde(default)]
    pub detail: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::fixtures;

    #[test]
    fn domain_records_round_trip_through_the_wire() {
        for p in fixtures::personas() {
            if let Some(r) = p.evidence.idpoor.data() {
                assert_eq!(&IdPoorRecord::try_from(HouseholdWire::from(r)).unwrap(), r);
            }
            if let Some(r) = p.evidence.exam.data() {
                assert_eq!(&ExamResult::try_from(BaciiWire::from(r)).unwrap(), r);
            }
            if let Some(r) = p.evidence.enrollment.data() {
                assert_eq!(&Enrollment::try_from(EnrollmentWire::from(r)).unwrap(), r);
            }
        }
    }

    #[test]
    fn unknown_codes_are_rejected() {
        let mut w = HouseholdWire::from(fixtures::sophea().evidence.idpoor.data().unwrap());
        w.status = "MAYBE".into();
        assert!(IdPoorRecord::try_from(w.clone()).is_err());
        w.status = "ELIGIBLE".into();
        w.poverty_level = Some(3);
        assert!(IdPoorRecord::try_from(w).is_err());
        assert!(grade("Z").is_err());
        assert_eq!(grade(" b ").unwrap(), BacIIGrade::B);
    }
}
