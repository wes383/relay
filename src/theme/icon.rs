//! Runtime window icon matching `assets/icon.ico` (regenerate via `scripts/generate_icon.py`).

use iced::window::icon::{self, Icon};

const ICON_SIZE: u32 = 64;
const ICON_RGBA: &[u8] = include_bytes!("../../assets/icon_64.rgba");

/// Returns the 64×64 RGBA taskbar/titlebar icon, or `None` only if the embedded
/// asset length were ever corrupted at build time (covered by a unit test).
pub fn window_icon() -> Option<Icon> {
    icon::from_rgba(ICON_RGBA.to_vec(), ICON_SIZE, ICON_SIZE).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_icon_asset_decodes_to_valid_rgba_icon() {
        assert_eq!(ICON_RGBA.len(), (ICON_SIZE * ICON_SIZE * 4) as usize);
        assert!(window_icon().is_some());
    }
}
