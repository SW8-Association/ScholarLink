//! Toasts, empty, error and offline states, skeletons.

use dioxus::prelude::*;
use domain::MsgKey;

use super::Tone;
use crate::i18n::{tr, use_lang};
use crate::icons::{Ico, Icon};

const fn tone_icon(tone: Tone) -> Icon {
    match tone {
        Tone::Success => Icon::CircleCheck,
        Tone::Attention => Icon::Flag,
        Tone::Danger => Icon::TriangleAlert,
        Tone::Info | Tone::Neutral | Tone::Ink => Icon::Info,
    }
}

/// Fixed, polite live region for toasts (bottom centre, above the thumb zone).
#[component]
pub fn ToastRegion(children: Element) -> Element {
    rsx! {
        div { class: "toast-region", role: "status", "aria-live": "polite", {children} }
    }
}

/// A short confirmation or notice. `inline` renders it in the flow (styleguide).
#[component]
pub fn Toast(
    #[props(default)] tone: Tone,
    message: String,
    #[props(default)] inline: bool,
    on_dismiss: Option<EventHandler<()>>,
) -> Element {
    let lang = use_lang()();
    rsx! {
        div { class: if inline { "toast toast-inline" } else { "toast" }, "data-tone": tone.name(),
            Ico { icon: tone_icon(tone) }
            p { "{message}" }
            if let Some(dismiss) = on_dismiss {
                button {
                    class: "toast-dismiss",
                    r#type: "button",
                    "aria-label": tr(lang, MsgKey::UiDismiss),
                    onclick: move |_| dismiss.call(()),
                    Ico { icon: Icon::X }
                }
            }
        }
    }
}

/// An empty state that teaches what to do next. Pass the action as children.
#[component]
pub fn EmptyState(icon: Icon, title: String, body: String, children: Element) -> Element {
    rsx! {
        section { class: "state-panel",
            Ico { icon, class: "icon-xl" }
            h3 { "{title}" }
            p { "{body}" }
            {children}
        }
    }
}

/// Something failed on our side or a ministry's. Never blames the person.
#[component]
pub fn ErrorState(title: String, body: String, on_retry: Option<EventHandler<()>>) -> Element {
    let lang = use_lang()();
    rsx! {
        section { class: "state-panel", "data-tone": "danger", role: "alert",
            Ico { icon: Icon::TriangleAlert, class: "icon-xl" }
            h3 { "{title}" }
            p { "{body}" }
            if let Some(retry) = on_retry {
                button {
                    class: "btn btn-secondary",
                    r#type: "button",
                    onclick: move |_| retry.call(()),
                    Ico { icon: Icon::RefreshCw }
                    span { {tr(lang, MsgKey::UiTryAgain)} }
                }
            }
        }
    }
}

/// Shown at the top of the screen while the device is offline.
#[component]
pub fn OfflineBanner() -> Element {
    let lang = use_lang()();
    rsx! {
        div { class: "banner tone-info", role: "status",
            Ico { icon: Icon::WifiOff }
            div {
                p { class: "banner-title", {tr(lang, MsgKey::UiOfflineTitle)} }
                p { {tr(lang, MsgKey::UiOfflineBody)} }
            }
        }
    }
}

/// A placeholder block shaped like the content it stands in for.
#[component]
pub fn Skeleton(
    #[props(default = "100%".to_owned())] width: String,
    #[props(default = "1rem".to_owned())] height: String,
) -> Element {
    rsx! {
        span {
            class: "skeleton skeleton-pulse",
            "aria-hidden": "true",
            style: "--sk-w: {width}; --sk-h: {height}",
        }
    }
}

/// A queue row while the queue loads.
#[component]
pub fn QueueItemSkeleton() -> Element {
    rsx! {
        div { class: "queue-item", "aria-hidden": "true",
            Skeleton { width: "60%", height: "1.1rem" }
            Skeleton { width: "5rem", height: "1.1rem" }
            div { class: "queue-meta",
                Skeleton { width: "6rem", height: "1.25rem" }
                Skeleton { width: "9rem", height: "1.25rem" }
            }
        }
    }
}
