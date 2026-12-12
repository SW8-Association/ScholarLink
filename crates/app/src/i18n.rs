//! The UI language, held in a context signal so every component re-renders
//! when the student switches between Khmer and English.

use dioxus::prelude::*;
use domain::{Lang, MsgKey};

pub const fn preview_label(lang: Lang, khmer: &'static str, english: &'static str) -> &'static str {
    match lang {
        Lang::Km => khmer,
        Lang::En => english,
    }
}

/// The current language signal (provided by the app root).
pub fn use_lang() -> Signal<Lang> {
    use_context::<Signal<Lang>>()
}

/// The message for `key` in `lang`.
pub const fn tr(lang: Lang, key: MsgKey) -> &'static str {
    domain::t(lang, key)
}

/// Demo-only text that has no `MsgKey` yet (styleguide labels and sample
/// data). Product copy always goes through `MsgKey`.
pub const fn bi(lang: Lang, km: &'static str, en: &'static str) -> &'static str {
    match lang {
        Lang::Km => km,
        Lang::En => en,
    }
}
