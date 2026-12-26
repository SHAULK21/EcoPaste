pub mod clipboard_menu;
pub mod commands;
mod en_us;
mod keys;
mod ru_ru;
pub mod tray;
mod uk_ua;

use tauri::{AppHandle, Manager};

use crate::settings::{Language, SettingsStore};
pub fn current_language(app: &AppHandle) -> Language {
    app.try_state::<SettingsStore>()
        .map(|s| s.snapshot().appearance.language)
        .unwrap_or_default()
}
