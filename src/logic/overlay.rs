//! Single source of truth for workspace overlay z-order and Escape dismissal.

/// Every visual or interactive overlay in the workspace shell, ordered from
/// bottom to top. `shell::view` renders `BOTTOM_TO_TOP` in array order; Escape
/// dismissal walks the dismissable subset in exact reverse order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OverlayLayer {
    Base,
    ResizeHandles,
    ListMenu,
    ToolbarMenu,
    SettingsMenu,
    CalendarUnscheduled,
    CalendarDayPanel,
    TaskSheet,
    SubtaskAdding,
    InspectorDraft,
    InspectorPopover,
    InspectorPicker,
    InspectorMenu,
    MobileNav,
    ContextMenu,
    ListFormDialog,
    DeleteListDialog,
    TaskFormDialog,
    DeleteTaskDialog,
    ImportDialog,
    BatchDeleteDialog,
    CommandPalette,
    QuickAdd,
    ActiveDrag,
    CloseFailedDialog,
    BoardDragPreview,
    CalendarDragPreview,
    Toast,
}

impl OverlayLayer {
    pub const BOTTOM_TO_TOP: [Self; 28] = [
        Self::Base,
        Self::ResizeHandles,
        Self::ListMenu,
        Self::ToolbarMenu,
        Self::SettingsMenu,
        Self::CalendarUnscheduled,
        Self::CalendarDayPanel,
        Self::TaskSheet,
        Self::SubtaskAdding,
        Self::InspectorDraft,
        Self::InspectorPopover,
        Self::InspectorPicker,
        Self::InspectorMenu,
        Self::MobileNav,
        Self::ContextMenu,
        Self::ListFormDialog,
        Self::DeleteListDialog,
        Self::TaskFormDialog,
        Self::DeleteTaskDialog,
        Self::ImportDialog,
        Self::BatchDeleteDialog,
        Self::CommandPalette,
        Self::QuickAdd,
        Self::ActiveDrag,
        Self::CloseFailedDialog,
        Self::BoardDragPreview,
        Self::CalendarDragPreview,
        Self::Toast,
    ];

    /// Whether Escape should act on this entry when it is present.
    /// Backdrops, resize handles, drag previews, and toasts are never Esc targets.
    pub const fn dismiss_on_escape(self) -> bool {
        !matches!(
            self,
            Self::Base
                | Self::ResizeHandles
                | Self::BoardDragPreview
                | Self::CalendarDragPreview
                | Self::Toast
        )
    }

    /// Top-down dismissal order derived directly from [`Self::BOTTOM_TO_TOP`].
    pub fn escape_order() -> Vec<Self> {
        Self::BOTTOM_TO_TOP
            .iter()
            .rev()
            .copied()
            .filter(|layer| layer.dismiss_on_escape())
            .collect()
    }
}
