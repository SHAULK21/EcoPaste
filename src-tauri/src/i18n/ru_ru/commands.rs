use crate::i18n::keys::CommandKey as Key;

pub fn label(key: Key) -> &'static str {
    match key {
        Key::DragSourceFilesMissing => "Перетаскиваемые файлы больше недоступны",
        Key::DragImageMissing => "Файл изображения больше недоступен",
        Key::DragTextEmpty => "Нет текста для перетаскивания",
        Key::ExternalUrlUnsupported => "Можно открывать только ссылки HTTP и HTTPS",
    }
}
