use crate::app::{Message, RelayApp};
use iced::Task;

pub(super) fn handles(message: &Message) -> bool {
    matches!(
        message,
        Message::SystemTheme(..)
            | Message::FrameTick
            | Message::WindowResized(..)
            | Message::SidebarHover(..)
            | Message::SidebarListHover(..)
            | Message::ToggleSidebar
            | Message::ListRowPressed(..)
            | Message::ListRowHover(..)
            | Message::ListRowHoverExit(..)
            | Message::PointerDragMoved(..)
            | Message::PointerDragEnded
            | Message::PointerDragCancelled
            | Message::ResizeStart(..)
            | Message::ToggleToolbarMenu(..)
            | Message::CloseToolbarMenu
            | Message::SelectGroupBy(..)
            | Message::SelectSort(..)
            | Message::ToggleGroup(..)
            | Message::ToggleInspectorMenu
            | Message::CloseInspectorMenu
            | Message::ToastUndo(..)
            | Message::ToastDismiss(..)
    )
}

impl RelayApp {
    pub(super) fn shell_chrome_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::SystemTheme(mode) => {
                self.system_mode = mode;
                Task::none()
            }
            Message::FrameTick => self.handle_frame_tick(),
            Message::WindowResized(size) => {
                self.window_width = size.width.max(0.0);
                self.window_height = size.height.max(0.0);
                self.enforce_resize_eligibility();
                if self.tier() != crate::logic::layout::LayoutTier::Narrow {
                    self.close_mobile_nav();
                }
                self.query_window_maximized()
            }
            Message::SidebarHover(hovered) => {
                self.sidebar_hovered = hovered;
                if !hovered {
                    self.sidebar_hovered_list = None;
                }
                Task::none()
            }
            Message::SidebarListHover(list_id, hovered) => {
                self.update_sidebar_list_hover(&list_id, hovered);
                Task::none()
            }
            Message::ToggleSidebar => {
                self.toggle_sidebar();
                Task::none()
            }
            Message::ListRowPressed(list_id, row_pitch, cursor) => {
                self.begin_list_drag(&list_id, row_pitch, cursor);
                Task::none()
            }
            Message::ListRowHover(list_id, before) => {
                self.list_row_hover(&list_id, before);
                Task::none()
            }
            Message::ListRowHoverExit(_) => Task::none(),
            Message::PointerDragMoved(point) => {
                self.pointer_drag_moved(point);
                Task::none()
            }
            Message::PointerDragEnded => {
                self.pointer_drag_ended();
                Task::none()
            }
            Message::PointerDragCancelled => {
                self.pointer_drag_cancelled();
                Task::none()
            }
            Message::ResizeStart(target, x) => {
                self.begin_resize(target, x);
                Task::none()
            }
            Message::ToggleToolbarMenu(menu) => {
                self.toggle_toolbar_menu(menu);
                Task::none()
            }
            Message::CloseToolbarMenu => {
                self.close_toolbar_menu();
                Task::none()
            }
            Message::SelectGroupBy(group_by) => {
                self.select_group_by(group_by);
                Task::none()
            }
            Message::SelectSort(sort) => {
                self.select_sort(sort);
                Task::none()
            }
            Message::ToggleGroup(group_id) => {
                self.toggle_group_collapsed(&group_id);
                Task::none()
            }
            Message::ToggleInspectorMenu => {
                self.toggle_inspector_menu();
                Task::none()
            }
            Message::CloseInspectorMenu => {
                self.close_inspector_menu();
                Task::none()
            }
            Message::ToastUndo(id) => {
                self.undo_toast(id);
                Task::none()
            }
            Message::ToastDismiss(id) => {
                self.dismiss_toast(id);
                Task::none()
            }
            _ => unreachable!("message routed to matching variant group"),
        }
    }
}
