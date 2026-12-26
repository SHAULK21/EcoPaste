use crate::i18n::keys::CommandKey as Key;

pub fn label(key: Key) -> &'static str {
    match key {
        Key::DragSourceFilesMissing => "Файли для перетягування більше недоступні",
        Key::DragImageMissing => "Файл зображення більше недоступний",
        Key::DragTextEmpty => "Немає тексту для перетягування",
        Key::ExternalUrlUnsupported => "Можна відкривати лише посилання HTTP і HTTPS",
    }
}
