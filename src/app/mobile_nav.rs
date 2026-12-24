//! Mobile navigation sheet state.

use super::RelayApp;
use crate::logic::layout::LayoutTier;

impl RelayApp {
    pub(super) fn open_mobile_nav(&mut self) {
        if self.tier() != LayoutTier::Narrow {
            return;
        }
        self.close_context_menu();
        self.toolbar_menu = None;
        self.list_menu_open = None;
        self.settings_menu = None;
        self.sidebar_hovered = false;
        self.mobile_nav_open = true;
    }

    pub(super) fn close_mobile_nav(&mut self) {
        self.mobile_nav_open = false;
        self.sidebar_hovered = false;
    }
}
