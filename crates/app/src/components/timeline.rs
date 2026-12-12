//! The status timeline: shown identically to the student and the committee.

use dioxus::prelude::*;
use domain::{DecisionOutcome, EventKind, Role};
use shared::TimelineEntry;
use time::OffsetDateTime;

use super::Tone;
use crate::i18n::{tr, use_lang};
use crate::icons::{Ico, Icon};

/// One event on the timeline.
#[derive(Debug, Clone, PartialEq)]
pub struct TimelineItem {
    pub kind: EventKind,
    pub at: OffsetDateTime,
    /// The actor's role, never a name (committee members stay anonymous to students).
    pub actor: Option<Role>,
}

impl From<&TimelineEntry> for TimelineItem {
    fn from(e: &TimelineEntry) -> Self {
        let actor = matches!(e.actor_role, Role::Reviewer | Role::Chair | Role::Officer)
            .then_some(e.actor_role);
        Self {
            kind: e.kind.clone(),
            at: e.at,
            actor,
        }
    }
}

const fn event_visual(kind: &EventKind) -> (Tone, Icon) {
    match kind {
        EventKind::Created => (Tone::Neutral, Icon::PencilLine),
        EventKind::ConsentGranted { .. } => (Tone::Ink, Icon::ShieldCheck),
        EventKind::ConsentRevoked | EventKind::Withdrawn => (Tone::Neutral, Icon::CircleSlash),
        EventKind::RecordResolved { .. } => (Tone::Neutral, Icon::Building),
        EventKind::Submitted | EventKind::InfoProvided { .. } => (Tone::Info, Icon::Send),
        EventKind::VerificationStarted => (Tone::Info, Icon::Hourglass),
        EventKind::VerificationRetryScheduled { .. } | EventKind::ReverifyRequested => {
            (Tone::Info, Icon::RefreshCw)
        }
        EventKind::VerificationCompleted => (Tone::Ink, Icon::Check),
        EventKind::InfoRequested { .. } => (Tone::Attention, Icon::CircleHelp),
        EventKind::Decided { outcome, .. } => match outcome {
            DecisionOutcome::Approve => (Tone::Success, Icon::CircleCheck),
            DecisionOutcome::Waitlist => (Tone::Neutral, Icon::Clock),
            DecisionOutcome::Reject => (Tone::Danger, Icon::CircleX),
        },
    }
}

fn note(kind: &EventKind) -> Option<&str> {
    match kind {
        EventKind::InfoRequested { reason } | EventKind::Decided { reason, .. } => Some(reason),
        EventKind::InfoProvided { note } => note.as_deref(),
        _ => None,
    }
}

/// Oldest first; the last item is the current state.
#[component]
pub fn Timeline(items: Vec<TimelineItem>) -> Element {
    let lang = use_lang()();
    let last = items.len().saturating_sub(1);
    rsx! {
        ol { class: "timeline",
            for (i, item) in items.iter().enumerate() {
                {
                    let (tone, icon) = event_visual(&item.kind);
                    let when = domain::format_date_time(lang, item.at);
                    let role = item.actor.map(|r| tr(lang, r.label()));
                    rsx! {
                        li {
                            key: "{i}",
                            class: "timeline-item",
                            "data-current": if i == last { "true" },
                            "aria-current": if i == last { "step" },
                            span { class: "timeline-dot {tone.class()}", Ico { icon } }
                            div { class: "timeline-body",
                                p { class: "timeline-title", {tr(lang, item.kind.label())} }
                                p { class: "timeline-meta",
                                    time { "{when}" }
                                    if let Some(role) = role {
                                        " · {role}"
                                    }
                                }
                                if let Some(text) = note(&item.kind) {
                                    p { class: "timeline-note", "{text}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
