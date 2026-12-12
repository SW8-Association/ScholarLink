//! Text that exists in both Khmer and English, such as institution and
//! programme names and people's names.

use serde::{Deserialize, Serialize};

use crate::i18n::Lang;

/// A value given in Khmer and English (data, not UI copy: UI copy uses `MsgKey`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct LocalizedText {
    pub km: String,
    pub en: String,
}

impl LocalizedText {
    pub fn new(km: impl Into<String>, en: impl Into<String>) -> Self {
        Self {
            km: km.into(),
            en: en.into(),
        }
    }

    /// The text in `lang`, falling back to the other language if it is empty.
    pub fn get(&self, lang: Lang) -> &str {
        let (first, second) = match lang {
            Lang::Km => (&self.km, &self.en),
            Lang::En => (&self.en, &self.km),
        };
        if first.trim().is_empty() {
            second
        } else {
            first
        }
    }
}

/// A person's name in Khmer script and in Latin script.
pub type PersonName = LocalizedText;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn falls_back_when_a_language_is_missing() {
        let t = LocalizedText::new("", "Royal University of Phnom Penh");
        assert_eq!(t.get(Lang::Km), "Royal University of Phnom Penh");
        let t = LocalizedText::new("សុភា", "Sophea");
        assert_eq!(t.get(Lang::Km), "សុភា");
        assert_eq!(t.get(Lang::En), "Sophea");
    }
}
