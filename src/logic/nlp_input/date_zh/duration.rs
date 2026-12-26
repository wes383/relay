//! Chinese relative durations (`3天后`, `2周内`, `1个月后`).

use super::super::date_common::{add_days, add_months_clamped};
use super::super::numbers::parse_number;
use super::super::scan::{digit_boundary_before, starts_with_ci};
use super::super::types::Env;
use super::Base;
pub(super) fn match_duration(chars: &[char], pos: usize, env: &Env) -> Option<Base> {
    if !digit_boundary_before(chars, pos) {
        return None;
    }
    let (amount, after_n) = parse_number(chars, pos)?;
    if amount == 0 || amount > 999 {
        return None;
    }
    let mut index = after_n;
    let mut has_ge = false;
    if chars.get(index) == Some(&'个') && matches!(chars.get(index + 1), Some('星' | '礼')) {
        index += 1;
        has_ge = true;
    }
    let _ = has_ge;
    let (unit_days, unit_months, unit_len) =
        if starts_with_ci(chars, index, "星期") || starts_with_ci(chars, index, "礼拜") {
            (Some(7), None, 2usize)
        } else if starts_with_ci(chars, index, "周") {
            (Some(7), None, 1)
        } else if starts_with_ci(chars, index, "天") || starts_with_ci(chars, index, "日") {
            (Some(1), None, 1)
        } else if starts_with_ci(chars, index, "个月") {
            (None, Some(1), 2)
        } else if starts_with_ci(chars, index, "年") {
            (None, Some(12), 1)
        } else {
            return None;
        };
    let mut suffix_end = index + unit_len;
    let suffix = ["之后", "以后", "后", "内"]
        .into_iter()
        .find(|suffix| starts_with_ci(chars, suffix_end, suffix));
    suffix_end += suffix?.chars().count();
    let i64_amount = i64::from(amount);
    let date = if let Some(days) = unit_days {
        add_days(env.today, i64_amount * days)?
    } else {
        add_months_clamped(env.today, i64_amount * unit_months?)
    };
    Some(Base::plain(suffix_end, date))
}
