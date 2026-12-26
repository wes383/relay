//! Todoist-style quick-add geometry, default-list choice, and task draft
//! assembly. The parser produces [`ParsedTaskInput`]; this module turns it
//! into a persisted [`TaskDraft`] without touching app state or IO.

use crate::logic::nlp_input::ParsedTaskInput;
use crate::logic::recurrence::with_recurrence_anchor;
use crate::logic::workspace_data::{ListMeta, TaskDraft, TaskPriority};

pub const QUICK_ADD_WIDTH: f32 = 560.0;
pub const QUICK_ADD_EDGE: f32 = 16.0;
pub const QUICK_ADD_TOP_RATIO: f32 = 0.2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuickAddGeometry {
    pub width: f32,
    pub top: f32,
}

/// Panel width and top offset for the quick-add bar, clamped to stay inside
/// narrow windows.
pub fn quick_add_geometry(window_width: f32, window_height: f32) -> QuickAddGeometry {
    let width = QUICK_ADD_WIDTH.min((window_width - QUICK_ADD_EDGE * 2.0).max(0.0));
    let top = (window_height * QUICK_ADD_TOP_RATIO).max(QUICK_ADD_EDGE);
    QuickAddGeometry { width, top }
}

/// Uses the currently selected list when it still exists, otherwise the first
/// list, or an empty string when there are no lists yet.
pub fn default_quick_add_list_id(active_list_id: Option<&str>, lists: &[ListMeta]) -> String {
    active_list_id
        .filter(|id| lists.iter().any(|list| list.id == *id))
        .map(str::to_owned)
        .or_else(|| lists.first().map(|list| list.id.clone()))
        .unwrap_or_default()
}

/// Builds a new-task draft from parsed input. Explicit `#list` wins over the
/// default list; monthly/yearly recurrence is anchored to the resolved due
/// date (falling back to `today`) so rules without an explicit day behave
/// like tasks created through the regular dialog.
pub fn build_quick_add_draft(
    parsed: &ParsedTaskInput,
    default_list_id: &str,
    lists: &[ListMeta],
    today: &str,
) -> Option<TaskDraft> {
    let title = parsed.clean_title.trim();
    if title.is_empty() {
        return None;
    }
    let list_id = parsed
        .list_id
        .as_deref()
        .filter(|id| lists.iter().any(|list| list.id == *id))
        .map(str::to_owned)
        .or_else(|| {
            let fallback = if lists.iter().any(|list| list.id == default_list_id) {
                default_list_id
            } else {
                lists.first().map(|list| list.id.as_str()).unwrap_or("")
            };
            (!fallback.is_empty()).then(|| fallback.to_owned())
        })
        .unwrap_or_default();
    let due_date = parsed.due_date.clone();
    let recurrence = parsed.recurrence.as_ref().map(|rule| {
        with_recurrence_anchor(Some(rule), due_date.as_deref().unwrap_or(today), None)
            .ok()
            .flatten()
            .unwrap_or_else(|| rule.clone())
    });
    Some(TaskDraft {
        title: title.to_owned(),
        description: String::new(),
        list_id,
        due_date,
        due_time: parsed.due_time.clone(),
        reminder_lead_minutes: None,
        priority: parsed.priority.unwrap_or(TaskPriority::P4),
        recurrence,
    })
}
