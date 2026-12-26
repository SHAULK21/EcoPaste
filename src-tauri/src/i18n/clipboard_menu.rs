pub use crate::i18n::keys::ClipboardMenuKey as Key;

use crate::settings::Language;
pub fn label(lang: Language, key: Key) -> &'static str {
    match lang {
        Language::EnUS => crate::i18n::en_us::clipboard_menu::label(key),
        Language::RuRU => crate::i18n::ru_ru::clipboard_menu::label(key),
        Language::UkUA => crate::i18n::uk_ua::clipboard_menu::label(key),
    }
}
