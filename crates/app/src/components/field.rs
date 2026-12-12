use dioxus::prelude::*;
use domain::MsgKey;

use crate::i18n::use_lang;
use crate::icons::{Ico, Icon};

fn described_by(id: &str, hint: bool, error: bool, extra: Option<&str>) -> Option<String> {
    let mut ids = Vec::new();
    if hint {
        ids.push(format!("{id}-hint"));
    }
    if error {
        ids.push(format!("{id}-error"));
    }
    if let Some(extra) = extra {
        ids.push(format!("{id}-{extra}"));
    }
    (!ids.is_empty()).then(|| ids.join(" "))
}

#[component]
fn FieldError(id: String, message: String) -> Element {
    rsx! {
        p { class: "field-error", id: "{id}-error",
            Ico { icon: Icon::CircleX }
            span { "{message}" }
        }
    }
}

/// A labelled text input with optional hint and error. The error names the
/// problem and the fix; it never blames the person.
#[component]
pub fn TextField(
    id: String,
    label: String,
    #[props(default)] value: String,
    hint: Option<String>,
    error: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] compact: bool,
    #[props(default = "text".to_owned())] input_type: String,
    #[props(default)] autocomplete: String,
    oninput: Option<EventHandler<FormEvent>>,
) -> Element {
    let described = described_by(&id, hint.is_some(), error.is_some(), None);
    rsx! {
        div { class: if compact { "field compact" } else { "field" },
            label { class: "field-label", r#for: "{id}", "{label}" }
            if let Some(hint) = &hint {
                p { class: "field-hint", id: "{id}-hint", "{hint}" }
            }
            input {
                class: "input",
                id: "{id}",
                r#type: "{input_type}",
                value: "{value}",
                disabled,
                autocomplete: (!autocomplete.is_empty()).then(|| autocomplete.clone()),
                "aria-invalid": if error.is_some() { "true" },
                "aria-describedby": described,
                oninput: move |evt| {
                    if let Some(handler) = oninput {
                        handler.call(evt);
                    }
                },
            }
            if let Some(error) = &error {
                FieldError { id: id.clone(), message: error.clone() }
            }
        }
    }
}

/// A multi-line field with an optional character counter.
#[component]
pub fn TextArea(
    id: String,
    label: String,
    #[props(default)] value: String,
    hint: Option<String>,
    error: Option<String>,
    max_chars: Option<usize>,
    #[props(default)] disabled: bool,
    #[props(default)] required: bool,
    oninput: Option<EventHandler<FormEvent>>,
) -> Element {
    let lang = use_lang()();
    let count = value.trim().chars().count();
    let over = max_chars.is_some_and(|max| count > max);
    let described = described_by(
        &id,
        hint.is_some(),
        error.is_some(),
        max_chars.map(|_| "count"),
    );
    rsx! {
        div { class: "field",
            label { class: "field-label", r#for: "{id}", "{label}" }
            if let Some(hint) = &hint {
                p { class: "field-hint", id: "{id}-hint", "{hint}" }
            }
            textarea {
                class: "textarea",
                id: "{id}",
                value: "{value}",
                disabled,
                required,
                "aria-invalid": if error.is_some() || over { "true" },
                "aria-describedby": described,
                oninput: move |evt| {
                    if let Some(handler) = oninput {
                        handler.call(evt);
                    }
                },
            }
            if let Some(max) = max_chars {
                p {
                    class: "field-counter tabular",
                    id: "{id}-count",
                    "data-over": if over { "true" },
                    {domain::tf(lang, MsgKey::UiCharCount, &[("count", &count.to_string()), ("max", &max.to_string())])}
                }
            }
            if let Some(error) = &error {
                FieldError { id: id.clone(), message: error.clone() }
            }
        }
    }
}

/// A native select (keeps the platform's own picker on Android).
#[component]
pub fn SelectField(
    id: String,
    label: String,
    /// `(value, label)` pairs.
    options: Vec<(String, String)>,
    #[props(default)] value: String,
    hint: Option<String>,
    #[props(default)] compact: bool,
    onchange: Option<EventHandler<FormEvent>>,
) -> Element {
    let described = described_by(&id, hint.is_some(), false, None);
    rsx! {
        div { class: if compact { "field compact" } else { "field" },
            label { class: "field-label", r#for: "{id}", "{label}" }
            if let Some(hint) = &hint {
                p { class: "field-hint", id: "{id}-hint", "{hint}" }
            }
            select {
                class: "select",
                id: "{id}",
                "aria-describedby": described,
                onchange: move |evt| {
                    if let Some(handler) = onchange {
                        handler.call(evt);
                    }
                },
                for (v, l) in options {
                    option { value: "{v}", selected: v == value, "{l}" }
                }
            }
        }
    }
}
