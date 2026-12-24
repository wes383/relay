//! Synchronous initial OS theme lookup so the first frame never flashes the wrong theme.

use iced::theme::Mode;

pub fn detect_initial_mode() -> Mode {
    #[cfg(windows)]
    {
        use winreg::RegKey;
        use winreg::enums::HKEY_CURRENT_USER;

        let key = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
        if let Ok(key) = key {
            let value: std::io::Result<u32> = key.get_value("AppsUseLightTheme");
            if let Ok(light) = value {
                return if light == 0 { Mode::Dark } else { Mode::Light };
            }
        }
    }
    Mode::Light
}
