//! Startup destination and default layout preferences (desktop-only settings).

use serde::{Deserialize, Serialize};

use crate::logic::workspace_data::{ListMeta, NavId, ViewMode};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StartupView {
    /// Preserve the pre-setting behavior: open All tasks.
    #[default]
    All,
    Today,
    LastVisited,
    List,
}

pub const STARTUP_VIEW_OPTIONS: [StartupView; 4] = [
    StartupView::All,
    StartupView::Today,
    StartupView::LastVisited,
    StartupView::List,
];

pub const VIEW_MODE_OPTIONS: [ViewMode; 3] = [ViewMode::List, ViewMode::Board, ViewMode::Calendar];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LastVisitedView {
    pub nav: NavId,
    pub list_id: Option<String>,
}

impl Default for LastVisitedView {
    fn default() -> Self {
        Self {
            nav: NavId::MyTasks,
            list_id: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartupDestination {
    pub nav: NavId,
    pub list_id: Option<String>,
}

/// Resolves the launch destination. Unknown/deleted lists fall back to All
/// tasks so stale state never blocks startup.
pub fn resolve_startup_view(
    startup: StartupView,
    startup_list_id: Option<&str>,
    last_visited: &LastVisitedView,
    lists: &[ListMeta],
) -> StartupDestination {
    let existing_list = |id: Option<&str>| {
        id.filter(|id| lists.iter().any(|list| list.id == **id))
            .map(str::to_owned)
    };
    match startup {
        StartupView::All => StartupDestination {
            nav: NavId::MyTasks,
            list_id: None,
        },
        StartupView::Today => StartupDestination {
            nav: NavId::Today,
            list_id: None,
        },
        StartupView::List => StartupDestination {
            nav: NavId::MyTasks,
            list_id: existing_list(startup_list_id),
        },
        StartupView::LastVisited => {
            if let Some(list_id) = existing_list(last_visited.list_id.as_deref()) {
                StartupDestination {
                    nav: NavId::MyTasks,
                    list_id: Some(list_id),
                }
            } else {
                StartupDestination {
                    nav: last_visited.nav,
                    list_id: None,
                }
            }
        }
    }
}
