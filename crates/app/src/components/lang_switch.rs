use dioxus::prelude::*;
use domain::{Lang, MsgKey};

use crate::i18n::{tr, use_lang};

/// Khmer | English. Each option is labelled in its own language.
#[component]
pub fn LanguageSwitch() -> Element {
    let mut lang = use_lang();
    let current = lang();
    rsx! {
        div { class: "lang-switch", role: "group", "aria-label": tr(current, MsgKey::UiLanguage),
            for option in Lang::ALL {
                button {
                    key: "{option.tag()}",
                    r#type: "button",
                    lang: option.tag(),
                    "aria-pressed": if option == current { "true" } else { "false" },
                    onclick: move |_| lang.set(option),
                    {tr(option, match option { Lang::Km => MsgKey::LanguageKm, Lang::En => MsgKey::LanguageEn })}
                }
            }
        }
    }
}
