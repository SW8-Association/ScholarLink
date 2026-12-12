use dioxus::prelude::*;
use domain::MsgKey;

use crate::i18n::use_lang;

/// "Step 2 of 4" with a segmented track. The text is the accessible label;
/// the track is decoration.
#[component]
pub fn Stepper(step: u8, total: u8) -> Element {
    let lang = use_lang()();
    let label = domain::tf(
        lang,
        MsgKey::StepOfTotal,
        &[("step", &step.to_string()), ("total", &total.to_string())],
    );
    rsx! {
        div { class: "stepper",
            p { class: "stepper-label tabular", "{label}" }
            ol { class: "stepper-track", "aria-hidden": "true",
                for i in 1..=total {
                    li {
                        key: "{i}",
                        class: "stepper-seg",
                        "data-done": if i < step { "true" },
                        "data-current": if i == step { "true" },
                    }
                }
            }
        }
    }
}
