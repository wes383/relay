use std::collections::HashSet;

use crate::logic::overlay::OverlayLayer;

#[test]
fn overlay_stack_has_unique_layers_in_expected_order() {
    let stack = OverlayLayer::BOTTOM_TO_TOP;
    assert_eq!(stack.len(), 28);
    let unique: HashSet<_> = stack.iter().copied().collect();
    assert_eq!(unique.len(), stack.len());

    let visual_order: Vec<_> = stack
        .iter()
        .copied()
        .filter(|layer| {
            matches!(
                layer,
                OverlayLayer::Base
                    | OverlayLayer::ResizeHandles
                    | OverlayLayer::TaskSheet
                    | OverlayLayer::MobileNav
                    | OverlayLayer::ContextMenu
                    | OverlayLayer::ListFormDialog
                    | OverlayLayer::DeleteListDialog
                    | OverlayLayer::TaskFormDialog
                    | OverlayLayer::DeleteTaskDialog
                    | OverlayLayer::ImportDialog
                    | OverlayLayer::BatchDeleteDialog
                    | OverlayLayer::CommandPalette
                    | OverlayLayer::QuickAdd
                    | OverlayLayer::CloseFailedDialog
                    | OverlayLayer::BoardDragPreview
                    | OverlayLayer::CalendarDragPreview
                    | OverlayLayer::Toast
            )
        })
        .collect();
    assert_eq!(
        visual_order,
        vec![
            OverlayLayer::Base,
            OverlayLayer::ResizeHandles,
            OverlayLayer::TaskSheet,
            OverlayLayer::MobileNav,
            OverlayLayer::ContextMenu,
            OverlayLayer::ListFormDialog,
            OverlayLayer::DeleteListDialog,
            OverlayLayer::TaskFormDialog,
            OverlayLayer::DeleteTaskDialog,
            OverlayLayer::ImportDialog,
            OverlayLayer::BatchDeleteDialog,
            OverlayLayer::CommandPalette,
            OverlayLayer::QuickAdd,
            OverlayLayer::CloseFailedDialog,
            OverlayLayer::BoardDragPreview,
            OverlayLayer::CalendarDragPreview,
            OverlayLayer::Toast,
        ]
    );
}

#[test]
fn escape_order_is_top_down_reverse_of_dismissable_stack() {
    use OverlayLayer as L;
    let escape = OverlayLayer::escape_order();
    assert_eq!(escape.len(), 23);
    assert_eq!(
        escape,
        vec![
            L::CloseFailedDialog,
            L::ActiveDrag,
            L::QuickAdd,
            L::CommandPalette,
            L::BatchDeleteDialog,
            L::ImportDialog,
            L::DeleteTaskDialog,
            L::TaskFormDialog,
            L::DeleteListDialog,
            L::ListFormDialog,
            L::ContextMenu,
            L::MobileNav,
            L::InspectorMenu,
            L::InspectorPicker,
            L::InspectorPopover,
            L::InspectorDraft,
            L::SubtaskAdding,
            L::TaskSheet,
            L::CalendarDayPanel,
            L::CalendarUnscheduled,
            L::SettingsMenu,
            L::ToolbarMenu,
            L::ListMenu,
        ]
    );

    for layer in &escape {
        assert!(layer.dismiss_on_escape());
    }
    for non_esc in [
        L::Base,
        L::ResizeHandles,
        L::BoardDragPreview,
        L::CalendarDragPreview,
        L::Toast,
    ] {
        assert!(!non_esc.dismiss_on_escape());
        assert!(!escape.contains(&non_esc));
    }

    for window in escape.windows(2) {
        let higher_pos = L::BOTTOM_TO_TOP
            .iter()
            .position(|l| *l == window[0])
            .expect("layer in stack");
        let lower_pos = L::BOTTOM_TO_TOP
            .iter()
            .position(|l| *l == window[1])
            .expect("layer in stack");
        assert!(higher_pos > lower_pos);
    }
}
