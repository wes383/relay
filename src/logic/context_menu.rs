//! Context menu geometry constants, preset reminder rows, and widget-free helpers.

use super::i18n::Locale;
use super::reminder::{ReminderChoice, reminder_select_choices};

pub const CONTEXT_MENU_MARGIN: f32 = 8.0;
pub const CONTEXT_MENU_PADDING: f32 = 4.0;
pub const CONTEXT_MENU_ITEM_HEIGHT: f32 = 30.0;
pub const CONTEXT_MENU_SEPARATOR_HEIGHT: f32 = 9.0;
pub const TASK_MENU_WIDTH: f32 = 196.0;
pub const LIST_MENU_WIDTH: f32 = 156.0;
pub const PRIORITY_SUBMENU_WIDTH: f32 = 142.0;
pub const REMINDER_SUBMENU_WIDTH: f32 = 184.0;
pub const LIST_SUBMENU_WIDTH: f32 = 176.0;
/// Radix anchors submenus to the trigger item rather than the main panel edge;
/// the item sits 1 px border + 4 px panel padding inside the panel, so the
/// submenu overlaps the main menu by that same amount.
pub const SUBMENU_GAP: f32 = -5.0;
pub const LIST_SUBMENU_MAX_HEIGHT: f32 = 260.0;
pub const PRIORITY_SUBMENU_OFFSET: f32 =
    CONTEXT_MENU_PADDING + CONTEXT_MENU_ITEM_HEIGHT * 2.0 + CONTEXT_MENU_SEPARATOR_HEIGHT;
pub const REMINDER_SUBMENU_OFFSET: f32 = PRIORITY_SUBMENU_OFFSET + CONTEXT_MENU_ITEM_HEIGHT;
pub const MOVE_SUBMENU_OFFSET: f32 = REMINDER_SUBMENU_OFFSET + CONTEXT_MENU_ITEM_HEIGHT;
/// Stable keys identifying which context submenu panel is mounted.
pub const PRIORITY_SUBMENU_KEY: u8 = 1;
pub const LIST_SUBMENU_KEY: u8 = 2;
pub const REMINDER_SUBMENU_KEY: u8 = 3;
/// Batch "more" main menu rows: Priority, Reminder, Move to list.
pub const BATCH_MENU_PRIORITY_OFFSET: f32 = CONTEXT_MENU_PADDING;
pub const BATCH_MENU_REMINDER_OFFSET: f32 = CONTEXT_MENU_PADDING + CONTEXT_MENU_ITEM_HEIGHT;
pub const BATCH_MENU_MOVE_OFFSET: f32 = CONTEXT_MENU_PADDING + CONTEXT_MENU_ITEM_HEIGHT * 2.0;
pub const BATCH_MENU_HEIGHT: f32 = CONTEXT_MENU_PADDING * 2.0 + CONTEXT_MENU_ITEM_HEIGHT * 3.0;
/// Gap between the floating batch bar trigger and its menu panel.
pub const CONTEXT_MENU_ANCHOR_GAP: f32 = 8.0;
/// Pointer dwell before a submenu trigger opens its submenu on hover.
pub const SUBMENU_OPEN_HOVER_DELAY: std::time::Duration = std::time::Duration::from_millis(110);
/// Pointer dwell before a non-trigger row dismisses an open submenu on hover.
/// Longer than a diagonal pass so crossing neighbors to reach the submenu does
/// not close it prematurely.
pub const SUBMENU_CLOSE_HOVER_DELAY: std::time::Duration = std::time::Duration::from_millis(140);

/// Vertical offset of the submenu relative to the main panel for a context menu key.
pub fn submenu_offset_for_key(key: u8) -> f32 {
    if key == LIST_SUBMENU_KEY {
        MOVE_SUBMENU_OFFSET
    } else if key == REMINDER_SUBMENU_KEY {
        REMINDER_SUBMENU_OFFSET
    } else {
        PRIORITY_SUBMENU_OFFSET
    }
}

/// Submenu trigger offset for the compact three-row batch "more" menu.
pub fn batch_submenu_offset_for_key(key: u8) -> f32 {
    if key == LIST_SUBMENU_KEY {
        BATCH_MENU_MOVE_OFFSET
    } else if key == REMINDER_SUBMENU_KEY {
        BATCH_MENU_REMINDER_OFFSET
    } else {
        BATCH_MENU_PRIORITY_OFFSET
    }
}

/// Preset-only reminder choices for the task context submenu (no custom input).
/// `None` means no reminder; `Some(0)` fires at the due time.
pub fn reminder_menu_choices(locale: Locale) -> Vec<(Option<u32>, &'static str)> {
    reminder_select_choices(locale)
        .into_iter()
        .filter_map(|(choice, label)| match choice {
            ReminderChoice::None => Some((None, label)),
            ReminderChoice::AtDueTime => Some((Some(0), label)),
            ReminderChoice::MinutesBefore(minutes) => Some((Some(minutes), label)),
            ReminderChoice::Custom => None,
        })
        .collect()
}

pub const TASK_MENU_HEIGHT: f32 = CONTEXT_MENU_PADDING * 2.0
    + CONTEXT_MENU_ITEM_HEIGHT * 6.0
    + CONTEXT_MENU_SEPARATOR_HEIGHT * 2.0;
pub const LIST_MENU_HEIGHT: f32 = CONTEXT_MENU_PADDING * 2.0 + CONTEXT_MENU_ITEM_HEIGHT * 2.0;

/// How a context menu panel is anchored inside the workspace overlay layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuPlacement {
    /// Top-left corner lands on the pointer (right-click menus).
    Pointer,
    /// Right edge aligns to the trigger's top-right, panel sits above the trigger.
    AboveRight,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MenuPoint {
    pub x: f32,
    pub y: f32,
}

/// Places a context menu at the cursor and shifts it inside the viewport.
pub fn context_menu_position(
    cursor: (f32, f32),
    menu_size: (f32, f32),
    viewport: (f32, f32),
) -> MenuPoint {
    let max_x = (viewport.0 - menu_size.0 - CONTEXT_MENU_MARGIN).max(CONTEXT_MENU_MARGIN);
    let max_y = (viewport.1 - menu_size.1 - CONTEXT_MENU_MARGIN).max(CONTEXT_MENU_MARGIN);
    MenuPoint {
        x: cursor.0.clamp(CONTEXT_MENU_MARGIN, max_x),
        y: cursor.1.clamp(CONTEXT_MENU_MARGIN, max_y),
    }
}

/// Places a menu above and right-aligned to a trigger's top-right corner.
pub fn context_menu_above_right(
    anchor_top_right: (f32, f32),
    menu_size: (f32, f32),
    viewport: (f32, f32),
) -> MenuPoint {
    let max_x = (viewport.0 - menu_size.0 - CONTEXT_MENU_MARGIN).max(CONTEXT_MENU_MARGIN);
    let max_y = (viewport.1 - menu_size.1 - CONTEXT_MENU_MARGIN).max(CONTEXT_MENU_MARGIN);
    MenuPoint {
        x: (anchor_top_right.0 - menu_size.0).clamp(CONTEXT_MENU_MARGIN, max_x),
        y: (anchor_top_right.1 - CONTEXT_MENU_ANCHOR_GAP - menu_size.1)
            .clamp(CONTEXT_MENU_MARGIN, max_y),
    }
}

/// Places a submenu beside its main menu, flipping left when the right side overflows.
pub fn submenu_position(
    main: MenuPoint,
    main_width: f32,
    trigger_offset: f32,
    submenu_size: (f32, f32),
    viewport: (f32, f32),
) -> MenuPoint {
    let right = main.x + main_width + SUBMENU_GAP;
    let left = main.x - SUBMENU_GAP - submenu_size.0;
    let x = if right + submenu_size.0 <= viewport.0 - CONTEXT_MENU_MARGIN {
        right
    } else {
        left
    };
    let max_x = (viewport.0 - submenu_size.0 - CONTEXT_MENU_MARGIN).max(CONTEXT_MENU_MARGIN);
    let max_y = (viewport.1 - submenu_size.1 - CONTEXT_MENU_MARGIN).max(CONTEXT_MENU_MARGIN);
    MenuPoint {
        x: x.clamp(CONTEXT_MENU_MARGIN, max_x),
        y: (main.y + trigger_offset).clamp(CONTEXT_MENU_MARGIN, max_y),
    }
}
