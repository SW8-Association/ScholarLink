//! Demo fixtures: the seeded programme and personas from CLAUDE.md section 5.
//! They mirror `seed/personas.json` (written in Phase 2). They are demo data,
//! not real people. Available to tests and, with the `fixtures` feature, to
//! other crates' tests.

use time::Date;
use time::macros::{date, datetime};
use uuid::Uuid;

use crate::ids::ProgramId;
use crate::program::{Criteria, Declaration, ScholarshipProgram};
use crate::records::{
    BacIIGrade, Enrollment, EnrollmentStatus, Evidence, ExamResult, IdPoorRecord, IdPoorStatus,
    Lookup, PovertyLevel, RecordKind, SubjectGrade, UnavailableReason,
};
use crate::text::LocalizedText;

/// The demo day.
pub const TODAY: Date = date!(2026 - 12 - 12);

/// A seeded applicant.
#[derive(Debug, Clone)]
pub struct Persona {
    pub key: &'static str,
    pub name: LocalizedText,
    pub province: LocalizedText,
    pub declaration: Declaration,
    pub evidence: Evidence,
}

/// The seeded national scholarship programme (low-income targeted, BacII C or better).
pub fn moeys_program() -> ScholarshipProgram {
    ScholarshipProgram {
        id: ProgramId(Uuid::from_u128(0x0193_b8f4_0000_7000_8000_0000_0000_0001)),
        code: "MOEYS-2027".into(),
        name: LocalizedText::new(
            "អាហារូបករណ៍ថ្នាក់ឧត្តមសិក្សា ឆ្នាំ 2027",
            "Higher Education Scholarship 2027",
        ),
        provider: LocalizedText::new(
            "ក្រសួងអប់រំ យុវជន និងកីឡា",
            "Ministry of Education, Youth and Sport",
        ),
        summary: LocalizedText::new(
            "សម្រាប់និស្សិតឆ្នាំទី១ មកពីគ្រួសារមានចំណូលទាប ដែលប្រឡងជាប់បាក់ឌុបនិទ្ទេស C ឬខ្ពស់ជាងនេះ។",
            "For first-year students from low-income families who passed the BacII with grade C or better.",
        ),
        deadline: date!(2027 - 01 - 31),
        seats: 120,
        required_records: RecordKind::ALL.to_vec(),
        criteria: Criteria {
            low_income_targeted: true,
            min_bacii_grade: BacIIGrade::C,
            require_active_enrollment: true,
        },
        consent_valid_until: date!(2027 - 03 - 31),
    }
}

fn verified<T>(record: RecordKind, data: T, n: u128) -> Lookup<T> {
    Lookup::Verified {
        data,
        source: record.default_source(),
        fetched_at: datetime!(2026-12-12 10:42 +7),
        xroad_id: Uuid::from_u128(0x0193_b8f4_1111_7000_8000_0000_0000_0000 + n).to_string(),
    }
}

/// A "not found" answer from the record's ministry.
pub fn not_found<T>(record: RecordKind) -> Lookup<T> {
    Lookup::NotFound {
        source: record.default_source(),
        fetched_at: datetime!(2026-12-12 10:42 +7),
        xroad_id: Uuid::from_u128(0x0193_b8f4_2222_7000_8000_0000_0000_0000).to_string(),
    }
}

fn idpoor(
    level: PovertyLevel,
    status: IdPoorStatus,
    valid_until: Date,
    n: u128,
) -> Lookup<IdPoorRecord> {
    verified(
        RecordKind::IdPoor,
        IdPoorRecord {
            household_id: format!("HH-{n:04}"),
            status,
            level: Some(level),
            assessed_on: Some(date!(2025 - 03 - 15)),
            valid_until,
        },
        n,
    )
}

fn exam(grade: BacIIGrade, candidate: &str, n: u128) -> Lookup<ExamResult> {
    verified(
        RecordKind::BacII,
        ExamResult {
            exam_year: 2026,
            candidate_number: candidate.into(),
            grade,
            subjects: vec![
                SubjectGrade {
                    subject: LocalizedText::new("គណិតវិទ្យា", "Mathematics"),
                    grade,
                },
                SubjectGrade {
                    subject: LocalizedText::new("អក្សរសាស្ត្រខ្មែរ", "Khmer literature"),
                    grade: BacIIGrade::B,
                },
            ],
        },
        n + 100,
    )
}

fn enrollment(status: EnrollmentStatus, n: u128) -> Lookup<Enrollment> {
    verified(
        RecordKind::Enrollment,
        Enrollment {
            institution: LocalizedText::new("វិទ្យាស្ថានសេតិក", "SETEC Institute"),
            programme: LocalizedText::new("វិទ្យាសាស្ត្រកុំព្យូទ័រ", "Computer Science"),
            year_of_study: 1,
            status,
            academic_year: Some("2026-2027".into()),
        },
        n + 200,
    )
}

/// Sophea, Preah Vihear: IDPoor Level 1 valid, BacII B, active. All checks pass.
pub fn sophea() -> Persona {
    Persona {
        key: "sophea",
        name: LocalizedText::new("ចាន់ សុភា", "Chan Sophea"),
        province: LocalizedText::new("ព្រះវិហារ", "Preah Vihear"),
        declaration: Declaration {
            low_income_household: true,
            ..Declaration::default()
        },
        evidence: Evidence {
            idpoor: idpoor(
                PovertyLevel::Level1,
                IdPoorStatus::Eligible,
                date!(2027 - 06 - 30),
                1,
            ),
            exam: exam(BacIIGrade::B, "PVH-2026-004512", 1),
            enrollment: enrollment(EnrollmentStatus::Active, 1),
        },
    }
}

/// Dara, Phnom Penh: declared low income, not in IDPoor, BacII A, active.
pub fn dara() -> Persona {
    Persona {
        key: "dara",
        name: LocalizedText::new("លឹម តារា", "Lim Dara"),
        province: LocalizedText::new("ភ្នំពេញ", "Phnom Penh"),
        declaration: Declaration {
            low_income_household: true,
            ..Declaration::default()
        },
        evidence: Evidence {
            idpoor: not_found(RecordKind::IdPoor),
            exam: exam(BacIIGrade::A, "PNP-2026-018833", 2),
            enrollment: enrollment(EnrollmentStatus::Active, 2),
        },
    }
}

/// Bopha, Kampot: IDPoor Level 2 expired, BacII C, active.
pub fn bopha() -> Persona {
    Persona {
        key: "bopha",
        name: LocalizedText::new("សុខ បុប្ផា", "Sok Bopha"),
        province: LocalizedText::new("កំពត", "Kampot"),
        declaration: Declaration {
            low_income_household: true,
            ..Declaration::default()
        },
        evidence: Evidence {
            idpoor: idpoor(
                PovertyLevel::Level2,
                IdPoorStatus::Expired,
                date!(2026 - 08 - 31),
                3,
            ),
            exam: exam(BacIIGrade::C, "KPT-2026-007741", 3),
            enrollment: enrollment(EnrollmentStatus::Active, 3),
        },
    }
}

/// Vichea, Ratanakiri: the IDPoor service times out, BacII B, active.
pub fn vichea() -> Persona {
    Persona {
        key: "vichea",
        name: LocalizedText::new("រ៉ា វិជ្ជា", "Ra Vichea"),
        province: LocalizedText::new("រតនគិរី", "Ratanakiri"),
        declaration: Declaration {
            low_income_household: true,
            ..Declaration::default()
        },
        evidence: Evidence {
            idpoor: Lookup::Unavailable {
                source: RecordKind::IdPoor.default_source(),
                reason: UnavailableReason::Timeout,
                retry_after_secs: Some(5),
            },
            exam: exam(BacIIGrade::B, "RTK-2026-002209", 4),
            enrollment: enrollment(EnrollmentStatus::Active, 4),
        },
    }
}

/// Vichea after the IDPoor service recovers: Level 2, valid.
pub fn vichea_recovered() -> Persona {
    let mut p = vichea();
    p.evidence.idpoor = idpoor(
        PovertyLevel::Level2,
        IdPoorStatus::Eligible,
        date!(2027 - 09 - 30),
        4,
    );
    p
}

/// Sokha, Siem Reap: IDPoor Level 1, BacII B, enrollment deferred.
pub fn sokha() -> Persona {
    Persona {
        key: "sokha",
        name: LocalizedText::new("ហេង សុខា", "Heng Sokha"),
        province: LocalizedText::new("សៀមរាប", "Siem Reap"),
        declaration: Declaration {
            low_income_household: true,
            ..Declaration::default()
        },
        evidence: Evidence {
            idpoor: idpoor(
                PovertyLevel::Level1,
                IdPoorStatus::Eligible,
                date!(2027 - 05 - 31),
                5,
            ),
            exam: exam(BacIIGrade::B, "SRP-2026-011907", 5),
            enrollment: enrollment(EnrollmentStatus::Deferred, 5),
        },
    }
}

/// All five seeded applicants.
pub fn personas() -> Vec<Persona> {
    vec![sophea(), dara(), bopha(), vichea(), sokha()]
}

/// Edits a verified IDPoor record in place (test helper).
pub fn set_idpoor(ev: &mut Evidence, f: impl FnOnce(&mut IdPoorRecord)) {
    if let Lookup::Verified { data, .. } = &mut ev.idpoor {
        f(data);
    }
}

/// Edits a verified exam result in place (test helper).
pub fn set_exam(ev: &mut Evidence, f: impl FnOnce(&mut ExamResult)) {
    if let Lookup::Verified { data, .. } = &mut ev.exam {
        f(data);
    }
}

/// Edits a verified enrollment in place (test helper).
pub fn set_enrollment(ev: &mut Evidence, f: impl FnOnce(&mut Enrollment)) {
    if let Lookup::Verified { data, .. } = &mut ev.enrollment {
        f(data);
    }
}
