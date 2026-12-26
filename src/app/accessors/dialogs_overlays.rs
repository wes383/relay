use crate::app::animation::{OverlayKind, OverlayMotion};
use crate::app::{Message, RelayApp};
use crate::logic::layout::ResizeTarget;
use crate::logic::workspace_data::Task;
use crate::ui::overlay::ToastEntry;

impl RelayApp {
    pub fn sidebar_hovered(&self) -> bool {
        self.sidebar_hovered
    }

    pub fn sidebar_list_hovered(&self, list_id: &str) -> bool {
        self.sidebar_hovered_list.as_deref() == Some(list_id)
    }

    pub fn settings_open(&self) -> bool {
        self.settings_open
    }

    pub fn settings_menu(&self) -> Option<crate::app::SettingsMenu> {
        self.settings_menu
    }

    pub fn list_dialog(&self) -> Option<&crate::app::ListDialogState> {
        self.list_dialog.as_ref()
    }

    pub fn list_dialog_motion(&self) -> OverlayMotion {
        self.animations.overlay_motion(OverlayKind::ListDialog)
    }

    pub fn delete_list_dialog_motion(&self) -> OverlayMotion {
        self.animations
            .overlay_motion(OverlayKind::DeleteListDialog)
    }

    pub fn task_dialog_motion(&self) -> OverlayMotion {
        self.animations.overlay_motion(OverlayKind::TaskDialog)
    }

    pub fn delete_task_dialog_motion(&self) -> OverlayMotion {
        self.animations
            .overlay_motion(OverlayKind::DeleteTaskDialog)
    }

    pub fn command_palette_motion(&self) -> OverlayMotion {
        self.animations.overlay_motion(OverlayKind::CommandPalette)
    }

    pub fn quick_add_motion(&self) -> OverlayMotion {
        self.animations.overlay_motion(OverlayKind::QuickAdd)
    }

    pub fn context_menu_motion(&self) -> OverlayMotion {
        self.animations.overlay_motion(OverlayKind::ContextMenu)
    }

    /// Group-fade progress (0..1) for anchored menus, selects, popovers, and
    /// date pickers while they open or close.
    pub fn anchored_menu_fade(&self) -> f32 {
        self.animations
            .overlay_motion(OverlayKind::AnchoredMenu)
            .progress
    }

    pub fn list_menu_open(&self) -> Option<&str> {
        self.list_menu_open.as_deref()
    }

    pub fn pending_delete_list(&self) -> Option<&str> {
        self.pending_delete_list.as_deref()
    }

    pub fn command_palette(&self) -> Option<&crate::app::CommandPaletteState> {
        self.command_palette.as_ref()
    }

    pub fn quick_add(&self) -> Option<&crate::app::QuickAddState> {
        self.quick_add.as_ref()
    }

    pub fn context_menu(&self) -> Option<&crate::app::ContextMenuState> {
        self.context_menu.as_ref()
    }

    pub fn selected_task(&self) -> Option<&Task> {
        let id = self.selected_task_id.as_deref()?;
        let index = self.selected_task_index(id)?;
        self.data.tasks.get(index)
    }

    pub fn inspector(&self) -> &crate::app::InspectorUiState {
        &self.inspector
    }

    pub fn toasts(&self) -> &[ToastEntry<Message>] {
        self.toasts.entries()
    }

    pub fn is_resizing(&self, target: ResizeTarget) -> bool {
        self.resize_drag.is_some_and(|drag| drag.target == target)
    }

    pub fn board_dragging_task_id(&self) -> Option<&str> {
        self.board_drag
            .as_ref()
            .filter(|drag| drag.dragging)
            .map(|drag| drag.task_id.as_str())
    }

    pub fn board_drag_preview(&self) -> Option<(&str, iced::Point, iced::Point)> {
        let drag = self.board_drag.as_ref().filter(|drag| drag.dragging)?;
        Some((drag.task_id.as_str(), drag.cursor, drag.offset))
    }

    pub fn board_hover_group_id(&self) -> Option<&str> {
        let drag = self.board_drag.as_ref().filter(|drag| drag.dragging)?;
        drag.hover_group_id.as_deref()
    }

    pub fn description_editor_id() -> iced::widget::Id {
        iced::widget::Id::new(crate::app::INSPECTOR_DESCRIPTION_ID)
    }
}
