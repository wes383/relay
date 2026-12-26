use crate::app::{Message, RelayApp};
use iced::Task;

pub(super) fn handles(message: &Message) -> bool {
    matches!(
        message,
        Message::SelectNav(..)
            | Message::SelectList(..)
            | Message::NavigateBack
            | Message::NavigateForward
            | Message::ToggleListsCollapsed
            | Message::NewList
            | Message::EditList(..)
            | Message::ListNameChanged(..)
            | Message::ListIconPicked(..)
            | Message::SubmitListDialog
            | Message::CloseListDialog
            | Message::ToggleListMenu(..)
            | Message::CloseListMenu
            | Message::RequestDeleteList(..)
            | Message::ConfirmDeleteList
            | Message::CancelDeleteList
            | Message::SelectTab(..)
            | Message::SelectViewMode(..)
    )
}

impl RelayApp {
    pub(super) fn navigation_lists_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::SelectNav(nav) => {
                self.select_nav(nav);
                self.scroll_timeline_to_focus()
            }
            Message::SelectList(list_id) => {
                self.select_list(&list_id);
                self.scroll_timeline_to_focus()
            }
            Message::NavigateBack => {
                if self.navigate_back() {
                    self.scroll_timeline_to_focus()
                } else {
                    Task::none()
                }
            }
            Message::NavigateForward => {
                if self.navigate_forward() {
                    self.scroll_timeline_to_focus()
                } else {
                    Task::none()
                }
            }
            Message::ToggleListsCollapsed => {
                self.toggle_lists_collapsed();
                Task::none()
            }
            Message::NewList => self.start_create_list(),
            Message::EditList(list_id) => self.start_edit_list(&list_id),
            Message::ListNameChanged(name) => {
                self.on_list_name_changed(name);
                Task::none()
            }
            Message::ListIconPicked(icon) => {
                self.on_list_icon_picked(icon);
                Task::none()
            }
            Message::SubmitListDialog => {
                self.submit_list_dialog();
                Task::none()
            }
            Message::CloseListDialog => {
                self.close_list_dialog();
                Task::none()
            }
            Message::ToggleListMenu(list_id) => {
                self.toggle_list_menu(&list_id);
                Task::none()
            }
            Message::CloseListMenu => {
                self.close_list_menu();
                Task::none()
            }
            Message::RequestDeleteList(list_id) => {
                self.request_delete_list(&list_id);
                Task::none()
            }
            Message::ConfirmDeleteList => {
                self.confirm_delete_list();
                Task::none()
            }
            Message::CancelDeleteList => {
                self.cancel_delete_list();
                Task::none()
            }
            Message::SelectTab(tab) => {
                self.select_tab(tab);
                self.scroll_timeline_to_focus()
            }
            Message::SelectViewMode(mode) => {
                self.select_view_mode(mode);
                self.scroll_timeline_to_focus()
            }
            _ => unreachable!("message routed to matching variant group"),
        }
    }
}
