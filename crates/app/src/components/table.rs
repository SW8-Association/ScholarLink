//! Dense table pieces for the committee queue.

use dioxus::prelude::*;
use domain::{ApplicationStatus, Flag, PriorityBand};

use super::{FlagNotice, PriorityBadge, StatusBadge};
use crate::icons::{Ico, Icon};

/// A sortable column header. `sorted`: `None` unsorted, `Some(true)` ascending.
#[component]
pub fn SortHeader(
    label: String,
    sorted: Option<bool>,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    let (aria, icon) = match sorted {
        None => ("none", Icon::ArrowUpDown),
        Some(true) => ("ascending", Icon::ArrowUp),
        Some(false) => ("descending", Icon::ArrowDown),
    };
    rsx! {
        th { scope: "col", "aria-sort": aria,
            button { class: "sort", r#type: "button", onclick: move |evt| onclick.call(evt),
                span { "{label}" }
                Ico { icon }
            }
        }
    }
}

/// One application in the split-view queue: name, priority, status, flags.
#[component]
pub fn QueueRow(
    name: String,
    sub: String,
    status: ApplicationStatus,
    priority: PriorityBand,
    flags: Vec<Flag>,
    #[props(default)] current: bool,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    rsx! {
        li {
            button {
                class: "queue-item",
                r#type: "button",
                "aria-current": if current { "true" },
                onclick: move |evt| onclick.call(evt),
                span { class: "stack", style: "--stack-gap: 0",
                    span { class: "queue-name", "{name}" }
                    span { class: "caption", "{sub}" }
                }
                PriorityBadge { band: priority }
                span { class: "queue-meta",
                    StatusBadge { status }
                    for (i, flag) in flags.into_iter().enumerate() {
                        FlagNotice { key: "{i}", flag, compact: true }
                    }
                }
            }
        }
    }
}
