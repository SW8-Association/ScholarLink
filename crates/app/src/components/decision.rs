//! The committee decision bar: choose an outcome, write the reason
//! (required, shown to the student), record it.

use dioxus::prelude::*;
use domain::MsgKey;
use domain::status::MAX_REASON_CHARS;
use shared::ReviewAction;

use super::{Button, TextArea};
use crate::i18n::{tr, use_lang};
use crate::icons::{Ico, Icon};

const fn action_icon(action: ReviewAction) -> Icon {
    match action {
        ReviewAction::Approve => Icon::CircleCheck,
        ReviewAction::Waitlist => Icon::Clock,
        ReviewAction::Reject => Icon::CircleX,
        ReviewAction::RequestInfo => Icon::CircleHelp,
    }
}

const fn action_value(action: ReviewAction) -> &'static str {
    match action {
        ReviewAction::Approve => "approve",
        ReviewAction::Waitlist => "waitlist",
        ReviewAction::Reject => "reject",
        ReviewAction::RequestInfo => "request_info",
    }
}

/// Errors show only after the first attempt to record, so the bar stays calm
/// while the reviewer is still reading.
#[component]
pub fn DecisionBar(
    on_submit: EventHandler<(ReviewAction, String)>,
    #[props(default)] busy: bool,
    /// A server error (e.g. someone else decided first).
    error: Option<String>,
    initial: Option<ReviewAction>,
    /// Start as if a submit was already attempted (shows validation; styleguide).
    #[props(default)]
    show_errors: bool,
) -> Element {
    let lang = use_lang()();
    let mut action = use_signal(|| initial);
    let mut reason = use_signal(String::new);
    let mut tried = use_signal(|| show_errors);

    let count = reason.read().trim().chars().count();
    let reason_error = if tried() && count == 0 {
        Some(tr(lang, MsgKey::ErrorReasonRequired).to_owned())
    } else if count > MAX_REASON_CHARS {
        Some(tr(lang, MsgKey::ErrorReasonTooLong).to_owned())
    } else {
        None
    };
    let action_missing = tried() && action().is_none();

    rsx! {
        form {
            class: "decision-bar",
            novalidate: true,
            onsubmit: move |evt: FormEvent| {
                evt.prevent_default();
                tried.set(true);
                let text = reason.read().trim().to_owned();
                let n = text.chars().count();
                if let Some(chosen) = action() && n > 0 && n <= MAX_REASON_CHARS {
                    on_submit.call((chosen, text));
                }
            },
            fieldset { class: "stack stack-sm", style: "border: 0; padding: 0; margin: 0",
                legend { class: "field-label", {tr(lang, MsgKey::DecisionChooseOutcome)} }
                div { class: "segmented",
                    for option in ReviewAction::ALL {
                        label { key: "{action_value(option)}",
                            input {
                                r#type: "radio",
                                name: "decision",
                                value: action_value(option),
                                checked: action() == Some(option),
                                "aria-invalid": if action_missing { "true" },
                                onchange: move |_| action.set(Some(option)),
                            }
                            Ico { icon: action_icon(option) }
                            span { {tr(lang, option.label())} }
                        }
                    }
                }
                if action_missing {
                    p { class: "field-error",
                        Ico { icon: Icon::CircleX }
                        span { {tr(lang, MsgKey::DecisionChooseOutcome)} }
                    }
                }
            }
            div { class: "decision-row",
                TextArea {
                    id: "decision-reason",
                    label: tr(lang, MsgKey::DecisionReasonLabel).to_owned(),
                    hint: tr(lang, MsgKey::DecisionReasonHint).to_owned(),
                    value: reason(),
                    error: reason_error,
                    max_chars: MAX_REASON_CHARS,
                    required: true,
                    oninput: move |evt: FormEvent| reason.set(evt.value()),
                }
                Button { submit: true, loading: busy, compact: false,
                    {tr(lang, MsgKey::DecisionSubmit)}
                }
            }
            if let Some(err) = error {
                div { class: "banner tone-danger", role: "alert",
                    Ico { icon: Icon::TriangleAlert }
                    p { class: "banner-title", "{err}" }
                }
            }
        }
    }
}
