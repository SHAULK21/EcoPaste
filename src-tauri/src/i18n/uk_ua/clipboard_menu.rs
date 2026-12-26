use crate::i18n::keys::ClipboardMenuKey as Key;

pub fn label(key: Key) -> &'static str {
    match key {
        Key::Paste => "Вставити",
        Key::PasteAsPlainText => "Вставити без форматування",
        Key::PasteAsPath => "Вставити шлях",
        Key::Copy => "Копіювати",
        Key::SaveImage => "Зберегти зображення",
        Key::OpenLink => "Відкрити посилання",
        Key::SendEmail => "Написати листа",
        Key::RevealInFinder => "Показати у Finder",
        Key::RevealInExplorer => "Показати у Провіднику",
        Key::Favorite => "Додати до обраного",
        Key::Unfavorite => "Вилучити з обраного",
        Key::PinItem => "Закріпити вгорі",
        Key::UnpinItem => "Відкріпити",
        Key::MoveToGroup => "Перемістити до групи",
        Key::AddNote => "Додати нотатку",
        Key::EditNote => "Змінити нотатку",
        Key::Delete => "Видалити",
    }
}
