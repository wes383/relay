//! Undo lifecycle tests for batch task modifications.

use iced::keyboard::Modifiers;

use super::batch_tests::{TODAY, select_with, test_app};
use super::{Message, RelayApp};
use crate::logic::workspace_data::TaskPriority;

fn undo_last(app: &mut RelayApp) {
    let id = app.toasts().last().expect("toast").id;
    let _ = app.update(Message::ToastUndo(id));
}

fn selected_tasks(app: &RelayApp) -> impl Iterator<Item = &crate::logic::workspace_data::Task> {
    app.data
        .tasks
        .iter()
        .filter(|t| t.id == "t1" || t.id == "t2")
}

#[test]
fn batch_modifications_offer_undo_to_restore_previous_data() {
    let mut app = test_app();

    select_with(&mut app, Modifiers::CTRL, "t1");
    select_with(&mut app, Modifiers::CTRL, "t2");
    let _ = app.update(Message::BatchMarkDone);
    assert!(selected_tasks(&app).all(|t| t.done));
    undo_last(&mut app);
    assert!(selected_tasks(&app).all(|t| !t.done));

    select_with(&mut app, Modifiers::CTRL, "t1");
    select_with(&mut app, Modifiers::CTRL, "t2");
    let _ = app.update(Message::BatchSetPriority(TaskPriority::P1));
    assert!(selected_tasks(&app).all(|t| t.priority == TaskPriority::P1));
    undo_last(&mut app);
    assert!(selected_tasks(&app).all(|t| t.priority == TaskPriority::P4));

    select_with(&mut app, Modifiers::CTRL, "t1");
    let _ = app.update(Message::BatchMoveToList("home".to_owned()));
    assert_eq!(app.data.tasks[0].list_id, "home");
    undo_last(&mut app);
    assert_eq!(app.data.tasks[0].list_id, "work");

    for task in app
        .data
        .tasks
        .iter_mut()
        .filter(|t| t.id == "t1" || t.id == "t2")
    {
        task.due_date = Some(TODAY.to_owned());
        task.due_time = Some("09:30".to_owned());
    }
    select_with(&mut app, Modifiers::CTRL, "t1");
    select_with(&mut app, Modifiers::CTRL, "t2");
    let _ = app.update(Message::BatchSetReminder(Some(15)));
    assert!(selected_tasks(&app).all(|t| t.reminder_lead_minutes == Some(15)));
    undo_last(&mut app);
    assert!(selected_tasks(&app).all(|t| t.reminder_lead_minutes.is_none()));
}
