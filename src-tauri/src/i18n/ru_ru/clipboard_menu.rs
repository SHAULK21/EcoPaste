use crate::i18n::keys::ClipboardMenuKey as Key;

pub fn label(key: Key) -> &'static str {
    match key {
        Key::Paste => "Вставить",
        Key::PasteAsPlainText => "Вставить без форматирования",
        Key::PasteAsPath => "Вставить путь",
        Key::Copy => "Копировать",
        Key::SaveImage => "Сохранить изображение",
        Key::OpenLink => "Открыть ссылку",
        Key::SendEmail => "Написать письмо",
        Key::RevealInFinder => "Показать в Finder",
        Key::RevealInExplorer => "Показать в Проводнике",
        Key::Favorite => "Добавить в избранное",
        Key::Unfavorite => "Убрать из избранного",
        Key::PinItem => "Закрепить вверху",
        Key::UnpinItem => "Открепить",
        Key::MoveToGroup => "Переместить в группу",
        Key::AddNote => "Добавить заметку",
        Key::EditNote => "Изменить заметку",
        Key::Delete => "Удалить",
    }
}
