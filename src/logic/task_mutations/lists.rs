//! Pure list reordering and list CRUD helpers.

use crate::logic::limits::{MAX_LIST_NAME_CHARS, clamp_chars};
use crate::logic::workspace_data::{AppData, ListIconKey, ListMeta};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListDropPosition {
    Before,
    After,
}

pub fn reorder_lists(
    lists: &[ListMeta],
    source_id: &str,
    target_id: &str,
    position: ListDropPosition,
) -> Option<Vec<ListMeta>> {
    if source_id == target_id {
        return None;
    }
    let source_index = lists.iter().position(|list| list.id == source_id)?;
    let moving = lists[source_index].clone();
    let remaining: Vec<ListMeta> = lists
        .iter()
        .filter(|list| list.id != source_id)
        .cloned()
        .collect();
    let target_index = remaining.iter().position(|list| list.id == target_id)?;
    let insert_index = match position {
        ListDropPosition::Before => target_index,
        ListDropPosition::After => target_index + 1,
    };
    let mut next_lists = remaining;
    next_lists.insert(insert_index, moving);
    Some(next_lists)
}

/// Computes the next id order for a drag preview without touching domain lists.
/// Returns `None` when the move is invalid (`source == target` or missing id).
pub fn reorder_id_order<S: AsRef<str>>(
    current: &[S],
    source_id: &str,
    target_id: &str,
    position: ListDropPosition,
) -> Option<Vec<String>> {
    if source_id == target_id
        || !current.iter().any(|id| id.as_ref() == source_id)
        || !current.iter().any(|id| id.as_ref() == target_id)
    {
        return None;
    }
    let mut next: Vec<String> = current
        .iter()
        .map(|id| id.as_ref().to_owned())
        .filter(|id| id != source_id)
        .collect();
    let target_index = next.iter().position(|id| id == target_id)?;
    let insert_index = match position {
        ListDropPosition::Before => target_index,
        ListDropPosition::After => target_index + 1,
    };
    next.insert(insert_index, source_id.to_owned());
    Some(next)
}

pub fn restore_list_order<S: AsRef<str>>(lists: &[ListMeta], order: &[S]) -> Vec<ListMeta> {
    let mut used = vec![false; lists.len()];
    let mut restored = Vec::with_capacity(lists.len());
    for id in order {
        let id = id.as_ref();
        if let Some(index) = lists
            .iter()
            .enumerate()
            .find(|(index, list)| !used[*index] && list.id == id)
            .map(|(index, _)| index)
        {
            used[index] = true;
            restored.push(lists[index].clone());
        }
    }
    for (index, list) in lists.iter().enumerate() {
        if !used[index] {
            restored.push(list.clone());
        }
    }
    restored
}

/// Appends a newly created list to the workspace.
pub fn add_list_in_place(data: &mut AppData, mut list: ListMeta) {
    list.name = clamp_chars(&list.name, MAX_LIST_NAME_CHARS);
    data.lists.push(list);
}

pub fn add_list(data: &AppData, list: ListMeta) -> AppData {
    let mut next = data.clone();
    add_list_in_place(&mut next, list);
    next
}

pub fn edit_list_in_place(data: &mut AppData, id: &str, name: &str, icon: ListIconKey) -> bool {
    let Some(index) = data.lists.iter().position(|list| list.id == id) else {
        return false;
    };
    data.lists[index].name = clamp_chars(name, MAX_LIST_NAME_CHARS);
    data.lists[index].icon = icon;
    true
}

/// Renames and re-icons an existing list. Returns `None` when the id is unknown.
pub fn edit_list(data: &AppData, id: &str, name: &str, icon: ListIconKey) -> Option<AppData> {
    let mut next = data.clone();
    edit_list_in_place(&mut next, id, name, icon).then_some(next)
}

pub fn remove_list_in_place(data: &mut AppData, id: &str) -> bool {
    if data.lists.len() <= 1 || !data.lists.iter().any(|list| list.id == id) {
        return false;
    }
    data.lists.retain(|list| list.id != id);
    data.tasks.retain(|task| task.list_id != id);
    true
}

/// Removes a list together with its tasks. Refuses to remove the last list.
pub fn remove_list(data: &AppData, id: &str) -> Option<AppData> {
    let mut next = data.clone();
    remove_list_in_place(&mut next, id).then_some(next)
}
