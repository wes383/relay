//! Filter tab construction for the derived workspace view.

use super::{TaskTabView, tab_label};
use crate::logic::i18n::Locale;
use crate::logic::workspace_data::TabId;

pub(super) struct TabsBuildContext {
    pub tabs_enabled: bool,
    pub is_today_view: bool,
    pub locale: Locale,
    pub visible_tab: TabId,
    pub today_tab_active: TabId,
    pub scope_count: usize,
    pub overdue_count: usize,
    pub today_count: usize,
    pub upcoming_count: usize,
    pub unscheduled_count: usize,
}

pub(super) fn build_tabs(context: TabsBuildContext) -> Option<Vec<TaskTabView>> {
    let tab = |id: TabId, count: usize, active: bool| TaskTabView {
        id,
        label: tab_label(context.locale, id).to_string(),
        count,
        active,
    };

    if context.tabs_enabled {
        let mut tabs = vec![
            tab(
                TabId::All,
                context.scope_count,
                context.visible_tab == TabId::All,
            ),
            tab(
                TabId::Today,
                context.today_count,
                context.visible_tab == TabId::Today,
            ),
        ];
        if context.overdue_count > 0 {
            tabs.insert(
                1,
                tab(
                    TabId::Overdue,
                    context.overdue_count,
                    context.visible_tab == TabId::Overdue,
                ),
            );
        }
        if context.upcoming_count > 0 {
            tabs.push(tab(
                TabId::Upcoming,
                context.upcoming_count,
                context.visible_tab == TabId::Upcoming,
            ));
        }
        if context.unscheduled_count > 0 {
            tabs.push(tab(
                TabId::Unscheduled,
                context.unscheduled_count,
                context.visible_tab == TabId::Unscheduled,
            ));
        }
        return Some(tabs);
    }

    if context.is_today_view && context.overdue_count > 0 {
        return Some(vec![
            tab(
                TabId::All,
                context.scope_count,
                context.today_tab_active == TabId::All,
            ),
            tab(
                TabId::Overdue,
                context.overdue_count,
                context.today_tab_active == TabId::Overdue,
            ),
            tab(
                TabId::Today,
                context.today_count,
                context.today_tab_active == TabId::Today,
            ),
        ]);
    }
    None
}
