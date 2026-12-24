//! Sidebar navigation state, list dialogs, and list deletion handlers.

use iced::Task;

use iced::widget::{Id, operation};

use super::Message;

use crate::logic::workspace_data::{ListIconKey, ListMeta};

mod navigation;

mod list_dialog;

pub const LIST_NAME_INPUT_ID: &str = "list-dialog-name";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListDialogMode {
    Create,
    Edit,
}

#[derive(Debug, Clone)]
pub struct ListDialogState {
    pub mode: ListDialogMode,
    list_id: Option<String>,
    name: String,
    icon: ListIconKey,
    error: Option<&'static str>,
}

impl ListDialogState {
    fn create() -> Self {
        Self {
            mode: ListDialogMode::Create,
            list_id: None,
            name: String::new(),
            icon: ListIconKey::Folder,
            error: None,
        }
    }

    fn edit(list: &ListMeta) -> Self {
        Self {
            mode: ListDialogMode::Edit,
            list_id: Some(list.id.clone()),
            name: list.name.clone(),
            icon: list.icon,
            error: None,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn icon(&self) -> ListIconKey {
        self.icon
    }

    pub fn error(&self) -> Option<&'static str> {
        self.error
    }
}

pub fn list_name_input_id() -> Id {
    Id::new(LIST_NAME_INPUT_ID)
}

fn focus_list_name() -> Task<Message> {
    operation::focus(list_name_input_id())
}
