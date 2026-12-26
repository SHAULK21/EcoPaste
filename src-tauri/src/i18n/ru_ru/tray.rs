use crate::i18n::keys::TrayKey as Key;

pub fn label(key: Key) -> &'static str {
    match key {
        Key::Preference => "Настройки",
        Key::StartListening => "Возобновить запись",
        Key::StopListening => "Приостановить запись",
        Key::OpenSourceAddress => "Открыть исходный код",
        Key::CheckForUpdates => "Проверить обновления",
        Key::Version => "Версия",
        Key::Relaunch => "Перезапустить",
        Key::Exit => "Выход",
    }
}
