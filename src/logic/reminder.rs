//! Pure per-task due-reminder scheduling (no IO, timers, or UI types).
//!
//! Each task stores an optional lead time in minutes before its due date+time
//! (`Some(0)` = at the due time) plus the signature of the reminder that has
//! already fired. Signatures include the due date/time and lead so editing any
//! of them naturally re-arms the reminder without clearing state elsewhere.

use chrono::{Duration as ChronoDuration, Local, TimeZone};

use super::date_key::parse_date_key;
use super::i18n::Locale;
use super::time_format::normalize_time_input;
use super::workspace_data::{AppData, Task};

/// Upper bound for a custom lead time (7 days).
pub const MAX_REMINDER_LEAD_MINUTES: u32 = 7 * 24 * 60;
/// Built-in lead choices in the reminder picker (`0` = at the due time).
pub const REMINDER_PRESETS: &[u32] = &[0, 5, 15, 30, 60];
/// How long after the due instant a reminder is still worth showing when the
/// app was closed or asleep; older pending reminders are retired silently.
pub const REMINDER_GRACE_MS: i64 = 60 * 60 * 1000;
/// Poll cadence: 1 s inside the last minute before a trigger, 30 s otherwise.
pub const REMINDER_NEAR_POLL_MS: u64 = 1_000;
pub const REMINDER_FAR_POLL_MS: u64 = 30_000;
pub const REMINDER_NEAR_WINDOW_MS: i64 = 60_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DueReminder {
    pub task_id: String,
    pub title: String,
    pub due_date: String,
    pub due_time: String,
    pub lead_minutes: u32,
    pub trigger_ms: i64,
    pub due_ms: i64,
}

pub fn clamp_reminder_lead_minutes(minutes: u32) -> u32 {
    minutes.min(MAX_REMINDER_LEAD_MINUTES)
}

/// Parses a custom "minutes before" value; `0` belongs to the at-time preset.
pub fn parse_custom_reminder_minutes(input: &str) -> Option<u32> {
    let trimmed = input.trim();
    if trimmed.is_empty() || !trimmed.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let value: u32 = trimmed.parse().ok()?;
    (1..=MAX_REMINDER_LEAD_MINUTES)
        .contains(&value)
        .then_some(value)
}

/// Keeps only ASCII digits in the custom-minutes field (max 5 digits = 99999).
pub fn filter_reminder_minutes_input(input: &str) -> String {
    input
        .chars()
        .filter(|ch| ch.is_ascii_digit())
        .take(5)
        .collect()
}

/// Local timestamp for a `YYYY-MM-DD` + `HH:MM` pair. Handles DST gaps by
/// shifting forward one hour and ambiguous times by taking the earlier instant.
pub fn due_datetime_ms(due_date: &str, due_time: &str) -> Option<i64> {
    let date = parse_date_key(due_date.trim())?;
    let normalized = normalize_time_input(due_time.trim())?;
    let (hour, minute) = normalized.split_once(':')?;
    let hour: u32 = hour.parse().ok()?;
    let minute: u32 = minute.parse().ok()?;
    let naive = date.and_hms_opt(hour, minute, 0)?;
    match Local.from_local_datetime(&naive) {
        chrono::LocalResult::Single(datetime) => Some(datetime.timestamp_millis()),
        chrono::LocalResult::Ambiguous(earliest, _) => Some(earliest.timestamp_millis()),
        chrono::LocalResult::None => {
            let shifted = naive.checked_add_signed(ChronoDuration::hours(1))?;
            Local
                .from_local_datetime(&shifted)
                .earliest()
                .map(|datetime| datetime.timestamp_millis())
        }
    }
}

pub fn reminder_trigger_ms(due_date: &str, due_time: &str, lead_minutes: u32) -> Option<i64> {
    let due_ms = due_datetime_ms(due_date, due_time)?;
    let lead = i64::from(clamp_reminder_lead_minutes(lead_minutes));
    Some(due_ms - lead * 60_000)
}

pub fn reminder_signature(due_date: &str, due_time: &str, lead_minutes: u32) -> String {
    format!("{due_date}|{due_time}|{lead_minutes}")
}

fn task_due_parts(task: &Task) -> Option<(&str, &str)> {
    let due_date = task.due_date.as_deref().filter(|value| !value.is_empty())?;
    let due_time = task.due_time.as_deref().filter(|value| !value.is_empty())?;
    Some((due_date, due_time))
}

/// A reminder needs both a due date and a due time.
pub fn task_has_due_time(task: &Task) -> bool {
    task_due_parts(task).is_some()
}

pub fn task_reminder_signature(task: &Task) -> Option<String> {
    let lead = task.reminder_lead_minutes?;
    let (due_date, due_time) = task_due_parts(task)?;
    Some(reminder_signature(due_date, due_time, lead))
}

pub fn pending_reminder_trigger_ms(task: &Task) -> Option<i64> {
    if task.done {
        return None;
    }
    let lead = task.reminder_lead_minutes?;
    let (due_date, due_time) = task_due_parts(task)?;
    let signature = reminder_signature(due_date, due_time, lead);
    if task.reminder_fired_key.as_deref() == Some(signature.as_str()) {
        return None;
    }
    reminder_trigger_ms(due_date, due_time, lead)
}

/// Fires or retires every reminder whose trigger time has arrived. Each handled
/// reminder is marked with its signature so it never fires twice; reminders
/// past `REMINDER_GRACE_MS` after their due instant are retired silently.
/// Returned reminders are ordered by trigger time (then task id) for stability.
pub fn take_due_reminders(data: &mut AppData, now_ms: i64) -> (Vec<DueReminder>, bool) {
    let mut due = Vec::new();
    let mut changed = false;
    for task in &mut data.tasks {
        let Some(trigger_ms) = pending_reminder_trigger_ms(task) else {
            continue;
        };
        if now_ms < trigger_ms {
            continue;
        }
        let Some(signature) = task_reminder_signature(task) else {
            continue;
        };
        let Some(due_ms) = task_due_parts(task).and_then(|(d, t)| due_datetime_ms(d, t)) else {
            continue;
        };
        let (Some(due_date), Some(due_time), Some(lead)) = (
            task.due_date.clone(),
            task.due_time.clone(),
            task.reminder_lead_minutes,
        ) else {
            continue;
        };
        task.reminder_fired_key = Some(signature);
        changed = true;
        if now_ms <= due_ms.saturating_add(REMINDER_GRACE_MS) {
            due.push(DueReminder {
                task_id: task.id.clone(),
                title: task.title.clone(),
                due_date,
                due_time,
                lead_minutes: lead,
                trigger_ms,
                due_ms,
            });
        }
    }
    due.sort_by(|a, b| {
        a.trigger_ms
            .cmp(&b.trigger_ms)
            .then_with(|| a.task_id.cmp(&b.task_id))
    });
    (due, changed)
}

/// Milliseconds until the next reminder poll tick, or `None` when no reminder
/// is pending. One-second polling runs only inside the last minute before the
/// next trigger; otherwise a 30-second heartbeat keeps wakeups cheap.
pub fn reminder_poll_interval_ms(data: &AppData, now_ms: i64) -> Option<u64> {
    let earliest = data
        .tasks
        .iter()
        .filter_map(pending_reminder_trigger_ms)
        .min()?;
    if earliest.saturating_sub(now_ms) <= REMINDER_NEAR_WINDOW_MS {
        Some(REMINDER_NEAR_POLL_MS)
    } else {
        Some(REMINDER_FAR_POLL_MS)
    }
}

/// Picker choice for the per-task reminder dropdown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReminderChoice {
    None,
    AtDueTime,
    MinutesBefore(u32),
    Custom,
}

impl ReminderChoice {
    /// Maps a stored lead time onto its picker choice.
    pub fn for_lead(lead: Option<u32>) -> Self {
        match lead {
            None => Self::None,
            Some(0) => Self::AtDueTime,
            Some(minutes) if REMINDER_PRESETS.contains(&minutes) => Self::MinutesBefore(minutes),
            Some(_) => Self::Custom,
        }
    }
}

/// Localized rows shared by the task dialog reminder select and its keyboard rows.
pub fn reminder_select_choices(locale: Locale) -> Vec<(ReminderChoice, &'static str)> {
    let labels = match locale {
        Locale::Zh => [
            "不提醒",
            "准点",
            "提前 5 分钟",
            "提前 15 分钟",
            "提前 30 分钟",
            "提前 1 小时",
            "自定义…",
        ],
        Locale::En => [
            "No reminder",
            "At due time",
            "5 minutes before",
            "15 minutes before",
            "30 minutes before",
            "1 hour before",
            "Custom…",
        ],
    };
    [
        ReminderChoice::None,
        ReminderChoice::AtDueTime,
        ReminderChoice::MinutesBefore(5),
        ReminderChoice::MinutesBefore(15),
        ReminderChoice::MinutesBefore(30),
        ReminderChoice::MinutesBefore(60),
        ReminderChoice::Custom,
    ]
    .into_iter()
    .zip(labels)
    .collect()
}

/// Clears or clamps reminder fields that the current due values cannot honor.
pub fn sanitize_task_reminder(task: &mut Task) -> bool {
    let mut changed = false;
    let due_valid = task_due_parts(task)
        .and_then(|(date, time)| due_datetime_ms(date, time))
        .is_some();
    if let Some(lead) = task.reminder_lead_minutes {
        let clamped = clamp_reminder_lead_minutes(lead);
        if clamped != lead {
            task.reminder_lead_minutes = Some(clamped);
            changed = true;
        }
        if !due_valid {
            task.reminder_lead_minutes = None;
            changed = true;
        }
    }
    match (task.reminder_lead_minutes, task_reminder_signature(task)) {
        (None, _) => {
            if task.reminder_fired_key.take().is_some() {
                changed = true;
            }
        }
        (Some(_), Some(signature)) => {
            if task
                .reminder_fired_key
                .as_deref()
                .is_some_and(|key| key != signature)
            {
                task.reminder_fired_key = None;
                changed = true;
            }
        }
        (Some(_), None) => {}
    }
    changed
}
