use crate::logic::navigation_history::{
    MAX_NAVIGATION_HISTORY, NavigationHistory, ViewDestination,
};
use crate::logic::workspace_data::NavId;

fn all() -> ViewDestination {
    ViewDestination::all()
}

fn today() -> ViewDestination {
    ViewDestination {
        nav: NavId::Today,
        list_id: None,
    }
}

fn list(id: &str) -> ViewDestination {
    ViewDestination {
        nav: NavId::MyTasks,
        list_id: Some(id.to_owned()),
    }
}

#[test]
fn new_and_reset_start_with_single_current_destination() {
    let mut history = NavigationHistory::new(all());
    assert_eq!(history.current(), Some(&all()));
    assert!(!history.can_back());
    assert!(!history.can_forward());
    assert_eq!(history.back(), None);
    assert_eq!(history.forward(), None);

    history.push(list("work"));
    history.reset(today());
    assert_eq!(history.current(), Some(&today()));
    assert!(!history.can_back());
    assert!(!history.can_forward());
}

#[test]
fn push_dedupes_current_and_truncates_forward_stack() {
    let mut history = NavigationHistory::new(all());
    history.push(all());
    assert!(!history.can_back());

    history.push(list("life"));
    history.push(today());
    assert_eq!(history.back(), Some(list("life")));
    history.push(list("work"));
    assert_eq!(history.current(), Some(&list("work")));
    assert!(!history.can_forward());
    assert_eq!(history.back(), Some(list("life")));
    assert_eq!(history.back(), Some(all()));
    assert_eq!(history.back(), None);
}

#[test]
fn back_and_forward_move_cursor_without_losing_entries() {
    let mut history = NavigationHistory::new(all());
    history.push(list("work"));
    history.push(today());

    assert_eq!(history.back(), Some(list("work")));
    assert_eq!(history.back(), Some(all()));
    assert!(!history.can_back());
    assert!(history.can_forward());
    assert_eq!(history.forward(), Some(list("work")));
    assert_eq!(history.forward(), Some(today()));
    assert!(!history.can_forward());
    assert_eq!(history.forward(), None);
    assert_eq!(history.current(), Some(&today()));
}

#[test]
fn history_capacity_drops_oldest_entries() {
    let mut history = NavigationHistory::new(all());
    for index in 0..(MAX_NAVIGATION_HISTORY + 10) {
        history.push(list(&format!("list-{index}")));
    }
    let mut back_steps = 0;
    while history.back().is_some() {
        back_steps += 1;
    }
    assert_eq!(back_steps, MAX_NAVIGATION_HISTORY - 1);
}

#[test]
fn remove_list_prunes_entries_before_and_after_current() {
    let mut history = NavigationHistory::new(all());
    history.push(list("life"));
    history.push(list("work"));
    history.push(today());

    history.remove_list("life");
    assert_eq!(history.current(), Some(&today()));
    assert_eq!(history.back(), Some(list("work")));
    assert_eq!(history.back(), Some(all()));
    assert_eq!(history.forward(), Some(list("work")));
    assert_eq!(history.forward(), Some(today()));
}

#[test]
fn removing_current_list_falls_back_to_all_and_clears_forward() {
    let mut history = NavigationHistory::new(all());
    history.push(list("life"));
    history.push(list("work"));
    history.push(today());
    assert_eq!(history.back(), Some(list("work")));

    history.remove_list("work");
    assert_eq!(history.current(), Some(&all()));
    assert!(!history.can_forward());
    assert_eq!(history.back(), Some(list("life")));
    assert_eq!(history.back(), Some(all()));
}

#[test]
fn removing_current_list_dedupes_adjacent_all_entries() {
    let mut history = NavigationHistory::new(all());
    history.push(list("life"));
    history.remove_list("life");
    assert_eq!(history.current(), Some(&all()));
    assert!(!history.can_back());
    assert!(!history.can_forward());

    let mut repeated = NavigationHistory::new(all());
    repeated.push(list("life"));
    repeated.push(all());
    repeated.remove_list("life");
    assert_eq!(repeated.current(), Some(&all()));
    assert!(!repeated.can_back());
}

#[test]
fn remove_list_collapses_duplicate_entries_created_by_pruning() {
    let mut history = NavigationHistory::new(all());
    history.push(list("life"));
    history.push(all());
    history.push(today());

    history.remove_list("life");
    assert_eq!(history.current(), Some(&today()));
    assert_eq!(history.back(), Some(all()));
    assert_eq!(history.back(), None);
    assert_eq!(history.forward(), Some(today()));
    assert_eq!(history.forward(), None);
}
