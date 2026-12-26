//! Session-only back/forward history over workspace destinations.

use serde::{Deserialize, Serialize};

use crate::logic::workspace_data::NavId;

pub const MAX_NAVIGATION_HISTORY: usize = 50;

/// A workspace destination (primary nav or a specific list). Shared by
/// startup resolution, persisted last-visited state, and session history.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ViewDestination {
    pub nav: NavId,
    pub list_id: Option<String>,
}

impl ViewDestination {
    pub fn all() -> Self {
        Self {
            nav: NavId::MyTasks,
            list_id: None,
        }
    }

    pub fn is_valid(&self, lists: &[crate::logic::workspace_data::ListMeta]) -> bool {
        self.list_id
            .as_ref()
            .is_none_or(|id| lists.iter().any(|list| list.id == *id))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NavigationHistory {
    entries: Vec<ViewDestination>,
    index: usize,
}

impl NavigationHistory {
    pub fn new(current: ViewDestination) -> Self {
        Self {
            entries: vec![current],
            index: 0,
        }
    }

    pub fn current(&self) -> Option<&ViewDestination> {
        self.entries.get(self.index)
    }

    pub fn can_back(&self) -> bool {
        self.index > 0
    }

    pub fn can_forward(&self) -> bool {
        self.index + 1 < self.entries.len()
    }

    pub fn push(&mut self, destination: ViewDestination) {
        if self.current() == Some(&destination) {
            return;
        }
        self.entries.truncate(self.index + 1);
        self.entries.push(destination);
        if self.entries.len() > MAX_NAVIGATION_HISTORY {
            let overflow = self.entries.len() - MAX_NAVIGATION_HISTORY;
            self.entries.drain(0..overflow);
        }
        self.index = self.entries.len() - 1;
    }

    pub fn back(&mut self) -> Option<ViewDestination> {
        if !self.can_back() {
            return None;
        }
        self.index -= 1;
        self.current().cloned()
    }

    pub fn forward(&mut self) -> Option<ViewDestination> {
        if !self.can_forward() {
            return None;
        }
        self.index += 1;
        self.current().cloned()
    }

    pub fn reset(&mut self, destination: ViewDestination) {
        *self = Self::new(destination);
    }

    /// Removes every entry referencing a deleted list. If the current entry
    /// was deleted, it becomes All tasks and the forward stack is discarded
    /// (the fallback is a new navigation, not a redo target).
    pub fn remove_list(&mut self, list_id: &str) {
        let Some(current) = self.current() else {
            return;
        };
        let current_removed = current.list_id.as_deref() == Some(list_id);
        if current_removed {
            self.entries.truncate(self.index);
            self.entries
                .retain(|destination| destination.list_id.as_deref() != Some(list_id));
            self.entries.dedup();
            let fallback = ViewDestination::all();
            if self.entries.last() != Some(&fallback) {
                self.entries.push(fallback);
            }
            self.index = self.entries.len() - 1;
            return;
        }
        let mut entries = Vec::with_capacity(self.entries.len());
        let mut new_index = 0;
        for (original_index, destination) in self.entries.iter().enumerate() {
            if destination.list_id.as_deref() == Some(list_id) {
                continue;
            }
            if entries.last() == Some(destination) {
                if original_index == self.index {
                    new_index = entries.len() - 1;
                }
                continue;
            }
            entries.push(destination.clone());
            if original_index == self.index {
                new_index = entries.len() - 1;
            }
        }
        self.entries = entries;
        self.index = new_index;
    }
}
