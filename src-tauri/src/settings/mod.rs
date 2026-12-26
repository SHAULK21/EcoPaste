mod model;
mod panel_shortcuts;
mod store;

pub use model::*;
pub use panel_shortcuts::*;
pub(crate) use store::validate_settings;
pub use store::SettingsStore;

use tauri::{AppHandle, Manager};

use crate::core::Result;

pub fn init(app: &AppHandle) -> Result<Settings> {
    let store = SettingsStore::new(app)?;
    let initial = store.snapshot();
    app.manage(store);
    Ok(initial)
}
