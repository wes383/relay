//! Windows desktop integration: tray icon, global quick-capture hotkey, and launch at login.
//!
//! Services are created only when `BootConfig::system_integration` is set
//! (production boot), so tests and the screenshot harness never touch the
//! system tray, global hotkeys, or the registry.

pub mod autostart;
pub mod hotkey;
pub mod tray;
