//! Sidebar derivation helpers: list icon options and sidebar item counts.

use std::collections::HashMap;

use super::workspace_data::{AppData, ListIconKey};

/// Ordered list icon choices shown in the list create/edit dialog (5 × 6 grid).
pub const LIST_ICON_OPTIONS: [ListIconKey; 30] = [
    ListIconKey::Book,
    ListIconKey::Coffee,
    ListIconKey::Heart,
    ListIconKey::Briefcase,
    ListIconKey::Bulb,
    ListIconKey::Folder,
    ListIconKey::Home,
    ListIconKey::Plane,
    ListIconKey::ShoppingCart,
    ListIconKey::Utensils,
    ListIconKey::Dumbbell,
    ListIconKey::GraduationCap,
    ListIconKey::Code,
    ListIconKey::Music,
    ListIconKey::Gamepad,
    ListIconKey::Camera,
    ListIconKey::Wallet,
    ListIconKey::Gift,
    ListIconKey::Palette,
    ListIconKey::Paw,
    ListIconKey::Star,
    ListIconKey::Flag,
    ListIconKey::Calendar,
    ListIconKey::Clock,
    ListIconKey::Bookmark,
    ListIconKey::Tag,
    ListIconKey::Sprout,
    ListIconKey::ChefHat,
    ListIconKey::Film,
    ListIconKey::Car,
];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NavCounts {
    pub my_tasks: usize,
    pub today: usize,
    pub completed: usize,
}

/// Counts mirror the web sidebar: open tasks, open tasks due on or before today,
/// and completed tasks.
pub fn nav_counts(data: &AppData, today: &str) -> NavCounts {
    let mut counts = NavCounts::default();
    for task in &data.tasks {
        if task.done {
            counts.completed += 1;
            continue;
        }
        counts.my_tasks += 1;
        if task
            .due_date
            .as_deref()
            .is_some_and(|due_date| !due_date.is_empty() && due_date <= today)
        {
            counts.today += 1;
        }
    }
    counts
}

/// Open task count shown on a sidebar list row.
pub fn list_task_count(data: &AppData, list_id: &str) -> usize {
    data.tasks
        .iter()
        .filter(|task| !task.done && task.list_id == list_id)
        .count()
}

/// Open task counts for every known list in one pass, keyed by list id, so
/// view rebuilds do not rescan all tasks once per sidebar row.
pub fn list_task_counts(data: &AppData) -> HashMap<String, usize> {
    let mut counts: HashMap<String, usize> =
        data.lists.iter().map(|list| (list.id.clone(), 0)).collect();
    for task in &data.tasks {
        if task.done {
            continue;
        }
        if let Some(count) = counts.get_mut(&task.list_id) {
            *count += 1;
        }
    }
    counts
}

/// Trailing affordances rendered on a sidebar list row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListRowAffordances {
    pub count: bool,
    pub menu_trigger: bool,
}

/// Resolves the trailing count and ellipsis menu trigger of a sidebar list row.
///
/// Resting desktop rows show only the count; hovering, keyboard focus, or an
/// open menu swaps it for the ellipsis trigger. Navigation sheets keep the
/// trigger beside the count because the wider padding separates them. While a
/// list drag is active the trigger is inert, so every row shows only the count
/// (matching Web) and the ellipsis glyph never overlaps the count.
pub fn list_row_affordances(
    dragging: bool,
    menu_open: bool,
    focus_visible: bool,
    sheet: bool,
    row_hovered: bool,
) -> ListRowAffordances {
    let menu_trigger = !dragging && (sheet || menu_open || row_hovered || focus_visible);
    let count = dragging || (!menu_open && !focus_visible && (sheet || !row_hovered));
    ListRowAffordances {
        count,
        menu_trigger,
    }
}
