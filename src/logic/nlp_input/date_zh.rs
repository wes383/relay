//! Chinese relative/calendar date expressions.

use chrono::{Datelike, NaiveDate};

use super::date_common::{
    add_days, end_of_month, first_of_month_after, next_week_start, next_weekday_on_or_after,
    weekday_in_current_week, weekday_in_next_week, weekend_date,
};
use super::date_zh_abs::match_abs;
use super::scan::{skip_spaces, starts_with_ci};
use super::types::{DateMatch, DayPeriod, Env};

mod duration;

use self::duration::match_duration;

struct Base {
    end: usize,
    date: NaiveDate,
    period: Option<DayPeriod>,
    time_hint: Option<u32>,
}

impl Base {
    fn plain(end: usize, date: NaiveDate) -> Self {
        Self {
            end,
            date,
            period: None,
            time_hint: None,
        }
    }
}

/// Match a Chinese date with optional preposition and suffix (`在`, `前`, `开始`...).
pub(crate) fn match_at(chars: &[char], pos: usize, env: &Env) -> Option<DateMatch> {
    let mut core = None;
    if matches!(
        chars.get(pos),
        Some('从' | '自' | '在' | '于' | '到' | '至')
    ) {
        let after = skip_spaces(chars, pos + 1);
        core = match_core(chars, after, env);
    }
    let mut matched = core.or_else(|| match_core(chars, pos, env))?;
    for suffix in ["之前", "以前", "开始", "前", "起", "内"] {
        if starts_with_ci(chars, matched.end, suffix) {
            matched.end += suffix.chars().count();
            break;
        }
    }
    Some(matched)
}

/// Match a Chinese date core (no preposition/suffix wrapper).
pub(crate) fn match_core(chars: &[char], pos: usize, env: &Env) -> Option<DateMatch> {
    let base = match_base(chars, pos, env)?;
    let mut end = base.end;
    let mut period = base.period;
    let mut time_hint = base.time_hint;
    if let Some((period_end, suffix_period, hint)) = match_period(chars, end) {
        end = period_end;
        period = Some(suffix_period);
        time_hint = hint;
        if matches!(suffix_period, DayPeriod::Noon) {
            time_hint = Some(12 * 60);
        }
    }
    Some(DateMatch {
        end,
        date: base.date,
        period,
        time_hint,
    })
}

fn match_base(chars: &[char], pos: usize, env: &Env) -> Option<Base> {
    if let Some((end, date)) = match_abs(chars, pos, env) {
        return Some(Base::plain(end, date));
    }
    if let Some(base) = match_day_word(chars, pos, env) {
        return Some(base);
    }
    if let Some(base) = match_weekend(chars, pos, env) {
        return Some(base);
    }
    if let Some(base) = match_month_end(chars, pos, env) {
        return Some(base);
    }
    if let Some(base) = match_weekday(chars, pos, env) {
        return Some(base);
    }
    match_duration(chars, pos, env)
}

fn match_day_word(chars: &[char], pos: usize, env: &Env) -> Option<Base> {
    let words: &[(&str, i64, Option<DayPeriod>)] = &[
        ("大后天", 3, None),
        ("后天", 2, None),
        ("明天", 1, None),
        ("明日", 1, None),
        ("今天", 0, None),
        ("今日", 0, None),
        ("明晚", 1, Some(DayPeriod::Evening)),
        ("今晚", 0, Some(DayPeriod::Evening)),
        ("今夜", 0, Some(DayPeriod::Evening)),
        ("明早", 1, Some(DayPeriod::Morning)),
        ("明晨", 1, Some(DayPeriod::Morning)),
        ("今早", 0, Some(DayPeriod::Morning)),
    ];
    for (word, offset, period) in words {
        if starts_with_ci(chars, pos, word) {
            let date = add_days(env.today, *offset)?;
            let end = pos + word.chars().count();
            return Some(Base {
                end,
                date,
                period: *period,
                time_hint: None,
            });
        }
    }
    None
}

fn match_weekend(chars: &[char], pos: usize, env: &Env) -> Option<Base> {
    let (extra_days, len) = if starts_with_ci(chars, pos, "下周末") {
        (7, 3)
    } else if starts_with_ci(chars, pos, "本周末") || starts_with_ci(chars, pos, "这周末") {
        (0, 3)
    } else if starts_with_ci(chars, pos, "周末") {
        (0, 2)
    } else {
        return None;
    };
    let date = add_days(weekend_date(env.today, env.week_start), extra_days)?;
    Some(Base::plain(pos + len, date))
}

fn match_month_end(chars: &[char], pos: usize, env: &Env) -> Option<Base> {
    let (months, len) = if starts_with_ci(chars, pos, "下个月底") {
        (1, 4)
    } else if starts_with_ci(chars, pos, "下月底") {
        (1, 3)
    } else if starts_with_ci(chars, pos, "本月底")
        || starts_with_ci(chars, pos, "这个月底")
        || starts_with_ci(chars, pos, "月底")
    {
        (
            0,
            if starts_with_ci(chars, pos, "这个月底") {
                4
            } else if starts_with_ci(chars, pos, "本月底") || starts_with_ci(chars, pos, "下月底")
            {
                3
            } else {
                2
            },
        )
    } else if starts_with_ci(chars, pos, "下个月") {
        if starts_number_or_end(chars, pos + 3) {
            return None;
        }
        let next = first_of_month_after(env.today, 1);
        return Some(Base::plain(pos + 3, next));
    } else if starts_with_ci(chars, pos, "下月") {
        if starts_number_or_end(chars, pos + 2) {
            return None;
        }
        let next = first_of_month_after(env.today, 1);
        return Some(Base::plain(pos + 2, next));
    } else {
        return None;
    };
    let target = first_of_month_after(env.today, months);
    Some(Base::plain(
        pos + len,
        end_of_month(target.year(), target.month()),
    ))
}

fn starts_number_or_end(chars: &[char], pos: usize) -> bool {
    let Some(&ch) = chars.get(pos) else {
        return false;
    };
    ch.is_ascii_digit() || super::numbers::cn_digit(ch).is_some() || ch == '底'
}

fn weekday_char(ch: char) -> Option<u8> {
    match ch {
        '一' => Some(1),
        '二' => Some(2),
        '三' => Some(3),
        '四' => Some(4),
        '五' => Some(5),
        '六' => Some(6),
        '日' | '天' => Some(0),
        _ => None,
    }
}

fn match_weekday(chars: &[char], pos: usize, env: &Env) -> Option<Base> {
    let quals: &[(&str, u8)] = &[("下下", 2), ("下", 1), ("本", 0), ("这", 0), ("", 0)];
    let units = ["星期", "礼拜", "周"];
    for (qual, weeks) in quals {
        if !starts_with_ci(chars, pos, qual) {
            continue;
        }
        let after_qual = pos + qual.chars().count();
        for unit in units {
            if !starts_with_ci(chars, after_qual, unit) {
                continue;
            }
            let after_unit = after_qual + unit.chars().count();
            let mut day_pos = after_unit;
            if chars.get(day_pos) == Some(&'的') {
                day_pos += 1;
            }
            if let Some(len) = ["星期", "礼拜", "周"].into_iter().find_map(|unit| {
                starts_with_ci(chars, day_pos, unit).then_some(unit.chars().count())
            }) {
                day_pos += len;
            }
            let Some(&ch) = chars.get(day_pos) else {
                continue;
            };
            let Some(target) = weekday_char(ch) else {
                continue;
            };
            let end = day_pos + 1;
            if qual.is_empty() {
                return Some(Base::plain(
                    end,
                    next_weekday_on_or_after(env.today, target),
                ));
            }
            if *weeks == 0 {
                return Some(Base::plain(
                    end,
                    weekday_in_current_week(env.today, env.week_start, target),
                ));
            }
            let mut date = weekday_in_next_week(env.today, env.week_start, target);
            if *weeks == 2 {
                date = add_days(date, 7)?;
            }
            return Some(Base::plain(end, date));
        }
    }
    for prefix in ["下星期", "下礼拜", "下周"] {
        if starts_with_ci(chars, pos, prefix) {
            return Some(Base::plain(
                pos + prefix.chars().count(),
                next_week_start(env.today, env.week_start),
            ));
        }
    }
    None
}
fn match_period(chars: &[char], pos: usize) -> Option<(usize, DayPeriod, Option<u32>)> {
    let options: &[(&str, DayPeriod, Option<u32>)] = &[
        ("早上", DayPeriod::Morning, None),
        ("早晨", DayPeriod::Morning, None),
        ("上午", DayPeriod::Morning, None),
        ("中午", DayPeriod::Noon, Some(12 * 60)),
        ("下午", DayPeriod::Afternoon, None),
        ("傍晚", DayPeriod::Evening, None),
        ("晚上", DayPeriod::Evening, None),
        ("凌晨", DayPeriod::Morning, None),
        ("夜里", DayPeriod::Evening, None),
        ("夜间", DayPeriod::Evening, None),
    ];
    for (word, period, hint) in options {
        if starts_with_ci(chars, pos, word) {
            return Some((pos + word.chars().count(), *period, *hint));
        }
    }
    None
}
