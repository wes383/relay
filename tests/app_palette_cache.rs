//! Integration tests for command palette result caching and invalidation.

use relay_desktop::app::{BootConfig, Message, RelayApp};
use relay_desktop::logic::task_mutations::set_task_title_in_place;
use relay_desktop::logic::workspace_data::{Task, TaskPriority};
use relay_desktop::storage::{StoredState, UserSettings};

fn sample_task(id: &str, title: &str) -> Task {
    Task {
        id: id.to_string(),
        title: title.to_string(),
        description: String::new(),
        list_id: "inbox".to_string(),
        due_date: None,
        due_time: None,
        reminder_lead_minutes: None,
        reminder_fired_key: None,
        priority: TaskPriority::P4,
        subtasks: Vec::new(),
        recurrence: None,
        recurrence_index: None,
        series_id: None,
        done: false,
        completed_at: None,
        created_at: 1_700_000_000_000,
    }
}

#[test]
fn palette_cache_invalidates_on_query_and_dirty_data_without_persistence() {
    let settings = UserSettings::default();
    let mut initial = StoredState::fresh_with_clock("2026-12-23", settings, 1_700_000_000_000);
    initial.data.lists[0].id = "inbox".to_string();
    initial.data.tasks = vec![
        sample_task("t1", "Write report"),
        sample_task("t2", "Read book"),
    ];

    let (mut app, _) = RelayApp::boot_with(BootConfig {
        storage_path: None,
        fixed_today: Some("2026-12-23".to_string()),
        initial_state: Some(initial),
        persist: false,
        ..BootConfig::default()
    });

    let _ = app.update(Message::CommandPaletteOpen);
    assert_eq!(app.command_palette_results().len(), 2);

    let _ = app.update(Message::CommandPaletteQueryChanged("write".to_string()));
    let _ = app.update(Message::CommandPaletteHover(0));
    let _ = app.update(Message::CommandPaletteMove(1));
    let results = app.command_palette_results();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].id, "t1");

    // Rename outside the palette; mark_dirty must invalidate even when persist is false.
    assert!(set_task_title_in_place(&mut app.data, "t2", "Read report"));
    app.mark_dirty();
    let uncached = app.command_palette_results();
    assert!(uncached.iter().all(|task| task.title != "Read report"));

    let _ = app.update(Message::CommandPaletteQueryChanged("report".to_string()));
    let results = app.command_palette_results();
    assert_eq!(results.len(), 2);

    let _ = app.update(Message::CommandPaletteQueryChanged("read".to_string()));
    let results = app.command_palette_results();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].id, "t2");
}
