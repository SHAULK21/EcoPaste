#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "windows")]
pub use windows::{disable_outside_click_hide, enable_outside_click_hide};
