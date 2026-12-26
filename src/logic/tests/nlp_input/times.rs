//! Clock times, day periods, relative hours, and time-only dates.

use super::common::*;
use crate::logic::week_start::WeekStart;

#[test]
fn zh_clock_without_period_uses_literal_24h_hours() {
    assert_date_time("1点开会", "开会", "2026-12-26", "01:00");
    assert_date_time("3点开会", "开会", "2026-12-26", "03:00");
    assert_date_time("4点开会", "开会", "2026-12-26", "04:00");
    assert_date_time("6点开会", "开会", "2026-12-26", "06:00");
    assert_date_time("7点开会", "开会", "2026-12-26", "07:00");
    assert_date_time("11点开会", "开会", "2026-12-25", "11:00");
    assert_date_time("12点开会", "开会", "2026-12-25", "12:00");
    assert_date_time("13点开会", "开会", "2026-12-25", "13:00");
    assert_date_time("23点开会", "开会", "2026-12-25", "23:00");
    assert_date_time("0点开会", "开会", "2026-12-26", "00:00");
    assert_date_time("15:30开会", "开会", "2026-12-25", "15:30");
    assert_date_time("3:30开会", "开会", "2026-12-26", "03:30");
    assert_date_time("09：05开会", "开会", "2026-12-26", "09:05");
}

#[test]
fn zh_clock_with_day_periods_and_minutes() {
    assert_date_time("早上8点开会", "开会", "2026-12-26", "08:00");
    assert_date_time("上午9点半开会", "开会", "2026-12-26", "09:30");
    assert_date_time("中午12点开会", "开会", "2026-12-25", "12:00");
    assert_date_time("中午1点开会", "开会", "2026-12-25", "13:00");
    assert_date_time("中午11点开会", "开会", "2026-12-25", "11:00");
    assert_date_time("下午3点开会", "开会", "2026-12-25", "15:00");
    assert_date_time("下午3点半开会", "开会", "2026-12-25", "15:30");
    assert_date_time("下午3点15分开会", "开会", "2026-12-25", "15:15");
    assert_date_time("下午3点一刻开会", "开会", "2026-12-25", "15:15");
    assert_date_time("下午3点三刻开会", "开会", "2026-12-25", "15:45");
    assert_date_time("下午3:30开会", "开会", "2026-12-25", "15:30");
    assert_date_time("傍晚6点开会", "开会", "2026-12-25", "18:00");
    assert_date_time("晚上8点开会", "开会", "2026-12-25", "20:00");
    assert_date_time("晚上12点开会", "开会", "2026-12-26", "00:00");
    assert_date_time("凌晨12点开会", "开会", "2026-12-26", "00:00");
    assert_date_time("凌晨2点开会", "开会", "2026-12-26", "02:00");
    assert_date_time("凌晨2:15开会", "开会", "2026-12-26", "02:15");
    assert_date_time("下午3点20分开会", "开会", "2026-12-25", "15:20");
    assert_date_time("三点半开会", "开会", "2026-12-26", "03:30");
    assert_date_time("下午三点开会", "开会", "2026-12-25", "15:00");
    assert_date_time("晚上八点二十开会", "开会", "2026-12-25", "20:20");
    assert_date_time("下午3点钟开会", "开会", "2026-12-25", "15:00");
    assert_date_time("下午3点整开会", "开会", "2026-12-25", "15:00");
}

#[test]
fn zh_named_noon_and_midnight() {
    assert_date_time("中午开会", "开会", "2026-12-25", "12:00");
    assert_date_time("正午开会", "开会", "2026-12-25", "12:00");
    assert_date_time("午夜开会", "开会", "2026-12-26", "00:00");
    assert_date_time("半夜开会", "开会", "2026-12-26", "00:00");
    assert_date_time("中午12点开会", "开会", "2026-12-25", "12:00");
    assert_date_time("午夜12点开会", "开会", "2026-12-26", "00:00");
    assert_date_time("下午5点前交报告", "交报告", "2026-12-25", "17:00");
    assert_date_time("5点之前交报告", "交报告", "2026-12-26", "05:00");
}

#[test]
fn zh_dates_with_times_and_tonight_defaults() {
    assert_date_time("明天下午3点交报告", "交报告", "2026-12-26", "15:00");
    assert_date_time("明天早上8点交报告", "交报告", "2026-12-26", "08:00");
    assert_date_time("明早8点交报告", "交报告", "2026-12-26", "08:00");
    assert_date_time("明晚8点交报告", "交报告", "2026-12-26", "20:00");
    assert_date_time("今晚8点交报告", "交报告", "2026-12-25", "20:00");
    assert_date_time("今夜8点交报告", "交报告", "2026-12-25", "20:00");
    assert_date_time("明天中午交报告", "交报告", "2026-12-26", "12:00");
    assert_date_time("明天15:30交报告", "交报告", "2026-12-26", "15:30");
    assert_date_time("周三下午3点开会", "开会", "2026-12-30", "15:00");
    assert_date_time("周五下午3点开会", "开会", "2026-12-25", "15:00");
    assert_date_time("下周一上午9点半开会", "开会", "2026-12-28", "09:30");
    assert_date_time("12月31日晚上8点跨年", "跨年", "2026-12-31", "20:00");
    assert_date_time("3天后8点交报告", "交报告", "2026-12-28", "08:00");
    assert_date_time("明天3点到5点开会", "开会", "2026-12-26", "03:00");
    assert_date_time("明天15:00开会", "开会", "2026-12-26", "15:00");
}

#[test]
fn time_only_picks_today_or_tomorrow() {
    assert_date_time("3点开会", "开会", "2026-12-26", "03:00");
    assert_date_time("9点开会", "开会", "2026-12-26", "09:00");
    assert_date_time("10点开会", "开会", "2026-12-25", "10:00");
    assert_date_time("09:59开会", "开会", "2026-12-26", "09:59");
    assert_date_time("10:01开会", "开会", "2026-12-25", "10:01");
    assert_date("tomorrow", "tomorrow", "2026-12-26");
}

#[test]
fn en_clock_times() {
    assert_date_time("call mom at 5pm", "call mom", "2026-12-25", "17:00");
    assert_date_time("call mom 5pm", "call mom", "2026-12-25", "17:00");
    assert_date_time("call mom 5 pm", "call mom", "2026-12-25", "17:00");
    assert_date_time("call mom 5:30pm", "call mom", "2026-12-25", "17:30");
    assert_date_time("call mom 5:30 pm", "call mom", "2026-12-25", "17:30");
    assert_date_time("call mom at 5:30 pm", "call mom", "2026-12-25", "17:30");
    assert_date_time("call mom 5 am", "call mom", "2026-12-26", "05:00");
    assert_date_time("call mom 12am", "call mom", "2026-12-26", "00:00");
    assert_date_time("call mom 12pm", "call mom", "2026-12-25", "12:00");
    assert_date_time("call mom at 17:30", "call mom", "2026-12-25", "17:30");
    assert_date_time("call mom at 9", "call mom", "2026-12-26", "09:00");
    assert_date_time("call mom by 5pm", "call mom", "2026-12-25", "17:00");
    assert_date_time("call mom before 5pm", "call mom", "2026-12-25", "17:00");
    assert_date_time("call mom at noon", "call mom", "2026-12-25", "12:00");
    assert_date_time("call mom noon", "call mom", "2026-12-25", "12:00");
    assert_date_time("call mom at midnight", "call mom", "2026-12-26", "00:00");
    assert_date_time("call mom 5 o'clock", "call mom", "2026-12-26", "05:00");
    assert_date_time("call mom 5 o'clock pm", "call mom", "2026-12-25", "17:00");
    assert_date_time("call mom 9 a.m.", "call mom", "2026-12-26", "09:00");
}

#[test]
fn en_day_part_without_clock_sets_no_time() {
    let r = p("call mom tomorrow morning");
    assert_eq!(r.clean_title, "call mom");
    assert_eq!(r.due_date.as_deref(), Some("2026-12-26"));
    assert_eq!(r.due_time, None);
}

#[test]
fn en_time_ranges_and_date_combination() {
    assert_date_time("meeting 3-5pm", "meeting", "2026-12-25", "15:00");
    assert_date_time("meeting 3 to 5pm", "meeting", "2026-12-25", "15:00");
    assert_date_time("meeting 3pm-5pm", "meeting", "2026-12-25", "15:00");
    assert_date_time("meeting 3pm to 5pm", "meeting", "2026-12-25", "15:00");
    assert_date_time("meeting 3:00-4:30pm", "meeting", "2026-12-25", "15:00");
    assert_date_time("meeting tomorrow at 3pm", "meeting", "2026-12-26", "15:00");
    assert_date_time("meeting Friday at 10am", "meeting", "2026-12-25", "10:00");
    assert_date_time(
        "meeting next Monday 2:30pm",
        "meeting",
        "2026-12-28",
        "14:30",
    );
    assert_date_time("meeting tomorrow 4pm", "meeting", "2026-12-26", "16:00");
}

#[test]
fn relative_hours_and_minutes() {
    assert_date_time("2小时后交报告", "交报告", "2026-12-25", "12:00");
    assert_date_time("两个小时后交报告", "交报告", "2026-12-25", "12:00");
    assert_date_time("1小时后交报告", "交报告", "2026-12-25", "11:00");
    assert_date_time("半小时后交报告", "交报告", "2026-12-25", "10:30");
    assert_date_time("30分钟后交报告", "交报告", "2026-12-25", "10:30");
    assert_date_time("in 2 hours call mom", "call mom", "2026-12-25", "12:00");
    assert_date_time("in an hour call mom", "call mom", "2026-12-25", "11:00");
    assert_date_time(
        "in half an hour call mom",
        "call mom",
        "2026-12-25",
        "10:30",
    );
    assert_date_time("in 30 minutes call mom", "call mom", "2026-12-25", "10:30");
    assert_date_time(
        "2 hours from now call mom",
        "call mom",
        "2026-12-25",
        "12:00",
    );
}

#[test]
fn relative_durations_and_time_roll_over_midnight() {
    let r = p_at("3小时后交报告", "2026-12-25", 23 * 60, WeekStart::Monday);
    assert_eq!(r.due_date.as_deref(), Some("2026-12-26"));
    assert_eq!(r.due_time.as_deref(), Some("02:00"));
    let r = p_at("10pm交报告", TODAY, 23 * 60, WeekStart::Monday);
    assert_eq!(r.due_date.as_deref(), Some("2026-12-26"));
    assert_eq!(r.due_time.as_deref(), Some("22:00"));
}

#[test]
fn time_negative_cases() {
    assert_title("整理8小时的会议记录", "整理8小时的会议记录");
    assert_title("30分钟运动", "30分钟运动");
    assert_title("早点点心", "早点点心");
    assert_title("24点开会", "24点开会");
    assert_title("下午25点开会", "下午25点开会");
    assert_title("下午3点70分开会", "下午3点70分开会");
    assert_title("call 12345", "call 12345");
    assert_title("at 25", "at 25");
    assert_title("12:3x", "12:3x");
}
