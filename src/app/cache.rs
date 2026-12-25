//! Epoch-keyed caches for derived sidebar counts and selected task lookup,
//! reused across view rebuilds.

use std::cell::Ref;
use std::collections::HashMap;

use super::RelayApp;
use crate::logic::sidebar::{NavCounts, list_task_counts, nav_counts};

#[derive(Debug, Default)]
pub(crate) struct SelectedTaskIndexCache {
    valid: bool,
    epoch: u64,
    task_id: String,
    index: Option<usize>,
}

#[derive(Debug, Default)]
pub(crate) struct SidebarCountsCache {
    valid: bool,
    epoch: u64,
    today: String,
    pub(crate) nav: NavCounts,
    lists: HashMap<String, usize>,
}

impl SidebarCountsCache {
    pub(crate) fn list_count(&self, list_id: &str) -> usize {
        self.lists.get(list_id).copied().unwrap_or(0)
    }
}

impl RelayApp {
    /// Sidebar and title-bar task counts cached until `data_epoch` or `today`
    /// changes, so each view rebuild reuses one task scan instead of
    /// `nav_counts` + one `list_task_count` per list.
    pub(crate) fn sidebar_counts(&self) -> Ref<'_, SidebarCountsCache> {
        {
            let mut cache = self.sidebar_counts_cache.borrow_mut();
            if !cache.valid || cache.epoch != self.data_epoch || cache.today != self.today {
                cache.nav = nav_counts(&self.data, &self.today);
                cache.lists = list_task_counts(&self.data);
                cache.epoch = self.data_epoch;
                cache.today.clear();
                cache.today.push_str(&self.today);
                cache.valid = true;
            }
        }
        self.sidebar_counts_cache.borrow()
    }

    /// Index of the task with `id` in `data.tasks`, cached until `data_epoch`
    /// or the id changes, so selection-dependent view reads avoid a task scan.
    pub(crate) fn selected_task_index(&self, id: &str) -> Option<usize> {
        let mut cache = self.selected_task_index_cache.borrow_mut();
        if !cache.valid || cache.epoch != self.data_epoch || cache.task_id != id {
            cache.index = self.data.tasks.iter().position(|task| task.id == id);
            cache.epoch = self.data_epoch;
            cache.task_id.clear();
            cache.task_id.push_str(id);
            cache.valid = true;
        }
        cache.index
    }
}
