pub use crate::i18n::keys::CommandKey as Key;

use crate::settings::Language;
pub fn label(lang: Language, key: Key) -> &'static str {
    match lang {
        Language::EnUS => crate::i18n::en_us::commands::label(key),
        Language::RuRU => crate::i18n::ru_ru::commands::label(key),
        Language::UkUA => crate::i18n::uk_ua::commands::label(key),
    }
}
