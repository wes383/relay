//! Recurrence rule descriptions.

use crate::logic::date_format::{DateFieldOrder, DateMonthStyle, format_full_date};
use crate::logic::i18n::Locale;
use crate::logic::recurrence::schedule::normalize_rule;
use crate::logic::recurrence::{RecurrenceFreq, RecurrenceRule, get_weekday_picker_options};

const WEEKDAY_DESCRIPTION_LABELS_EN: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

pub fn is_workday_rule(rule: Option<&RecurrenceRule>) -> bool {
    let Some(rule) = rule else {
        return false;
    };
    let normalized = normalize_rule(rule).expect("valid recurrence rule");
    normalized.freq == RecurrenceFreq::Weekly
        && normalized.interval == 1
        && normalized.weekdays.as_deref() == Some(&[1, 2, 3, 4, 5][..])
}

pub fn describe_recurrence(
    rule: Option<&RecurrenceRule>,
    locale: Locale,
    date_order: Option<DateFieldOrder>,
) -> String {
    let format_end_date = |value: &str| match date_order {
        Some(order) => format_full_date(value, locale, order, DateMonthStyle::Short),
        None => value.to_string(),
    };

    if locale == Locale::En {
        let Some(rule) = rule else {
            return "Does not repeat".to_string();
        };
        let normalized = normalize_rule(rule).expect("valid recurrence rule");
        let description = match normalized.freq {
            RecurrenceFreq::Daily => {
                if normalized.interval == 1 {
                    "Daily".to_string()
                } else {
                    format!("Every {} days", normalized.interval)
                }
            }
            RecurrenceFreq::Monthly => {
                if normalized.interval == 1 {
                    "Monthly".to_string()
                } else {
                    format!("Every {} months", normalized.interval)
                }
            }
            RecurrenceFreq::Yearly => {
                if normalized.interval == 1 {
                    "Yearly".to_string()
                } else {
                    format!("Every {} years", normalized.interval)
                }
            }
            RecurrenceFreq::Weekly => match normalized.weekdays.as_ref() {
                Some(weekdays) if !weekdays.is_empty() => {
                    if normalized.interval == 1 && is_workday_rule(Some(&normalized)) {
                        "Weekdays".to_string()
                    } else {
                        let weekday_label = weekdays
                            .iter()
                            .map(|value| WEEKDAY_DESCRIPTION_LABELS_EN[*value as usize])
                            .collect::<Vec<_>>()
                            .join(", ");
                        if normalized.interval == 1 {
                            format!("Every {weekday_label}")
                        } else {
                            format!("Every {} weeks on {weekday_label}", normalized.interval)
                        }
                    }
                }
                _ => {
                    if normalized.interval == 1 {
                        "Weekly".to_string()
                    } else {
                        format!("Every {} weeks", normalized.interval)
                    }
                }
            },
        };

        if let Some(end_date) = &normalized.end_date {
            return format!("{description} · until {}", format_end_date(end_date));
        }
        if let Some(count) = normalized.max_occurrences {
            let unit = if count == 1 { "time" } else { "times" };
            return format!("{description} · {count} {unit}");
        }
        return description;
    }

    let Some(rule) = rule else {
        return "不重复".to_string();
    };
    let normalized = normalize_rule(rule).expect("valid recurrence rule");
    let description = match normalized.freq {
        RecurrenceFreq::Daily => {
            if normalized.interval == 1 {
                "每天".to_string()
            } else {
                format!("每 {} 天", normalized.interval)
            }
        }
        RecurrenceFreq::Monthly => {
            if normalized.interval == 1 {
                "每月".to_string()
            } else {
                format!("每 {} 个月", normalized.interval)
            }
        }
        RecurrenceFreq::Yearly => {
            if normalized.interval == 1 {
                "每年".to_string()
            } else {
                format!("每 {} 年", normalized.interval)
            }
        }
        RecurrenceFreq::Weekly => match normalized.weekdays.as_ref() {
            Some(weekdays) if !weekdays.is_empty() => {
                if normalized.interval == 1 && is_workday_rule(Some(&normalized)) {
                    "工作日".to_string()
                } else {
                    let weekday_label = get_weekday_picker_options(Locale::Zh)
                        .into_iter()
                        .filter(|option| weekdays.contains(&option.value))
                        .map(|option| option.label)
                        .collect::<Vec<_>>()
                        .join("、");
                    if normalized.interval == 1 {
                        format!("每{weekday_label}")
                    } else {
                        format!("每 {} 周的{weekday_label}", normalized.interval)
                    }
                }
            }
            _ => {
                if normalized.interval == 1 {
                    "每周".to_string()
                } else {
                    format!("每 {} 周", normalized.interval)
                }
            }
        },
    };

    if let Some(end_date) = &normalized.end_date {
        return format!("{description} · 至 {}", format_end_date(end_date));
    }
    if let Some(max_occurrences) = normalized.max_occurrences {
        return format!("{description} · 共 {max_occurrences} 次");
    }
    description
}
