pub use crate::i18n::keys::TrayKey as Key;

use crate::settings::Language;
pub fn label(lang: Language, key: Key) -> &'static str {
    match lang {
        Language::EnUS => crate::i18n::en_us::tray::label(key),
        Language::RuRU => crate::i18n::ru_ru::tray::label(key),
        Language::UkUA => crate::i18n::uk_ua::tray::label(key),
    }
}
