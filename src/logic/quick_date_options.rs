//! Quick due-date presets (from `quick-date-options.ts`).

use crate::logic::date_key::{add_days, weekday_of_date_key};
use crate::logic::i18n::Locale;
use crate::logic::week_start::WeekStart;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuickDateOption {
    pub label: String,
    pub value: String,
}

fn quick_date_label(locale: Locale, index: usize) -> &'static str {
    const ZH: [&str; 4] = ["今天", "明天", "后天", "本周末"];
    const EN: [&str; 4] = ["Today", "Tomorrow", "In 2 days", "Weekend"];
    match locale {
        Locale::Zh => ZH[index],
        Locale::En => EN[index],
    }
}

fn next_week_label(locale: Locale, week_start: WeekStart) -> &'static str {
    match (locale, week_start) {
        (Locale::Zh, WeekStart::Sunday) => "下周日",
        (Locale::Zh, WeekStart::Monday) => "下周一",
        (Locale::Zh, WeekStart::Saturday) => "下周六",
        (Locale::En, WeekStart::Sunday) => "Next Sun",
        (Locale::En, WeekStart::Monday) => "Next Mon",
        (Locale::En, WeekStart::Saturday) => "Next Sat",
    }
}

fn weekend_key(today: &str, week_start: WeekStart) -> String {
    let weekday = weekday_of_date_key(today).expect("valid date key") as i32;
    let target_weekday = if week_start == WeekStart::Sunday {
        6
    } else {
        0
    };
    let days_until = (target_weekday - weekday).rem_euclid(7);
    add_days(today, days_until as i64)
}

fn next_week_start_key(today: &str, week_start: WeekStart) -> String {
    let weekday = weekday_of_date_key(today).expect("valid date key") as i32;
    let raw = (week_start.value() as i32 - weekday).rem_euclid(7);
    let days_until = if raw == 0 { 7 } else { raw };
    add_days(today, days_until as i64)
}

pub fn get_quick_date_options(
    today: &str,
    locale: Locale,
    week_start: WeekStart,
) -> Vec<QuickDateOption> {
    vec![
        QuickDateOption {
            label: quick_date_label(locale, 0).to_string(),
            value: today.to_string(),
        },
        QuickDateOption {
            label: quick_date_label(locale, 1).to_string(),
            value: add_days(today, 1),
        },
        QuickDateOption {
            label: quick_date_label(locale, 2).to_string(),
            value: add_days(today, 2),
        },
        QuickDateOption {
            label: quick_date_label(locale, 3).to_string(),
            value: weekend_key(today, week_start),
        },
        QuickDateOption {
            label: next_week_label(locale, week_start).to_string(),
            value: next_week_start_key(today, week_start),
        },
    ]
}
