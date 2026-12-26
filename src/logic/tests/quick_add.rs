use crate::logic::nlp_input::ParsedTaskInput;
use crate::logic::quick_add::{
    QUICK_ADD_EDGE, build_quick_add_draft, default_quick_add_list_id, quick_add_geometry,
};
use crate::logic::recurrence::{RecurrenceFreq, RecurrenceRule};
use crate::logic::workspace_data::{ListIconKey, ListMeta, TaskPriority};

fn list(id: &str, name: &str) -> ListMeta {
    ListMeta {
        id: id.to_owned(),
        name: name.to_owned(),
        icon: ListIconKey::Folder,
    }
}

fn lists() -> Vec<ListMeta> {
    vec![list("inbox", "Inbox"), list("work", "Work")]
}

#[test]
fn quick_add_geometry_clamps_to_narrow_windows() {
    let normal = quick_add_geometry(1280.0, 720.0);
    assert_eq!(normal.width, 560.0);
    assert_eq!(normal.top, 144.0);

    let narrow = quick_add_geometry(300.0, 100.0);
    assert_eq!(narrow.width, 268.0);
    assert_eq!(narrow.top, 20.0);

    let tiny = quick_add_geometry(20.0, 10.0);
    assert_eq!(tiny.width, 0.0);
    assert_eq!(tiny.top, QUICK_ADD_EDGE);
}

#[test]
fn default_list_prefers_active_then_first_then_empty() {
    let lists = lists();
    assert_eq!(default_quick_add_list_id(Some("work"), &lists), "work");
    assert_eq!(default_quick_add_list_id(Some("missing"), &lists), "inbox");
    assert_eq!(default_quick_add_list_id(None, &lists), "inbox");
    assert_eq!(default_quick_add_list_id(Some("work"), &[]), "");
    assert_eq!(default_quick_add_list_id(None, &[]), "");
}

#[test]
fn draft_requires_a_title() {
    let lists = lists();
    let parsed = ParsedTaskInput {
        clean_title: "   ".to_owned(),
        priority: Some(TaskPriority::P1),
        ..Default::default()
    };
    assert!(build_quick_add_draft(&parsed, "inbox", &lists, "2026-12-25").is_none());
}

#[test]
fn draft_maps_parsed_fields_and_defaults() {
    let lists = lists();
    let parsed = ParsedTaskInput {
        clean_title: "  Ship release  ".to_owned(),
        due_date: Some("2026-12-28".to_owned()),
        due_time: Some("15:30".to_owned()),
        priority: Some(TaskPriority::P1),
        list_id: Some("work".to_owned()),
        recurrence: None,
        spans: Vec::new(),
    };
    let draft = build_quick_add_draft(&parsed, "inbox", &lists, "2026-12-25").unwrap();
    assert_eq!(draft.title, "Ship release");
    assert_eq!(draft.description, "");
    assert_eq!(draft.list_id, "work");
    assert_eq!(draft.due_date.as_deref(), Some("2026-12-28"));
    assert_eq!(draft.due_time.as_deref(), Some("15:30"));
    assert_eq!(draft.priority, TaskPriority::P1);
    assert!(draft.recurrence.is_none());
}

#[test]
fn draft_falls_back_to_default_list_and_p4() {
    let lists = lists();
    let parsed = ParsedTaskInput {
        clean_title: "Buy milk".to_owned(),
        ..Default::default()
    };
    let draft = build_quick_add_draft(&parsed, "work", &lists, "2026-12-25").unwrap();
    assert_eq!(draft.list_id, "work");
    assert_eq!(draft.priority, TaskPriority::P4);
    assert_eq!(draft.due_date, None);
    assert_eq!(draft.due_time, None);

    let stale = ParsedTaskInput {
        clean_title: "Still works".to_owned(),
        list_id: Some("deleted-list".to_owned()),
        ..Default::default()
    };
    let draft = build_quick_add_draft(&stale, "missing-default", &lists, "2026-12-25").unwrap();
    assert_eq!(draft.list_id, "inbox");

    let no_lists = build_quick_add_draft(&stale, "work", &[], "2026-12-25").unwrap();
    assert_eq!(no_lists.list_id, "");
}

#[test]
fn draft_anchors_monthly_recurrence_to_due_date() {
    let lists = lists();
    let parsed = ParsedTaskInput {
        clean_title: "Pay rent".to_owned(),
        due_date: Some("2026-12-28".to_owned()),
        recurrence: Some(RecurrenceRule::simple(RecurrenceFreq::Monthly, 1)),
        ..Default::default()
    };
    let draft = build_quick_add_draft(&parsed, "inbox", &lists, "2026-12-25").unwrap();
    let rule = draft.recurrence.unwrap();
    assert_eq!(rule.freq, RecurrenceFreq::Monthly);
    assert_eq!(rule.anchor_day, Some(28));

    let explicit = ParsedTaskInput {
        recurrence: Some(RecurrenceRule {
            anchor_day: Some(15),
            ..RecurrenceRule::simple(RecurrenceFreq::Monthly, 1)
        }),
        ..parsed
    };
    let draft = build_quick_add_draft(&explicit, "inbox", &lists, "2026-12-25").unwrap();
    assert_eq!(draft.recurrence.unwrap().anchor_day, Some(15));
}
