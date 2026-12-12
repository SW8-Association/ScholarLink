use dioxus::prelude::*;
use domain::{ApplicationStatus, Flag, FlagSeverity, PriorityBand};

use super::Tone;
use crate::i18n::{tr, use_lang};
use crate::icons::{Ico, Icon};

/// A small pill: tone, optional icon, text.
#[component]
pub fn Badge(#[props(default)] tone: Tone, icon: Option<Icon>, children: Element) -> Element {
    rsx! {
        span { class: "badge {tone.class()}",
            if let Some(icon) = icon {
                Ico { icon }
            }
            span { {children} }
        }
    }
}

const fn status_visual(status: ApplicationStatus) -> (Tone, Icon) {
    match status {
        ApplicationStatus::Draft => (Tone::Neutral, Icon::PencilLine),
        ApplicationStatus::Submitted => (Tone::Info, Icon::Send),
        ApplicationStatus::Verifying => (Tone::Info, Icon::Hourglass),
        ApplicationStatus::UnderReview => (Tone::Ink, Icon::Eye),
        ApplicationStatus::NeedsInfo => (Tone::Attention, Icon::CircleHelp),
        ApplicationStatus::Approved => (Tone::Success, Icon::CircleCheck),
        ApplicationStatus::Waitlisted => (Tone::Neutral, Icon::Clock),
        ApplicationStatus::Rejected => (Tone::Danger, Icon::CircleX),
        ApplicationStatus::Withdrawn => (Tone::Neutral, Icon::CircleSlash),
    }
}

/// An application status: icon, text and colour together.
#[component]
pub fn StatusBadge(status: ApplicationStatus) -> Element {
    let lang = use_lang()();
    let (tone, icon) = status_visual(status);
    rsx! {
        Badge { tone, icon, {tr(lang, status.label())} }
    }
}

/// A priority band: a three-bar meter (unfilled bars stay visible) plus
/// text, never colour alone.
#[component]
pub fn PriorityBadge(band: PriorityBand) -> Element {
    let lang = use_lang()();
    let (filled, name) = match band {
        PriorityBand::High => (3, "high"),
        PriorityBand::Medium => (2, "medium"),
        PriorityBand::Standard => (1, "standard"),
        PriorityBand::Undetermined => (0, "undetermined"),
    };
    rsx! {
        span { class: "priority", "data-band": name,
            svg { class: "meter", view_box: "0 0 16 16", "aria-hidden": "true",
                for (i, (x, h)) in [(1, 6), (6, 10), (11, 14)].into_iter().enumerate() {
                    rect {
                        key: "{i}",
                        x: "{x}",
                        y: "{15 - h}",
                        width: "4",
                        height: "{h}",
                        rx: "1",
                        "data-on": if i < filled { "true" },
                    }
                }
            }
            span { {tr(lang, band.label())} }
        }
    }
}

/// A flag for the reviewer: a fact to look at, never a verdict. `compact`
/// is the one-line chip used in the queue.
#[component]
pub fn FlagNotice(flag: Flag, #[props(default)] compact: bool) -> Element {
    let lang = use_lang()();
    let (icon, severity) = match flag.severity() {
        FlagSeverity::Attention => (Icon::Flag, "attention"),
        FlagSeverity::Info => (Icon::RefreshCw, "info"),
    };
    let label = tr(lang, flag.label());
    if compact {
        return rsx! {
            span { class: "flag flag-compact", "data-severity": severity,
                Ico { icon }
                span { "{label}" }
            }
        };
    }
    rsx! {
        div { class: "flag", "data-severity": severity,
            Ico { icon }
            div {
                p { class: "flag-title", "{label}" }
                if let Some(help) = flag.help() {
                    p { class: "flag-help", {tr(lang, help)} }
                }
            }
        }
    }
}

/// A toggle chip for queue filters.
#[component]
pub fn FilterChip(
    label: String,
    pressed: bool,
    count: Option<u32>,
    icon: Option<Icon>,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    rsx! {
        button {
            class: "chip",
            r#type: "button",
            "aria-pressed": if pressed { "true" } else { "false" },
            onclick: move |evt| onclick.call(evt),
            if let Some(icon) = icon {
                Ico { icon }
            }
            span { "{label}" }
            if let Some(count) = count {
                span { class: "count", "{count}" }
            }
        }
    }
}
