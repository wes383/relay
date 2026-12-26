use crate::logic::startup::{
    LastVisitedView, STARTUP_VIEW_OPTIONS, StartupView, VIEW_MODE_OPTIONS, resolve_startup_view,
};
use crate::logic::workspace_data::{ListIconKey, ListMeta, NavId, ViewMode};

fn lists() -> Vec<ListMeta> {
    vec![
        ListMeta {
            id: "work".to_owned(),
            name: "Work".to_owned(),
            icon: ListIconKey::Briefcase,
        },
        ListMeta {
            id: "life".to_owned(),
            name: "Life".to_owned(),
            icon: ListIconKey::Home,
        },
    ]
}

#[test]
fn defaults_preserve_existing_startup_behavior() {
    assert_eq!(StartupView::default(), StartupView::All);
    assert_eq!(ViewMode::default(), ViewMode::List);
    assert_eq!(
        STARTUP_VIEW_OPTIONS,
        [
            StartupView::All,
            StartupView::Today,
            StartupView::LastVisited,
            StartupView::List
        ]
    );
    assert_eq!(
        VIEW_MODE_OPTIONS,
        [ViewMode::List, ViewMode::Board, ViewMode::Calendar]
    );
    assert_eq!(LastVisitedView::default().nav, NavId::MyTasks);
    assert_eq!(LastVisitedView::default().list_id, None);
}

#[test]
fn fixed_startup_views_resolve_to_all_or_today() {
    let last = LastVisitedView::default();
    let all = resolve_startup_view(StartupView::All, Some("work"), &last, &lists());
    assert_eq!(all.nav, NavId::MyTasks);
    assert_eq!(all.list_id, None);

    let today = resolve_startup_view(StartupView::Today, Some("work"), &last, &lists());
    assert_eq!(today.nav, NavId::Today);
    assert_eq!(today.list_id, None);
}

#[test]
fn startup_list_uses_existing_list_and_falls_back_to_all_when_missing() {
    let last = LastVisitedView::default();
    let work = resolve_startup_view(StartupView::List, Some("work"), &last, &lists());
    assert_eq!(work.nav, NavId::MyTasks);
    assert_eq!(work.list_id.as_deref(), Some("work"));

    let missing = resolve_startup_view(StartupView::List, Some("deleted"), &last, &lists());
    assert_eq!(missing.nav, NavId::MyTasks);
    assert_eq!(missing.list_id, None);

    let none = resolve_startup_view(StartupView::List, None, &last, &lists());
    assert_eq!(none.nav, NavId::MyTasks);
    assert_eq!(none.list_id, None);
}

#[test]
fn last_visited_restores_list_or_nav_and_handles_deleted_lists() {
    let list_last = LastVisitedView {
        nav: NavId::MyTasks,
        list_id: Some("life".to_owned()),
    };
    let restored = resolve_startup_view(StartupView::LastVisited, None, &list_last, &lists());
    assert_eq!(restored.nav, NavId::MyTasks);
    assert_eq!(restored.list_id.as_deref(), Some("life"));

    let today_last = LastVisitedView {
        nav: NavId::Today,
        list_id: None,
    };
    let today = resolve_startup_view(StartupView::LastVisited, None, &today_last, &lists());
    assert_eq!(today.nav, NavId::Today);
    assert_eq!(today.list_id, None);

    let completed_last = LastVisitedView {
        nav: NavId::Completed,
        list_id: None,
    };
    let completed = resolve_startup_view(StartupView::LastVisited, None, &completed_last, &lists());
    assert_eq!(completed.nav, NavId::Completed);
    assert_eq!(completed.list_id, None);

    let deleted_last = LastVisitedView {
        nav: NavId::MyTasks,
        list_id: Some("deleted".to_owned()),
    };
    let fallback = resolve_startup_view(StartupView::LastVisited, None, &deleted_last, &lists());
    assert_eq!(fallback.nav, NavId::MyTasks);
    assert_eq!(fallback.list_id, None);
}
