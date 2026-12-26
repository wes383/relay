//! Menu scope identifiers and flat keyboard-roving row model.

use super::settings::SettingsMenu;
use crate::app::Message;
use crate::ui::overlay::MenuEntry;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuScope {
    ContextMain,
    ContextSubmenu,
    ListMenu,
    ToolbarGroup,
    ToolbarSort,
    InspectorMenu,
    SettingsSelect(SettingsMenu),
    TaskDialogList,
    TaskDialogRepeat,
    TaskDialogReminder,
}

/// Flat row model aligned with canonical menu indices (selectable or not).
pub(crate) struct MenuRows {
    pub enabled: Vec<bool>,
    pub labels: Vec<String>,
    pub messages: Vec<Option<Message>>,
    pub selected: Option<usize>,
}

impl MenuRows {
    pub fn empty() -> Self {
        Self {
            enabled: Vec::new(),
            labels: Vec::new(),
            messages: Vec::new(),
            selected: None,
        }
    }

    pub fn from_entries(entries: &[MenuEntry<'_, Message>]) -> Self {
        let mut rows = Self::empty();
        for entry in entries {
            match entry {
                MenuEntry::Item(item) => {
                    let enabled = !item.disabled;
                    rows.enabled.push(enabled);
                    rows.labels.push(item.label.to_owned());
                    rows.messages.push(enabled.then(|| item.on_press.clone()));
                }
                MenuEntry::Separator => {
                    rows.enabled.push(false);
                    rows.labels.push(String::new());
                    rows.messages.push(None);
                }
                MenuEntry::Label(label) => {
                    rows.enabled.push(false);
                    rows.labels.push((*label).to_owned());
                    rows.messages.push(None);
                }
            }
        }
        rows
    }

    pub fn from_select_options(options: Vec<(String, Message, bool)>) -> Self {
        let selected = options.iter().position(|(_, _, is_sel)| *is_sel);
        Self {
            enabled: vec![true; options.len()],
            labels: options.iter().map(|(label, _, _)| label.clone()).collect(),
            messages: options.into_iter().map(|(_, msg, _)| Some(msg)).collect(),
            selected,
        }
    }
}
