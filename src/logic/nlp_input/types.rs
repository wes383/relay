//! Public data contract for the offline natural-language task input parser.

use chrono::NaiveDate;

use crate::logic::recurrence::RecurrenceRule;
use crate::logic::week_start::WeekStart;
use crate::logic::workspace_data::{ListMeta, TaskPriority};

/// Ambient values the parser needs besides the raw input text.
#[derive(Debug, Clone, Copy)]
pub struct ParseContext<'a> {
    pub today: &'a str,
    pub now_minutes: u32,
    pub week_start: WeekStart,
    pub lists: &'a [ListMeta],
}

/// Which part of an input was recognized and consumed from the title.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParsedSpanKind {
    Date,
    Time,
    Recurrence,
    StopDate,
    StopCount,
    Priority,
    List,
}

/// A byte range in the original input consumed by the parser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedSpan {
    pub start: usize,
    pub end: usize,
    pub kind: ParsedSpanKind,
}

/// Parsed fields for a new task. Unrecognized text stays in `clean_title`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ParsedTaskInput {
    pub clean_title: String,
    pub due_date: Option<String>,
    pub due_time: Option<String>,
    pub priority: Option<TaskPriority>,
    pub list_id: Option<String>,
    pub recurrence: Option<RecurrenceRule>,
    pub spans: Vec<ParsedSpan>,
}

impl ParsedTaskInput {
    /// True when the parser recognized at least one field or token.
    pub fn has_recognition(&self) -> bool {
        self.due_date.is_some()
            || self.due_time.is_some()
            || self.priority.is_some()
            || self.list_id.is_some()
            || self.recurrence.is_some()
            || !self.spans.is_empty()
    }
}

/// Internal char-indexed span used while scanning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CharSpan {
    pub start: usize,
    pub end: usize,
}

impl CharSpan {
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }
}

/// Resolved local date/time context shared by the matchers.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Env {
    pub today: NaiveDate,
    pub now_minutes: u32,
    pub week_start: WeekStart,
}

/// Day-part implied by a date phrase ("tomorrow morning", "明晚").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DayPeriod {
    Morning,
    Afternoon,
    Evening,
    Noon,
}

/// A matched date expression with its optional implied day period.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DateMatch {
    pub end: usize,
    pub date: NaiveDate,
    pub period: Option<DayPeriod>,
    pub time_hint: Option<u32>,
}

/// A matched clock time in local minutes since midnight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TimeMatch {
    pub end: usize,
    pub minutes: u32,
}

/// Raw recurrence shape before it is anchored to a concrete due date.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RecurrenceSpec {
    Daily {
        interval: u32,
    },
    Weekly {
        interval: u32,
        weekdays: Vec<u8>,
    },
    Monthly {
        interval: u32,
        day: Option<u32>,
    },
    Yearly {
        interval: u32,
        month: Option<u32>,
        day: Option<u32>,
    },
}
