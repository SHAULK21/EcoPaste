use crate::i18n::keys::TrayKey as Key;

pub fn label(key: Key) -> &'static str {
    match key {
        Key::Preference => "Налаштування",
        Key::StartListening => "Відновити запис",
        Key::StopListening => "Призупинити запис",
        Key::OpenSourceAddress => "Відкрити вихідний код",
        Key::CheckForUpdates => "Перевірити оновлення",
        Key::Version => "Версія",
        Key::Relaunch => "Перезапустити",
        Key::Exit => "Вихід",
    }
}
