//! Explicit tokens: `#list` and `p1`–`p4`.

use super::common::*;
use crate::logic::workspace_data::TaskPriority;

#[test]
fn hash_list_tokens_match_case_insensitively() {
    let parsed = p("#工作 写周报");
    assert_eq!(parsed.clean_title, "写周报");
    assert_eq!(parsed.list_id.as_deref(), Some("work"));

    let parsed = p("#Study read book");
    assert_eq!(parsed.clean_title, "read book");
    assert_eq!(parsed.list_id.as_deref(), Some("study"));

    let parsed = p("#STUDY read book");
    assert_eq!(parsed.clean_title, "read book");
    assert_eq!(parsed.list_id.as_deref(), Some("study"));

    let parsed = p("#Deep Work write outline");
    assert_eq!(parsed.clean_title, "write outline");
    assert_eq!(parsed.list_id.as_deref(), Some("deep"));

    let parsed = p("task #工作");
    assert_eq!(parsed.clean_title, "task");
    assert_eq!(parsed.list_id.as_deref(), Some("work"));
}

#[test]
fn hash_list_token_respects_word_boundaries() {
    let parsed = p("#studyroom book room");
    assert_eq!(parsed.clean_title, "#studyroom book room");
    assert_eq!(parsed.list_id, None);

    let parsed = p("email#work follow up");
    assert_eq!(parsed.clean_title, "email#work follow up");
    assert_eq!(parsed.list_id, None);
}

#[test]
fn unknown_hashtags_stay_in_title_and_do_not_trigger_dates() {
    let parsed = p("#unknown 明天开会");
    assert_eq!(parsed.clean_title, "#unknown 开会");
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-26"));
    assert_eq!(parsed.list_id, None);

    let parsed = p("#Friday meeting");
    assert_eq!(parsed.clean_title, "#Friday meeting");
    assert_eq!(parsed.due_date, None);

    let parsed = p("#2026-12-31 party");
    assert_eq!(parsed.clean_title, "#2026-12-31 party");
    assert_eq!(parsed.due_date, None);

    let parsed = p("#年终总结 report");
    assert_eq!(parsed.clean_title, "#年终总结 report");
    assert_eq!(parsed.due_date, None);
}

#[test]
fn multiple_list_tokens_first_wins_and_all_are_stripped() {
    let parsed = p("#工作 #Study report");
    assert_eq!(parsed.clean_title, "report");
    assert_eq!(parsed.list_id.as_deref(), Some("work"));

    let parsed = p("#Study #工作 report");
    assert_eq!(parsed.clean_title, "report");
    assert_eq!(parsed.list_id.as_deref(), Some("study"));
}

#[test]
fn priority_tokens_parse_all_levels() {
    assert_eq!(p("p1 开会").priority, Some(TaskPriority::P1));
    assert_eq!(p("p2 开会").priority, Some(TaskPriority::P2));
    assert_eq!(p("p3 开会").priority, Some(TaskPriority::P3));
    assert_eq!(p("p4 开会").priority, Some(TaskPriority::P4));
    assert_eq!(p("P1 开会").clean_title, "开会");
    assert_eq!(p("P4紧急任务").priority, Some(TaskPriority::P4));
    assert_eq!(p("P4紧急任务").clean_title, "紧急任务");
    assert_eq!(p("开会 P2").priority, Some(TaskPriority::P2));
    assert_eq!(p("开会 P2").clean_title, "开会");
}

#[test]
fn priority_tokens_respect_bounds() {
    let parsed = p("p5 task");
    assert_eq!(parsed.priority, None);
    assert_eq!(parsed.clean_title, "p5 task");

    let parsed = p("p10 task");
    assert_eq!(parsed.priority, None);
    assert_eq!(parsed.clean_title, "p10 task");

    let parsed = p("p1x task");
    assert_eq!(parsed.priority, None);
    assert_eq!(parsed.clean_title, "p1x task");

    let parsed = p("top1 list");
    assert_eq!(parsed.priority, None);
    assert_eq!(parsed.clean_title, "top1 list");

    let parsed = p("step2 review");
    assert_eq!(parsed.priority, None);
    assert_eq!(parsed.clean_title, "step2 review");
}

#[test]
fn multiple_priority_tokens_first_wins_and_all_are_stripped() {
    let parsed = p("p1 p2 review");
    assert_eq!(parsed.priority, Some(TaskPriority::P1));
    assert_eq!(parsed.clean_title, "review");

    let parsed = p("p3 p1 review");
    assert_eq!(parsed.priority, Some(TaskPriority::P3));
    assert_eq!(parsed.clean_title, "review");
}

#[test]
fn tokens_combine_with_lists_priority_and_dates() {
    let parsed = p("#工作 p1 明天3点 写周报");
    assert_eq!(parsed.clean_title, "写周报");
    assert_eq!(parsed.list_id.as_deref(), Some("work"));
    assert_eq!(parsed.priority, Some(TaskPriority::P1));
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-26"));
    assert_eq!(parsed.due_time.as_deref(), Some("15:00"));

    let parsed = p("p2 #Study read chapter #工作 later");
    assert_eq!(parsed.list_id.as_deref(), Some("study"));
    assert_eq!(parsed.clean_title, "read chapter later");
}

#[test]
fn tokens_do_not_trigger_inside_words_or_emails() {
    let parsed = p("check #工作#Study at 3pm");
    assert_eq!(parsed.list_id.as_deref(), Some("work"));
    assert_eq!(parsed.due_time.as_deref(), Some("15:00"));
    assert_eq!(parsed.clean_title, "check");

    let parsed = p("p1/p2 split");
    assert_eq!(parsed.priority, Some(TaskPriority::P1));
    assert_eq!(parsed.clean_title, "/ split");
}
