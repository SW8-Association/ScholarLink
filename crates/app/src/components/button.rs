use dioxus::prelude::*;

use crate::icons::{Ico, Icon};

/// Primary is the one orange action on a screen; secondary and quiet are
/// everything else.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    #[default]
    Primary,
    Secondary,
    Quiet,
}

impl ButtonVariant {
    const fn class(self) -> &'static str {
        match self {
            ButtonVariant::Primary => "btn-primary",
            ButtonVariant::Secondary => "btn-secondary",
            ButtonVariant::Quiet => "btn-quiet",
        }
    }
}

/// A button. 48 px tall by default (student touch target); `compact` is
/// 36 px for the committee's pointer-driven desktop.
#[component]
pub fn Button(
    #[props(default)] variant: ButtonVariant,
    #[props(default)] compact: bool,
    #[props(default)] block: bool,
    #[props(default)] disabled: bool,
    #[props(default)] loading: bool,
    #[props(default)] submit: bool,
    icon: Option<Icon>,
    icon_end: Option<Icon>,
    onclick: Option<EventHandler<MouseEvent>>,
    children: Element,
) -> Element {
    let mut class = format!("btn {}", variant.class());
    if compact {
        class.push_str(" btn-compact");
    }
    if block {
        class.push_str(" btn-block");
    }
    rsx! {
        button {
            class: "{class}",
            r#type: if submit { "submit" } else { "button" },
            disabled: disabled || loading,
            "aria-busy": if loading { "true" },
            onclick: move |evt| {
                if let Some(handler) = onclick {
                    handler.call(evt);
                }
            },
            if loading {
                Ico { icon: Icon::Loader, class: "spin" }
            } else if let Some(icon) = icon {
                Ico { icon }
            }
            span { {children} }
            if let Some(icon) = icon_end {
                Ico { icon }
            }
        }
    }
}
