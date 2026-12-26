//! Shared fixtures for the NLP input parser tests.
//!
//! Default clock: Friday 2026-12-25 10:00 local, Monday week start.

use crate::logic::nlp_input::{ParseContext, ParsedTaskInput, parse_task_input};
use crate::logic::recurrence::RecurrenceFreq;
pub use crate::logic::recurrence::RecurrenceRule;
use crate::logic::week_start::WeekStart;
use crate::logic::workspace_data::{ListIconKey, ListMeta};

pub const TODAY: &str = "2026-12-25";
pub const NOW: u32 = 10 * 60;

pub struct Fixture {
    pub lists: Vec<ListMeta>,
}

impl Fixture {
    pub fn new() -> Self {
        Self {
            lists: vec![
                ListMeta {
                    id: "work".into(),
                    name: "工作".into(),
                    icon: ListIconKey::Briefcase,
                },
                ListMeta {
                    id: "study".into(),
                    name: "Study".into(),
                    icon: ListIconKey::Book,
                },
                ListMeta {
                    id: "deep".into(),
                    name: "Deep Work".into(),
                    icon: ListIconKey::Bulb,
                },
            ],
        }
    }

    pub fn parse_at(
        &self,
        input: &str,
        today: &str,
        now_minutes: u32,
        week_start: WeekStart,
    ) -> ParsedTaskInput {
        let ctx = ParseContext {
            today,
            now_minutes,
            week_start,
            lists: &self.lists,
        };
        parse_task_input(input, &ctx)
    }

    pub fn parse(&self, input: &str) -> ParsedTaskInput {
        self.parse_at(input, TODAY, NOW, WeekStart::Monday)
    }
}

pub fn p(input: &str) -> ParsedTaskInput {
    Fixture::new().parse(input)
}

pub fn p_at(input: &str, today: &str, now_minutes: u32, week_start: WeekStart) -> ParsedTaskInput {
    Fixture::new().parse_at(input, today, now_minutes, week_start)
}

pub fn assert_title(input: &str, expected: &str) {
    let parsed = p(input);
    assert_eq!(parsed.clean_title, expected, "input={input}");
}

pub fn assert_date(input: &str, expected_title: &str, date: &str) {
    let parsed = p(input);
    assert_eq!(parsed.clean_title, expected_title, "input={input}");
    assert_eq!(parsed.due_date.as_deref(), Some(date), "input={input}");
}

pub fn assert_date_time(input: &str, expected_title: &str, date: &str, time: &str) {
    let parsed = p(input);
    assert_eq!(parsed.clean_title, expected_title, "input={input}");
    assert_eq!(parsed.due_date.as_deref(), Some(date), "input={input}");
    assert_eq!(parsed.due_time.as_deref(), Some(time), "input={input}");
}

pub fn rule(freq: RecurrenceFreq, interval: u32) -> RecurrenceRule {
    RecurrenceRule::simple(freq, interval)
}

pub fn weekly(interval: u32, days: &[u8]) -> RecurrenceRule {
    let mut rule = RecurrenceRule::simple(RecurrenceFreq::Weekly, interval);
    let mut sorted = days.to_vec();
    if days.is_empty() {
        rule.weekdays = None;
    } else {
        sorted.sort_unstable();
        sorted.dedup();
        rule.weekdays = Some(sorted);
    }
    rule
}

pub fn monthly(interval: u32, anchor_day: Option<u8>) -> RecurrenceRule {
    let mut rule = RecurrenceRule::simple(RecurrenceFreq::Monthly, interval);
    rule.anchor_day = anchor_day;
    rule
}

pub fn yearly(interval: u32, anchor_day: Option<u8>) -> RecurrenceRule {
    let mut rule = RecurrenceRule::simple(RecurrenceFreq::Yearly, interval);
    rule.anchor_day = anchor_day;
    rule
}
