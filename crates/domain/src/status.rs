//! The application state machine. Every status change goes through the one
//! function [`transition`], which checks the actor's role, the current status
//! and the command's data, and returns the new status plus the event to append.
//!
//! ```text
//! Draft ──Submit──▶ Submitted ──BeginVerification──▶ Verifying ──RecordsSettled──▶ UnderReview
//!                                                    ▲   │ VerificationDeferred (retry, stays)
//!                                                    └───┘
//! UnderReview ──Decide──▶ Approved | Waitlisted | Rejected      Waitlisted ──Decide──▶ Approved | Rejected
//! UnderReview ──RequestInfo──▶ NeedsInfo ──ProvideInfo──▶ UnderReview
//! UnderReview | NeedsInfo | Waitlisted ──RequestReverify──▶ Verifying
//! any non-terminal ──Withdraw──▶ Withdrawn
//! ```

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::ids::UserId;
use crate::records::RecordKind;

/// Longest decision or request reason we accept, in characters.
pub const MAX_REASON_CHARS: usize = 2000;

/// Where an application is in its life.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApplicationStatus {
    Draft,
    Submitted,
    Verifying,
    UnderReview,
    NeedsInfo,
    Approved,
    Waitlisted,
    Rejected,
    Withdrawn,
}

impl ApplicationStatus {
    pub const ALL: [ApplicationStatus; 9] = [
        Self::Draft,
        Self::Submitted,
        Self::Verifying,
        Self::UnderReview,
        Self::NeedsInfo,
        Self::Approved,
        Self::Waitlisted,
        Self::Rejected,
        Self::Withdrawn,
    ];

    /// No further transitions are possible (appeals are out of MVP scope).
    pub const fn is_terminal(self) -> bool {
        matches!(self, Self::Approved | Self::Rejected | Self::Withdrawn)
    }

    /// The committee has made a decision.
    pub const fn is_decided(self) -> bool {
        matches!(self, Self::Approved | Self::Waitlisted | Self::Rejected)
    }

    /// The application is in the committee's queue.
    pub const fn is_in_review_queue(self) -> bool {
        matches!(self, Self::UnderReview | Self::Waitlisted)
    }
}

/// The kind of actor, for authorization.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Student,
    Reviewer,
    Chair,
    /// Assisted-application officer (stretch).
    Officer,
    /// ScholarLink itself (verification worker).
    System,
}

impl Role {
    pub const ALL: [Role; 5] = [
        Self::Student,
        Self::Reviewer,
        Self::Chair,
        Self::Officer,
        Self::System,
    ];

    /// Committee members: reviewers and the chair.
    pub const fn is_committee(self) -> bool {
        matches!(self, Self::Reviewer | Self::Chair)
    }

    /// May act for the student (the student, or an officer with the student present).
    pub const fn acts_for_student(self) -> bool {
        matches!(self, Self::Student | Self::Officer)
    }
}

/// Who performed an action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "role", content = "user_id", rename_all = "snake_case")]
pub enum Actor {
    Student(UserId),
    Reviewer(UserId),
    Chair(UserId),
    Officer(UserId),
    System,
}

impl Actor {
    pub const fn role(&self) -> Role {
        match self {
            Actor::Student(_) => Role::Student,
            Actor::Reviewer(_) => Role::Reviewer,
            Actor::Chair(_) => Role::Chair,
            Actor::Officer(_) => Role::Officer,
            Actor::System => Role::System,
        }
    }

    pub const fn user_id(&self) -> Option<UserId> {
        match self {
            Actor::Student(id) | Actor::Reviewer(id) | Actor::Chair(id) | Actor::Officer(id) => {
                Some(*id)
            }
            Actor::System => None,
        }
    }
}

/// A committee decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DecisionOutcome {
    Approve,
    Waitlist,
    Reject,
}

impl DecisionOutcome {
    pub const ALL: [DecisionOutcome; 3] = [Self::Approve, Self::Waitlist, Self::Reject];

    pub const fn resulting_status(self) -> ApplicationStatus {
        match self {
            Self::Approve => ApplicationStatus::Approved,
            Self::Waitlist => ApplicationStatus::Waitlisted,
            Self::Reject => ApplicationStatus::Rejected,
        }
    }
}

/// Something an actor asks the application to do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Command {
    /// Student: send the application to the committee.
    Submit,
    /// System: start (or resume) fetching records through CamDX.
    BeginVerification,
    /// System: every record has a definite answer; hand over to the committee.
    RecordsSettled,
    /// System: a ministry service is unavailable; stay in Verifying and retry.
    VerificationDeferred {
        records: Vec<RecordKind>,
        retry_after_secs: Option<u32>,
    },
    /// Committee: fetch records again (e.g. after a service was unavailable).
    RequestReverify,
    /// Committee: ask the student for more information.
    RequestInfo { reason: String },
    /// Student: answer the committee's request.
    ProvideInfo { note: Option<String> },
    /// Committee: decide, with a written reason.
    Decide {
        outcome: DecisionOutcome,
        reason: String,
    },
    /// Student: withdraw the application.
    Withdraw,
}

/// [`Command`] without its data, for errors and authorization tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CommandKind {
    Submit,
    BeginVerification,
    RecordsSettled,
    VerificationDeferred,
    RequestReverify,
    RequestInfo,
    ProvideInfo,
    Decide,
    Withdraw,
}

impl CommandKind {
    pub const ALL: [CommandKind; 9] = [
        Self::Submit,
        Self::BeginVerification,
        Self::RecordsSettled,
        Self::VerificationDeferred,
        Self::RequestReverify,
        Self::RequestInfo,
        Self::ProvideInfo,
        Self::Decide,
        Self::Withdraw,
    ];

    /// Whether `role` may issue this command at all.
    pub const fn allowed_for(self, role: Role) -> bool {
        match self {
            Self::Submit | Self::ProvideInfo | Self::Withdraw => role.acts_for_student(),
            Self::BeginVerification | Self::RecordsSettled | Self::VerificationDeferred => {
                matches!(role, Role::System)
            }
            Self::RequestReverify | Self::RequestInfo | Self::Decide => role.is_committee(),
        }
    }
}

impl Command {
    pub const fn kind(&self) -> CommandKind {
        match self {
            Command::Submit => CommandKind::Submit,
            Command::BeginVerification => CommandKind::BeginVerification,
            Command::RecordsSettled => CommandKind::RecordsSettled,
            Command::VerificationDeferred { .. } => CommandKind::VerificationDeferred,
            Command::RequestReverify => CommandKind::RequestReverify,
            Command::RequestInfo { .. } => CommandKind::RequestInfo,
            Command::ProvideInfo { .. } => CommandKind::ProvideInfo,
            Command::Decide { .. } => CommandKind::Decide,
            Command::Withdraw => CommandKind::Withdraw,
        }
    }
}

/// What happened, as stored in the append-only event log and shown on the timeline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EventKind {
    /// Not a transition: the application was started (status Draft).
    Created,
    /// Not a transition: the student consented to records being fetched.
    ConsentGranted {
        records: Vec<RecordKind>,
    },
    /// Not a transition: the student revoked consent.
    ConsentRevoked,
    /// Not a transition: one record came back from CamDX.
    RecordResolved {
        record: RecordKind,
    },
    Submitted,
    VerificationStarted,
    VerificationRetryScheduled {
        records: Vec<RecordKind>,
        retry_after_secs: Option<u32>,
    },
    VerificationCompleted,
    ReverifyRequested,
    InfoRequested {
        reason: String,
    },
    InfoProvided {
        note: Option<String>,
    },
    Decided {
        outcome: DecisionOutcome,
        reason: String,
    },
    Withdrawn,
}

/// An event emitted by a transition (or a non-transition fact), before the
/// store adds its id and timestamp.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    pub kind: EventKind,
    pub from: ApplicationStatus,
    pub to: ApplicationStatus,
    pub actor: Actor,
}

impl Event {
    /// An event that records a fact without changing status.
    pub const fn fact(kind: EventKind, status: ApplicationStatus, actor: Actor) -> Self {
        Self {
            kind,
            from: status,
            to: status,
            actor,
        }
    }
}

/// Why a command was refused.
#[derive(Debug, Clone, PartialEq, Eq, Error, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum TransitionError {
    #[error("{role:?} may not {command:?}")]
    Forbidden { role: Role, command: CommandKind },
    #[error("cannot {command:?} an application that is {from:?}")]
    NotAllowed {
        from: ApplicationStatus,
        command: CommandKind,
    },
    #[error("a written reason is required")]
    ReasonRequired,
    #[error("the reason is longer than {MAX_REASON_CHARS} characters")]
    ReasonTooLong,
}

fn checked_reason(reason: &str) -> Result<String, TransitionError> {
    let trimmed = reason.trim();
    if trimmed.is_empty() {
        return Err(TransitionError::ReasonRequired);
    }
    if trimmed.chars().count() > MAX_REASON_CHARS {
        return Err(TransitionError::ReasonTooLong);
    }
    Ok(trimmed.to_owned())
}

/// The single place where an application changes status.
///
/// Checks, in order: the actor's role may issue the command; the command is
/// legal from `from`; the command's data is valid (reasons). Returns the new
/// status and the event to append.
pub fn transition(
    from: ApplicationStatus,
    command: &Command,
    actor: &Actor,
) -> Result<(ApplicationStatus, Event), TransitionError> {
    use ApplicationStatus as S;

    let kind = command.kind();
    if !kind.allowed_for(actor.role()) {
        return Err(TransitionError::Forbidden {
            role: actor.role(),
            command: kind,
        });
    }
    let not_allowed = || TransitionError::NotAllowed {
        from,
        command: kind,
    };

    let (to, event) = match (from, command) {
        (S::Draft, Command::Submit) => (S::Submitted, EventKind::Submitted),
        (S::Submitted, Command::BeginVerification) => {
            (S::Verifying, EventKind::VerificationStarted)
        }
        (S::Verifying, Command::RecordsSettled) => {
            (S::UnderReview, EventKind::VerificationCompleted)
        }
        (
            S::Verifying,
            Command::VerificationDeferred {
                records,
                retry_after_secs,
            },
        ) => (
            S::Verifying,
            EventKind::VerificationRetryScheduled {
                records: records.clone(),
                retry_after_secs: *retry_after_secs,
            },
        ),
        (S::UnderReview | S::NeedsInfo | S::Waitlisted, Command::RequestReverify) => {
            (S::Verifying, EventKind::ReverifyRequested)
        }
        (S::UnderReview, Command::RequestInfo { reason }) => (
            S::NeedsInfo,
            EventKind::InfoRequested {
                reason: checked_reason(reason)?,
            },
        ),
        (S::NeedsInfo, Command::ProvideInfo { note }) => (
            S::UnderReview,
            EventKind::InfoProvided {
                note: note
                    .as_deref()
                    .map(str::trim)
                    .filter(|n| !n.is_empty())
                    .map(str::to_owned),
            },
        ),
        (S::UnderReview, Command::Decide { outcome, reason })
        | (
            S::Waitlisted,
            Command::Decide {
                outcome: outcome @ (DecisionOutcome::Approve | DecisionOutcome::Reject),
                reason,
            },
        ) => (
            outcome.resulting_status(),
            EventKind::Decided {
                outcome: *outcome,
                reason: checked_reason(reason)?,
            },
        ),
        (s, Command::Withdraw) if !s.is_terminal() => (S::Withdrawn, EventKind::Withdrawn),
        _ => return Err(not_allowed()),
    };

    Ok((
        to,
        Event {
            kind: event,
            from,
            to,
            actor: *actor,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ApplicationStatus as S;
    use proptest::prelude::*;
    use std::collections::HashSet;
    use uuid::Uuid;

    fn actor_for(role: Role) -> Actor {
        let id = UserId(Uuid::from_u128(7));
        match role {
            Role::Student => Actor::Student(id),
            Role::Reviewer => Actor::Reviewer(id),
            Role::Chair => Actor::Chair(id),
            Role::Officer => Actor::Officer(id),
            Role::System => Actor::System,
        }
    }

    fn sample(kind: CommandKind) -> Command {
        match kind {
            CommandKind::Submit => Command::Submit,
            CommandKind::BeginVerification => Command::BeginVerification,
            CommandKind::RecordsSettled => Command::RecordsSettled,
            CommandKind::VerificationDeferred => Command::VerificationDeferred {
                records: vec![RecordKind::IdPoor],
                retry_after_secs: Some(5),
            },
            CommandKind::RequestReverify => Command::RequestReverify,
            CommandKind::RequestInfo => Command::RequestInfo {
                reason: "Please confirm your enrollment year.".into(),
            },
            CommandKind::ProvideInfo => Command::ProvideInfo {
                note: Some("I am in year 1.".into()),
            },
            CommandKind::Decide => Command::Decide {
                outcome: DecisionOutcome::Approve,
                reason: "All checks pass; IDPoor Level 1.".into(),
            },
            CommandKind::Withdraw => Command::Withdraw,
        }
    }

    /// The complete table of legal (from, command) → to, written out by hand,
    /// independently of `transition`. Decide uses the Approve sample.
    #[allow(clippy::match_same_arms)] // one row per legal pair reads as a table
    fn expected(from: S, kind: CommandKind) -> Option<S> {
        use CommandKind as C;
        match (from, kind) {
            (S::Draft, C::Submit) => Some(S::Submitted),
            (S::Submitted, C::BeginVerification) => Some(S::Verifying),
            (S::Verifying, C::RecordsSettled) => Some(S::UnderReview),
            (S::Verifying, C::VerificationDeferred) => Some(S::Verifying),
            (S::UnderReview | S::NeedsInfo | S::Waitlisted, C::RequestReverify) => {
                Some(S::Verifying)
            }
            (S::UnderReview, C::RequestInfo) => Some(S::NeedsInfo),
            (S::NeedsInfo, C::ProvideInfo) => Some(S::UnderReview),
            (S::UnderReview | S::Waitlisted, C::Decide) => Some(S::Approved),
            (
                S::Draft
                | S::Submitted
                | S::Verifying
                | S::UnderReview
                | S::NeedsInfo
                | S::Waitlisted,
                C::Withdraw,
            ) => Some(S::Withdrawn),
            _ => None,
        }
    }

    #[test]
    fn every_status_command_role_combination_matches_the_table() {
        let mut legal = 0;
        for from in S::ALL {
            for kind in CommandKind::ALL {
                for role in Role::ALL {
                    let result = transition(from, &sample(kind), &actor_for(role));
                    match (kind.allowed_for(role), expected(from, kind)) {
                        (false, _) => assert_eq!(
                            result,
                            Err(TransitionError::Forbidden {
                                role,
                                command: kind
                            }),
                            "{from:?} {kind:?} {role:?}"
                        ),
                        (true, None) => assert_eq!(
                            result,
                            Err(TransitionError::NotAllowed {
                                from,
                                command: kind
                            }),
                            "{from:?} {kind:?} {role:?}"
                        ),
                        (true, Some(to)) => {
                            legal += 1;
                            let (got, event) = result.unwrap();
                            assert_eq!(got, to, "{from:?} {kind:?} {role:?}");
                            assert_eq!(event.from, from);
                            assert_eq!(event.to, to);
                            assert_eq!(event.actor.role(), role);
                        }
                    }
                }
            }
        }
        // 17 legal (from, command) pairs; system commands have 1 permitted
        // role, student and committee commands have 2. That gives 31.
        assert_eq!(legal, 31);
    }

    #[test]
    fn decide_outcomes_map_to_statuses() {
        let chair = actor_for(Role::Chair);
        for outcome in DecisionOutcome::ALL {
            let cmd = Command::Decide {
                outcome,
                reason: "Reason".into(),
            };
            let (to, event) = transition(S::UnderReview, &cmd, &chair).unwrap();
            assert_eq!(to, outcome.resulting_status());
            assert_eq!(
                event.kind,
                EventKind::Decided {
                    outcome,
                    reason: "Reason".into()
                }
            );
        }
    }

    #[test]
    fn waitlisted_can_be_approved_or_rejected_but_not_waitlisted_again() {
        let r = actor_for(Role::Reviewer);
        let decide = |outcome| Command::Decide {
            outcome,
            reason: "Seat freed up".into(),
        };
        assert_eq!(
            transition(S::Waitlisted, &decide(DecisionOutcome::Approve), &r)
                .unwrap()
                .0,
            S::Approved
        );
        assert_eq!(
            transition(S::Waitlisted, &decide(DecisionOutcome::Reject), &r)
                .unwrap()
                .0,
            S::Rejected
        );
        assert_eq!(
            transition(S::Waitlisted, &decide(DecisionOutcome::Waitlist), &r),
            Err(TransitionError::NotAllowed {
                from: S::Waitlisted,
                command: CommandKind::Decide
            })
        );
    }

    #[test]
    fn decisions_and_info_requests_need_a_reason() {
        let r = actor_for(Role::Reviewer);
        for reason in ["", "   \n\t "] {
            assert_eq!(
                transition(
                    S::UnderReview,
                    &Command::Decide {
                        outcome: DecisionOutcome::Reject,
                        reason: reason.into()
                    },
                    &r
                ),
                Err(TransitionError::ReasonRequired)
            );
            assert_eq!(
                transition(
                    S::UnderReview,
                    &Command::RequestInfo {
                        reason: reason.into()
                    },
                    &r
                ),
                Err(TransitionError::ReasonRequired)
            );
        }
        let long = "ក".repeat(MAX_REASON_CHARS + 1);
        assert_eq!(
            transition(
                S::UnderReview,
                &Command::Decide {
                    outcome: DecisionOutcome::Approve,
                    reason: long
                },
                &r
            ),
            Err(TransitionError::ReasonTooLong)
        );
        let (_, event) = transition(
            S::UnderReview,
            &Command::Decide {
                outcome: DecisionOutcome::Approve,
                reason: "  Strong need.  ".into(),
            },
            &r,
        )
        .unwrap();
        assert_eq!(
            event.kind,
            EventKind::Decided {
                outcome: DecisionOutcome::Approve,
                reason: "Strong need.".into()
            }
        );
    }

    #[test]
    fn terminal_statuses_accept_nothing() {
        for from in S::ALL.into_iter().filter(|s| s.is_terminal()) {
            for kind in CommandKind::ALL {
                for role in Role::ALL {
                    assert!(transition(from, &sample(kind), &actor_for(role)).is_err());
                }
            }
        }
    }

    fn arb_role() -> impl Strategy<Value = Role> {
        prop::sample::select(Role::ALL.to_vec())
    }

    fn arb_reason() -> impl Strategy<Value = String> {
        prop_oneof![
            Just(String::new()),
            Just("  ".to_owned()),
            "[a-zក-អ ]{1,40}"
        ]
    }

    fn arb_command() -> impl Strategy<Value = Command> {
        prop_oneof![
            Just(Command::Submit),
            Just(Command::BeginVerification),
            Just(Command::RecordsSettled),
            prop::option::of(0u32..60).prop_map(|retry_after_secs| {
                Command::VerificationDeferred {
                    records: vec![RecordKind::IdPoor],
                    retry_after_secs,
                }
            }),
            Just(Command::RequestReverify),
            arb_reason().prop_map(|reason| Command::RequestInfo { reason }),
            prop::option::of(arb_reason()).prop_map(|note| Command::ProvideInfo { note }),
            (
                prop::sample::select(DecisionOutcome::ALL.to_vec()),
                arb_reason()
            )
                .prop_map(|(outcome, reason)| Command::Decide { outcome, reason }),
            Just(Command::Withdraw),
        ]
    }

    proptest! {
        /// Random command sequences from Draft never reach an invalid state:
        /// events chain correctly, nothing leaves a terminal state, decisions
        /// come only from the committee with a reason, and nothing reaches the
        /// committee without passing through verification first.
        #[test]
        fn random_sequences_keep_invariants(
            steps in prop::collection::vec((arb_command(), arb_role()), 0..60)
        ) {
            let mut state = S::Draft;
            let mut visited: HashSet<S> = HashSet::from([S::Draft]);
            for (cmd, role) in steps {
                let actor = actor_for(role);
                match transition(state, &cmd, &actor) {
                    Ok((to, event)) => {
                        prop_assert!(!state.is_terminal(), "left terminal {state:?}");
                        prop_assert_eq!(event.from, state);
                        prop_assert_eq!(event.to, to);
                        prop_assert_eq!(event.actor, actor);
                        prop_assert!(cmd.kind().allowed_for(role));
                        if to.is_decided() && to != state {
                            prop_assert!(role.is_committee());
                            match &event.kind {
                                EventKind::Decided { reason, .. } => prop_assert!(!reason.trim().is_empty()),
                                other => prop_assert!(false, "decided via {other:?}"),
                            }
                        }
                        if to == S::Withdrawn {
                            prop_assert_eq!(&event.kind, &EventKind::Withdrawn);
                        }
                        if to == S::UnderReview {
                            prop_assert!(visited.contains(&S::Verifying), "reviewed before verification");
                        }
                        visited.insert(to);
                        state = to;
                    }
                    Err(TransitionError::ReasonRequired | TransitionError::ReasonTooLong) => {
                        let needs_reason = matches!(cmd, Command::Decide { .. } | Command::RequestInfo { .. });
                        prop_assert!(needs_reason, "reason error from {:?}", cmd.kind());
                    }
                    Err(_) => {}
                }
            }
        }
    }
}
