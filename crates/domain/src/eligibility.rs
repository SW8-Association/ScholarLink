//! Explainable eligibility checks. People decide: this module never rejects.
//! It turns evidence into a checklist (each item with a plain-language
//! explanation and its source), a set of flags for the reviewer, and a
//! priority band from verified need.

use serde::{Deserialize, Serialize};
use time::Date;

use crate::i18n::MsgKey;
use crate::program::{Declaration, ScholarshipProgram};
use crate::records::{
    BacIIGrade, Enrollment, EnrollmentStatus, Evidence, ExamResult, IdPoorRecord, IdPoorStatus,
    Lookup, PovertyLevel, RecordKind, SourceRef,
};

/// Which rule a check comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleId {
    /// The household is in IDPoor (low-income-targeted programmes only).
    #[serde(rename = "idpoor_status")]
    IdPoorStatus,
    /// The BacII grade meets the programme minimum.
    BacIIMinimumGrade,
    /// The student is actively enrolled.
    EnrollmentActive,
}

/// The result of one check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckOutcome {
    Pass,
    Fail,
    /// The record has not arrived yet (pending or service unavailable).
    Missing,
    /// The evidence needs a person's judgement (e.g. not found in IDPoor).
    NeedsHuman,
}

/// One line of the eligibility checklist.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Check {
    pub rule: RuleId,
    pub outcome: CheckOutcome,
    /// A whole sentence explaining the outcome (never concatenated).
    pub explain: MsgKey,
    /// The record the check is based on.
    pub evidence: Option<SourceRef>,
}

/// Something a reviewer should look at. Flags inform; they never decide.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Flag {
    /// Declared a low-income household, but IDPoor has no record or says not eligible.
    #[serde(rename = "self_declared_low_income_not_in_idpoor")]
    SelfDeclaredLowIncomeButNotInIdPoor,
    /// The IDPoor card has expired; the family needs renewal guidance.
    #[serde(rename = "idpoor_expired")]
    IdPoorExpired,
    /// Enrollment is deferred or withdrawn.
    EnrollmentNotActive,
    /// A ministry service did not answer; we are retrying.
    ServiceUnavailable { record: RecordKind },
    /// The ministry answered that it holds no record for this student.
    RecordNotFound { record: RecordKind },
    /// The BacII grade is below the programme minimum.
    BacIIBelowMinimum,
}

/// How much attention a flag needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FlagSeverity {
    /// Look at this before deciding.
    Attention,
    /// Context, usually temporary (e.g. a service retry).
    Info,
}

/// [`Flag`] without its data, for filtering the review queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FlagKind {
    #[serde(rename = "self_declared_low_income_not_in_idpoor")]
    SelfDeclaredLowIncomeButNotInIdPoor,
    #[serde(rename = "idpoor_expired")]
    IdPoorExpired,
    EnrollmentNotActive,
    ServiceUnavailable,
    RecordNotFound,
    BacIIBelowMinimum,
}

impl FlagKind {
    pub const ALL: [FlagKind; 6] = [
        Self::SelfDeclaredLowIncomeButNotInIdPoor,
        Self::IdPoorExpired,
        Self::EnrollmentNotActive,
        Self::ServiceUnavailable,
        Self::RecordNotFound,
        Self::BacIIBelowMinimum,
    ];
}

impl Flag {
    pub const fn kind(self) -> FlagKind {
        match self {
            Flag::SelfDeclaredLowIncomeButNotInIdPoor => {
                FlagKind::SelfDeclaredLowIncomeButNotInIdPoor
            }
            Flag::IdPoorExpired => FlagKind::IdPoorExpired,
            Flag::EnrollmentNotActive => FlagKind::EnrollmentNotActive,
            Flag::ServiceUnavailable { .. } => FlagKind::ServiceUnavailable,
            Flag::RecordNotFound { .. } => FlagKind::RecordNotFound,
            Flag::BacIIBelowMinimum => FlagKind::BacIIBelowMinimum,
        }
    }

    pub const fn severity(self) -> FlagSeverity {
        match self {
            Flag::ServiceUnavailable { .. } => FlagSeverity::Info,
            _ => FlagSeverity::Attention,
        }
    }
}

/// Priority from verified need. Not a score: a band reviewers can sort by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PriorityBand {
    /// Valid IDPoor Level 1.
    High,
    /// Valid IDPoor Level 2, or valid with no level given.
    Medium,
    /// No valid IDPoor coverage verified.
    Standard,
    /// The IDPoor record has not arrived yet.
    Undetermined,
}

/// The full, explainable result of evaluating an application.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Evaluation {
    pub checks: Vec<Check>,
    pub priority: PriorityBand,
    pub flags: Vec<Flag>,
}

impl Evaluation {
    /// Every check passed and nothing is flagged.
    pub fn all_clear(&self) -> bool {
        self.flags.is_empty() && self.checks.iter().all(|c| c.outcome == CheckOutcome::Pass)
    }

    /// No check is waiting for a record.
    pub fn is_complete(&self) -> bool {
        self.checks
            .iter()
            .all(|c| c.outcome != CheckOutcome::Missing)
    }

    /// The outcome of `rule`, if the programme checks it.
    pub fn outcome_of(&self, rule: RuleId) -> Option<CheckOutcome> {
        self.checks
            .iter()
            .find(|c| c.rule == rule)
            .map(|c| c.outcome)
    }

    pub fn has_flag(&self, flag: Flag) -> bool {
        self.flags.contains(&flag)
    }
}

/// Evaluates an application. Pure: same inputs, same checklist.
pub fn evaluate(
    program: &ScholarshipProgram,
    declaration: &Declaration,
    evidence: &Evidence,
    today: Date,
) -> Evaluation {
    let mut checks = Vec::with_capacity(3);
    let mut flags = Vec::new();

    if program.criteria.low_income_targeted {
        checks.push(check_idpoor(
            &evidence.idpoor,
            declaration,
            today,
            &mut flags,
        ));
    }
    checks.push(check_exam(
        &evidence.exam,
        program.criteria.min_bacii_grade,
        &mut flags,
    ));
    checks.push(check_enrollment(
        &evidence.enrollment,
        program.criteria.require_active_enrollment,
        &mut flags,
    ));

    Evaluation {
        checks,
        priority: priority_band(&evidence.idpoor, today),
        flags,
    }
}

fn priority_band(idpoor: &Lookup<IdPoorRecord>, today: Date) -> PriorityBand {
    match idpoor {
        Lookup::Pending { .. } | Lookup::Unavailable { .. } => PriorityBand::Undetermined,
        Lookup::Verified { data, .. } if data.is_valid_on(today) => match data.level {
            Some(PovertyLevel::Level1) => PriorityBand::High,
            Some(PovertyLevel::Level2) | None => PriorityBand::Medium,
        },
        Lookup::Verified { .. } | Lookup::NotFound { .. } => PriorityBand::Standard,
    }
}

/// What the ministry said, once it has answered.
enum Answer<'a, T> {
    Found(&'a T),
    NotFound,
}

/// Splits a lookup into a ministry answer, or a `Missing` check when the
/// record has not arrived (flagging an unavailable service).
fn answered<'a, T>(
    rule: RuleId,
    lookup: &'a Lookup<T>,
    flags: &mut Vec<Flag>,
) -> Result<Answer<'a, T>, Check> {
    match lookup {
        Lookup::Verified { data, .. } => Ok(Answer::Found(data)),
        Lookup::NotFound { .. } => Ok(Answer::NotFound),
        Lookup::Pending { source } => Err(Check {
            rule,
            outcome: CheckOutcome::Missing,
            explain: MsgKey::ExplainRecordPending,
            evidence: Some(source.clone()),
        }),
        Lookup::Unavailable { source, .. } => {
            flags.push(Flag::ServiceUnavailable {
                record: source.record,
            });
            Err(Check {
                rule,
                outcome: CheckOutcome::Missing,
                explain: MsgKey::ExplainRecordUnavailable,
                evidence: Some(source.clone()),
            })
        }
    }
}

fn check_idpoor(
    lookup: &Lookup<IdPoorRecord>,
    declaration: &Declaration,
    today: Date,
    flags: &mut Vec<Flag>,
) -> Check {
    let rule = RuleId::IdPoorStatus;
    let answer = match answered(rule, lookup, flags) {
        Ok(answer) => answer,
        Err(check) => return check,
    };
    let not_in_idpoor = |flags: &mut Vec<Flag>| {
        if declaration.low_income_household {
            flags.push(Flag::SelfDeclaredLowIncomeButNotInIdPoor);
        } else {
            flags.push(Flag::RecordNotFound {
                record: RecordKind::IdPoor,
            });
        }
    };
    let (outcome, explain) = match answer {
        Answer::NotFound => {
            not_in_idpoor(flags);
            (CheckOutcome::NeedsHuman, MsgKey::ExplainIdPoorNotFound)
        }
        Answer::Found(data) => {
            if data.is_valid_on(today) {
                let key = match data.level {
                    Some(PovertyLevel::Level1) => MsgKey::ExplainIdPoorValidLevel1,
                    Some(PovertyLevel::Level2) => MsgKey::ExplainIdPoorValidLevel2,
                    None => MsgKey::ExplainIdPoorValid,
                };
                (CheckOutcome::Pass, key)
            } else if data.is_expired_on(today) {
                flags.push(Flag::IdPoorExpired);
                (CheckOutcome::NeedsHuman, MsgKey::ExplainIdPoorExpired)
            } else if data.status == IdPoorStatus::Pending {
                (CheckOutcome::NeedsHuman, MsgKey::ExplainIdPoorPending)
            } else {
                // Assessed and not eligible: a fact for the reviewer, not a rejection.
                if declaration.low_income_household {
                    flags.push(Flag::SelfDeclaredLowIncomeButNotInIdPoor);
                }
                (CheckOutcome::Fail, MsgKey::ExplainIdPoorNotEligible)
            }
        }
    };
    Check {
        rule,
        outcome,
        explain,
        evidence: Some(lookup.source().clone()),
    }
}

fn check_exam(lookup: &Lookup<ExamResult>, minimum: BacIIGrade, flags: &mut Vec<Flag>) -> Check {
    let rule = RuleId::BacIIMinimumGrade;
    let answer = match answered(rule, lookup, flags) {
        Ok(answer) => answer,
        Err(check) => return check,
    };
    let (outcome, explain) = match answer {
        Answer::Found(data) if data.grade.meets(minimum) => {
            (CheckOutcome::Pass, MsgKey::ExplainBacIIMeetsMinimum)
        }
        Answer::Found(_) => {
            flags.push(Flag::BacIIBelowMinimum);
            (CheckOutcome::Fail, MsgKey::ExplainBacIIBelowMinimum)
        }
        Answer::NotFound => {
            flags.push(Flag::RecordNotFound {
                record: RecordKind::BacII,
            });
            (CheckOutcome::NeedsHuman, MsgKey::ExplainBacIINotFound)
        }
    };
    Check {
        rule,
        outcome,
        explain,
        evidence: Some(lookup.source().clone()),
    }
}

fn check_enrollment(
    lookup: &Lookup<Enrollment>,
    require_active: bool,
    flags: &mut Vec<Flag>,
) -> Check {
    let rule = RuleId::EnrollmentActive;
    let answer = match answered(rule, lookup, flags) {
        Ok(answer) => answer,
        Err(check) => return check,
    };
    let (outcome, explain) = match answer {
        Answer::Found(data) => match data.status {
            EnrollmentStatus::Active => (CheckOutcome::Pass, MsgKey::ExplainEnrollmentActive),
            status => {
                let key = if status == EnrollmentStatus::Deferred {
                    MsgKey::ExplainEnrollmentDeferred
                } else {
                    MsgKey::ExplainEnrollmentWithdrawn
                };
                if require_active {
                    flags.push(Flag::EnrollmentNotActive);
                    (CheckOutcome::Fail, key)
                } else {
                    (CheckOutcome::NeedsHuman, key)
                }
            }
        },
        Answer::NotFound => {
            flags.push(Flag::RecordNotFound {
                record: RecordKind::Enrollment,
            });
            (CheckOutcome::NeedsHuman, MsgKey::ExplainEnrollmentNotFound)
        }
    };
    Check {
        rule,
        outcome,
        explain,
        evidence: Some(lookup.source().clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{self, Persona, TODAY};
    use crate::records::UnavailableReason;

    fn eval(p: &Persona) -> Evaluation {
        evaluate(
            &fixtures::moeys_program(),
            &p.declaration,
            &p.evidence,
            TODAY,
        )
    }

    // ---- One test per seeded persona (the demo depends on these) ----

    #[test]
    fn sophea_all_checks_pass_high_priority() {
        let e = eval(&fixtures::sophea());
        assert!(e.all_clear(), "{e:#?}");
        assert_eq!(e.priority, PriorityBand::High);
        assert_eq!(e.checks.len(), 3);
        assert_eq!(
            e.checks[0].explain,
            MsgKey::ExplainIdPoorValidLevel1,
            "explains with the verified level"
        );
    }

    #[test]
    fn dara_is_flagged_self_declared_but_not_in_idpoor() {
        let e = eval(&fixtures::dara());
        assert_eq!(e.flags, vec![Flag::SelfDeclaredLowIncomeButNotInIdPoor]);
        assert_eq!(
            e.outcome_of(RuleId::IdPoorStatus),
            Some(CheckOutcome::NeedsHuman)
        );
        assert_eq!(
            e.outcome_of(RuleId::BacIIMinimumGrade),
            Some(CheckOutcome::Pass)
        );
        assert_eq!(
            e.outcome_of(RuleId::EnrollmentActive),
            Some(CheckOutcome::Pass)
        );
        assert_eq!(e.priority, PriorityBand::Standard);
        assert!(!e.all_clear());
    }

    #[test]
    fn bopha_is_flagged_idpoor_expired() {
        let e = eval(&fixtures::bopha());
        assert_eq!(e.flags, vec![Flag::IdPoorExpired]);
        assert_eq!(
            e.outcome_of(RuleId::IdPoorStatus),
            Some(CheckOutcome::NeedsHuman)
        );
        assert_eq!(e.checks[0].explain, MsgKey::ExplainIdPoorExpired);
        assert_eq!(
            e.outcome_of(RuleId::BacIIMinimumGrade),
            Some(CheckOutcome::Pass)
        );
        assert_eq!(e.priority, PriorityBand::Standard);
    }

    #[test]
    fn vichea_shows_service_unavailable_then_recovers() {
        let p = fixtures::vichea();
        let e = eval(&p);
        assert_eq!(
            e.flags,
            vec![Flag::ServiceUnavailable {
                record: RecordKind::IdPoor
            }]
        );
        assert_eq!(
            e.outcome_of(RuleId::IdPoorStatus),
            Some(CheckOutcome::Missing)
        );
        assert_eq!(e.priority, PriorityBand::Undetermined);
        assert!(!e.is_complete());
        // Never blamed: nothing fails because a service was down.
        assert!(e.checks.iter().all(|c| c.outcome != CheckOutcome::Fail));

        let recovered = fixtures::vichea_recovered();
        let e = eval(&recovered);
        assert!(e.all_clear(), "{e:#?}");
        assert!(e.is_complete());
    }

    #[test]
    fn sokha_is_flagged_enrollment_not_active() {
        let e = eval(&fixtures::sokha());
        assert_eq!(e.flags, vec![Flag::EnrollmentNotActive]);
        assert_eq!(
            e.outcome_of(RuleId::EnrollmentActive),
            Some(CheckOutcome::Fail)
        );
        assert_eq!(e.checks[2].explain, MsgKey::ExplainEnrollmentDeferred);
        assert_eq!(e.priority, PriorityBand::High);
    }

    // ---- Every rule, every branch ----

    #[test]
    fn idpoor_rule_branches() {
        let program = fixtures::moeys_program();
        let decl = Declaration::default();
        let base = fixtures::sophea().evidence;

        // Level 2 valid → pass, medium priority.
        let mut ev = base.clone();
        fixtures::set_idpoor(&mut ev, |r| r.level = Some(PovertyLevel::Level2));
        let e = evaluate(&program, &decl, &ev, TODAY);
        assert_eq!(e.checks[0].explain, MsgKey::ExplainIdPoorValidLevel2);
        assert_eq!(e.priority, PriorityBand::Medium);

        // Valid, no level (official sandbox) → pass, medium priority.
        let mut ev = base.clone();
        fixtures::set_idpoor(&mut ev, |r| r.level = None);
        let e = evaluate(&program, &decl, &ev, TODAY);
        assert_eq!(e.outcome_of(RuleId::IdPoorStatus), Some(CheckOutcome::Pass));
        assert_eq!(e.checks[0].explain, MsgKey::ExplainIdPoorValid);
        assert_eq!(e.priority, PriorityBand::Medium);

        // Eligible but valid_until passed → expired flag.
        let mut ev = base.clone();
        fixtures::set_idpoor(&mut ev, |r| {
            r.valid_until = time::macros::date!(2026 - 01 - 01);
        });
        let e = evaluate(&program, &decl, &ev, TODAY);
        assert_eq!(e.flags, vec![Flag::IdPoorExpired]);

        // Pending assessment → needs a person, no flag.
        let mut ev = base.clone();
        fixtures::set_idpoor(&mut ev, |r| r.status = IdPoorStatus::Pending);
        let e = evaluate(&program, &decl, &ev, TODAY);
        assert_eq!(
            e.outcome_of(RuleId::IdPoorStatus),
            Some(CheckOutcome::NeedsHuman)
        );
        assert_eq!(e.checks[0].explain, MsgKey::ExplainIdPoorPending);
        assert_eq!(e.flags, vec![]);

        // Not eligible, not declared → fail, no flag.
        let mut ev = base.clone();
        fixtures::set_idpoor(&mut ev, |r| r.status = IdPoorStatus::NotEligible);
        let e = evaluate(&program, &decl, &ev, TODAY);
        assert_eq!(e.outcome_of(RuleId::IdPoorStatus), Some(CheckOutcome::Fail));
        assert_eq!(e.flags, vec![]);
        assert_eq!(e.priority, PriorityBand::Standard);

        // Not eligible but declared low income → mismatch flag.
        let declared = Declaration {
            low_income_household: true,
            ..Declaration::default()
        };
        let e = evaluate(&program, &declared, &ev, TODAY);
        assert_eq!(e.flags, vec![Flag::SelfDeclaredLowIncomeButNotInIdPoor]);

        // Not found, not declared → needs a person, record-not-found flag.
        let mut ev = base.clone();
        ev.idpoor = fixtures::not_found(RecordKind::IdPoor);
        let e = evaluate(&program, &decl, &ev, TODAY);
        assert_eq!(
            e.flags,
            vec![Flag::RecordNotFound {
                record: RecordKind::IdPoor
            }]
        );
        assert_eq!(
            e.outcome_of(RuleId::IdPoorStatus),
            Some(CheckOutcome::NeedsHuman)
        );

        // Pending lookup → missing, undetermined priority.
        let mut ev = base.clone();
        ev.idpoor = Lookup::pending(RecordKind::IdPoor);
        let e = evaluate(&program, &decl, &ev, TODAY);
        assert_eq!(
            e.outcome_of(RuleId::IdPoorStatus),
            Some(CheckOutcome::Missing)
        );
        assert_eq!(e.priority, PriorityBand::Undetermined);
        assert_eq!(e.flags, vec![]);
    }

    #[test]
    fn idpoor_rule_is_skipped_when_programme_is_not_low_income_targeted() {
        let mut program = fixtures::moeys_program();
        program.criteria.low_income_targeted = false;
        let e = evaluate(
            &program,
            &fixtures::dara().declaration,
            &fixtures::dara().evidence,
            TODAY,
        );
        assert_eq!(e.outcome_of(RuleId::IdPoorStatus), None);
        assert_eq!(e.flags, vec![]);
        assert_eq!(e.checks.len(), 2);
    }

    #[test]
    fn bacii_rule_branches() {
        let program = fixtures::moeys_program(); // minimum C
        let decl = Declaration::default();
        for grade in BacIIGrade::ALL {
            let mut ev = fixtures::sophea().evidence;
            fixtures::set_exam(&mut ev, |r| r.grade = grade);
            let e = evaluate(&program, &decl, &ev, TODAY);
            let expected = if grade <= BacIIGrade::C {
                CheckOutcome::Pass
            } else {
                CheckOutcome::Fail
            };
            assert_eq!(
                e.outcome_of(RuleId::BacIIMinimumGrade),
                Some(expected),
                "{grade:?}"
            );
            assert_eq!(
                e.has_flag(Flag::BacIIBelowMinimum),
                expected == CheckOutcome::Fail
            );
        }
        let mut ev = fixtures::sophea().evidence;
        ev.exam = fixtures::not_found(RecordKind::BacII);
        let e = evaluate(&program, &decl, &ev, TODAY);
        assert_eq!(
            e.outcome_of(RuleId::BacIIMinimumGrade),
            Some(CheckOutcome::NeedsHuman)
        );
        assert!(e.has_flag(Flag::RecordNotFound {
            record: RecordKind::BacII
        }));

        let mut ev = fixtures::sophea().evidence;
        ev.exam = Lookup::Unavailable {
            source: RecordKind::BacII.default_source(),
            reason: UnavailableReason::ServiceError,
            retry_after_secs: None,
        };
        let e = evaluate(&program, &decl, &ev, TODAY);
        assert_eq!(
            e.outcome_of(RuleId::BacIIMinimumGrade),
            Some(CheckOutcome::Missing)
        );
        assert_eq!(
            e.priority,
            PriorityBand::High,
            "priority comes from IDPoor only"
        );
    }

    #[test]
    fn enrollment_rule_branches() {
        let mut program = fixtures::moeys_program();
        let decl = Declaration::default();
        let mut ev = fixtures::sophea().evidence;
        fixtures::set_enrollment(&mut ev, |r| r.status = EnrollmentStatus::Withdrawn);
        let e = evaluate(&program, &decl, &ev, TODAY);
        assert_eq!(
            e.outcome_of(RuleId::EnrollmentActive),
            Some(CheckOutcome::Fail)
        );
        assert_eq!(e.checks[2].explain, MsgKey::ExplainEnrollmentWithdrawn);
        assert!(e.has_flag(Flag::EnrollmentNotActive));

        program.criteria.require_active_enrollment = false;
        let e = evaluate(&program, &decl, &ev, TODAY);
        assert_eq!(
            e.outcome_of(RuleId::EnrollmentActive),
            Some(CheckOutcome::NeedsHuman)
        );
        assert!(!e.has_flag(Flag::EnrollmentNotActive));

        let mut ev = fixtures::sophea().evidence;
        ev.enrollment = fixtures::not_found(RecordKind::Enrollment);
        let e = evaluate(&fixtures::moeys_program(), &decl, &ev, TODAY);
        assert_eq!(
            e.outcome_of(RuleId::EnrollmentActive),
            Some(CheckOutcome::NeedsHuman)
        );
        assert_eq!(e.checks[2].explain, MsgKey::ExplainEnrollmentNotFound);
    }

    #[test]
    fn all_pending_evidence_is_incomplete_and_unflagged() {
        let e = evaluate(
            &fixtures::moeys_program(),
            &Declaration::default(),
            &Evidence::pending(),
            TODAY,
        );
        assert!(!e.is_complete());
        assert_eq!(e.flags, vec![]);
        assert!(e.checks.iter().all(|c| c.outcome == CheckOutcome::Missing));
        assert_eq!(e.priority, PriorityBand::Undetermined);
    }

    #[test]
    fn service_unavailable_is_info_and_others_need_attention() {
        assert_eq!(
            Flag::ServiceUnavailable {
                record: RecordKind::IdPoor
            }
            .severity(),
            FlagSeverity::Info
        );
        assert_eq!(
            Flag::SelfDeclaredLowIncomeButNotInIdPoor.severity(),
            FlagSeverity::Attention
        );
    }
}
