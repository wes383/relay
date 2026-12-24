//! Recurrence rules and calendar calculations (from `recurrence.ts`).

mod describe;
mod presets;
mod rules;
mod schedule;

pub use describe::{describe_recurrence, is_workday_rule};
pub use presets::{
    CustomRecurrence, clamp_recurrence_interval, clamp_recurrence_occurrences, preset_for_rule,
    recurrence_freq_for_preset, rule_for_preset,
};
pub use rules::{
    RecurrenceStopInput, stop_mode_for_rule, with_recurrence_anchor, with_recurrence_stop,
};
pub use schedule::{
    NextRecurrenceOccurrence, get_next_due_date, get_next_occurrence, normalize_rule,
};

use serde::{Deserialize, Serialize};

use crate::logic::date_key::weekday_of_date_key;
use crate::logic::i18n::Locale;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RecurrenceFreq {
    #[default]
    Daily,
    Weekly,
    Monthly,
    Yearly,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RecurrenceRule {
    pub freq: RecurrenceFreq,
    pub interval: u32,
    pub weekdays: Option<Vec<u8>>,
    pub anchor_day: Option<u8>,
    pub end_date: Option<String>,
    pub max_occurrences: Option<u32>,
}

impl RecurrenceRule {
    pub fn simple(freq: RecurrenceFreq, interval: u32) -> Self {
        Self {
            freq,
            interval,
            weekdays: None,
            anchor_day: None,
            end_date: None,
            max_occurrences: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecurrenceStopMode {
    Never,
    Date,
    Count,
}

impl RecurrenceStopMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Never => "never",
            Self::Date => "date",
            Self::Count => "count",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecurrencePresetId {
    None,
    Daily,
    Workdays,
    Weekly,
    Monthly,
    Yearly,
    Custom,
}

impl RecurrencePresetId {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Daily => "daily",
            Self::Workdays => "workdays",
            Self::Weekly => "weekly",
            Self::Monthly => "monthly",
            Self::Yearly => "yearly",
            Self::Custom => "custom",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecurrenceStopOption {
    pub id: RecurrenceStopMode,
    pub label: &'static str,
}

pub fn get_recurrence_stop_options(locale: Locale) -> Vec<RecurrenceStopOption> {
    let labels = match locale {
        Locale::Zh => ["永不", "指定日期", "指定次数"],
        Locale::En => ["Never", "On date", "By count"],
    };
    [
        RecurrenceStopMode::Never,
        RecurrenceStopMode::Date,
        RecurrenceStopMode::Count,
    ]
    .into_iter()
    .zip(labels)
    .map(|(id, label)| RecurrenceStopOption { id, label })
    .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecurrencePresetOption {
    pub id: RecurrencePresetId,
    pub label: &'static str,
}

pub fn get_recurrence_preset_options(locale: Locale) -> Vec<RecurrencePresetOption> {
    let labels = match locale {
        Locale::Zh => [
            "不重复",
            "每天",
            "工作日",
            "每周",
            "每月",
            "每年",
            "自定义…",
        ],
        Locale::En => [
            "Does not repeat",
            "Daily",
            "Workdays",
            "Weekly",
            "Monthly",
            "Yearly",
            "Custom…",
        ],
    };
    [
        RecurrencePresetId::None,
        RecurrencePresetId::Daily,
        RecurrencePresetId::Workdays,
        RecurrencePresetId::Weekly,
        RecurrencePresetId::Monthly,
        RecurrencePresetId::Yearly,
        RecurrencePresetId::Custom,
    ]
    .into_iter()
    .zip(labels)
    .map(|(id, label)| RecurrencePresetOption { id, label })
    .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecurrenceUnitOption {
    pub id: RecurrenceFreq,
    pub label: &'static str,
}

pub fn get_recurrence_units(locale: Locale) -> Vec<RecurrenceUnitOption> {
    let labels = match locale {
        Locale::Zh => ["天", "周", "月", "年"],
        Locale::En => ["Days", "Weeks", "Months", "Years"],
    };
    [
        RecurrenceFreq::Daily,
        RecurrenceFreq::Weekly,
        RecurrenceFreq::Monthly,
        RecurrenceFreq::Yearly,
    ]
    .into_iter()
    .zip(labels)
    .map(|(id, label)| RecurrenceUnitOption { id, label })
    .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeekdayPickerOption {
    pub value: u8,
    pub label: &'static str,
    pub short_label: &'static str,
}

pub fn get_weekday_picker_options(locale: Locale) -> Vec<WeekdayPickerOption> {
    let labels: [(&str, &str); 7] = match locale {
        Locale::Zh => [
            ("周一", "一"),
            ("周二", "二"),
            ("周三", "三"),
            ("周四", "四"),
            ("周五", "五"),
            ("周六", "六"),
            ("周日", "日"),
        ],
        Locale::En => [
            ("Monday", "M"),
            ("Tuesday", "T"),
            ("Wednesday", "W"),
            ("Thursday", "T"),
            ("Friday", "F"),
            ("Saturday", "S"),
            ("Sunday", "S"),
        ],
    };
    [1u8, 2, 3, 4, 5, 6, 0]
        .into_iter()
        .zip(labels)
        .map(|(value, (label, short_label))| WeekdayPickerOption {
            value,
            label,
            short_label,
        })
        .collect()
}

pub const MAX_RECURRENCE_INTERVAL: u32 = 999;
pub const MAX_RECURRENCE_OCCURRENCES: u32 = 999;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecurrenceError {
    InvalidDate,
    InvalidWeekday,
    InvalidRule,
    InvalidInterval,
    InvalidAnchorDay,
    InvalidEndDate,
    InvalidOccurrences,
    MissingEndDate,
    MissingOccurrences,
    UnableToCompute,
}

impl std::fmt::Display for RecurrenceError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = match self {
            Self::InvalidDate => "无效的日期",
            Self::InvalidWeekday => "无效的星期设置",
            Self::InvalidRule => "无效的重复规则",
            Self::InvalidInterval => "重复间隔必须是 1 到 999 之间的整数",
            Self::InvalidAnchorDay => "无效的日期锚点",
            Self::InvalidEndDate => "无效的结束日期",
            Self::InvalidOccurrences => "重复次数必须是 1 到 999 之间的整数",
            Self::MissingEndDate => "请选择结束日期",
            Self::MissingOccurrences => "请输入重复次数",
            Self::UnableToCompute => "无法计算下一次日期",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for RecurrenceError {}

/// Validate and deduplicate weekday numbers (0 = Sunday … 6 = Saturday).
pub fn normalize_weekdays(weekdays: &[u8]) -> Result<Vec<u8>, RecurrenceError> {
    if weekdays.iter().any(|day| *day > 6) {
        return Err(RecurrenceError::InvalidWeekday);
    }
    let mut unique: Vec<u8> = weekdays.to_vec();
    unique.sort_unstable();
    unique.dedup();
    Ok(unique)
}

pub fn get_weekday_of_date_key(date_key: &str) -> Result<u8, RecurrenceError> {
    weekday_of_date_key(date_key).ok_or(RecurrenceError::InvalidDate)
}

/// Toggle a weekday in a multi-select; keeps at least one day selected.
pub fn toggle_weekday_selection(weekdays: &[u8], weekday: u8) -> Result<Vec<u8>, RecurrenceError> {
    if weekday > 6 {
        return Err(RecurrenceError::InvalidWeekday);
    }
    let mut selected = normalize_weekdays(weekdays)?;
    if let Some(index) = selected.iter().position(|day| *day == weekday) {
        if selected.len() == 1 {
            return Ok(selected);
        }
        selected.remove(index);
    } else {
        selected.push(weekday);
        selected.sort_unstable();
    }
    Ok(selected)
}
