use super::helpers::{
    daily, monthly, monthly_anchored, weekly, with_max_occurrences, yearly, yearly_anchored,
};
use crate::logic::recurrence::{
    RecurrenceFreq, RecurrencePresetId, clamp_recurrence_interval, get_weekday_of_date_key,
    normalize_weekdays, recurrence_freq_for_preset, toggle_weekday_selection,
    with_recurrence_anchor,
};
use crate::logic::tests::recurrence::helpers::EN;

// web test: "clampRecurrenceInterval 与预设频率映射"
#[test]
fn clamps_interval_and_maps_preset_frequency() {
    assert_eq!(clamp_recurrence_interval(Some(""), 2), 2);
    assert_eq!(clamp_recurrence_interval(Some("abc"), 2), 2);
    assert_eq!(clamp_recurrence_interval(Some("0"), 2), 1);
    assert_eq!(clamp_recurrence_interval(Some("-3"), 2), 1);
    assert_eq!(clamp_recurrence_interval(Some("2.9"), 2), 2);
    assert_eq!(clamp_recurrence_interval(Some("9999"), 2), 999);
    assert_eq!(clamp_recurrence_interval(Some("inf"), 2), 2);
    assert_eq!(clamp_recurrence_interval(Some(""), 1), 1);

    assert_eq!(
        recurrence_freq_for_preset(RecurrencePresetId::Daily),
        Some(RecurrenceFreq::Daily)
    );
    assert_eq!(
        recurrence_freq_for_preset(RecurrencePresetId::Workdays),
        Some(RecurrenceFreq::Weekly)
    );
    assert_eq!(
        recurrence_freq_for_preset(RecurrencePresetId::Weekly),
        Some(RecurrenceFreq::Weekly)
    );
    assert_eq!(
        recurrence_freq_for_preset(RecurrencePresetId::Monthly),
        Some(RecurrenceFreq::Monthly)
    );
    assert_eq!(
        recurrence_freq_for_preset(RecurrencePresetId::Yearly),
        Some(RecurrenceFreq::Yearly)
    );
    assert_eq!(recurrence_freq_for_preset(RecurrencePresetId::None), None);
    assert_eq!(recurrence_freq_for_preset(RecurrencePresetId::Custom), None);
}

// web test: "星期多选工具"
#[test]
fn weekday_multi_select_helpers() {
    assert_eq!(get_weekday_of_date_key("2026-01-05").unwrap(), 1);
    assert_eq!(get_weekday_of_date_key("2026-01-10").unwrap(), 6);
    assert_eq!(get_weekday_of_date_key("2026-01-11").unwrap(), 0);
    assert!(get_weekday_of_date_key("2026-02-30").is_err());

    assert_eq!(normalize_weekdays(&[5, 1, 5, 3]).unwrap(), vec![1, 3, 5]);
    assert_eq!(normalize_weekdays(&[]).unwrap(), Vec::<u8>::new());
    assert!(normalize_weekdays(&[7]).is_err());

    assert_eq!(toggle_weekday_selection(&[1], 3).unwrap(), vec![1, 3]);
    assert_eq!(toggle_weekday_selection(&[1, 3, 5], 3).unwrap(), vec![1, 5]);
    assert_eq!(toggle_weekday_selection(&[3], 3).unwrap(), vec![3]);
    assert_eq!(toggle_weekday_selection(&[], 0).unwrap(), vec![0]);
    assert_eq!(
        toggle_weekday_selection(&[5, 1, 5], 0).unwrap(),
        vec![0, 1, 5]
    );
    assert!(toggle_weekday_selection(&[1], 7).is_err());
}

// web test: "withRecurrenceAnchor 绑定并保留月末锚点"
#[test]
fn with_anchor_binds_and_preserves_month_end_anchor() {
    assert_eq!(
        with_recurrence_anchor(None, "2026-01-31", None).unwrap(),
        None
    );
    let anchored = with_recurrence_anchor(Some(&monthly(1)), "2026-01-31", None)
        .unwrap()
        .unwrap();
    assert_eq!(anchored, monthly_anchored(31, 1));
    let yearly_anchored_rule = with_recurrence_anchor(Some(&yearly(2)), "2024-02-29", None)
        .unwrap()
        .unwrap();
    assert_eq!(yearly_anchored_rule, yearly_anchored(29, 2));
    assert_eq!(
        with_recurrence_anchor(Some(&daily(1)), "2026-01-31", None).unwrap(),
        Some(daily(1))
    );
    assert_eq!(
        with_recurrence_anchor(Some(&weekly(1)), "2026-01-31", None).unwrap(),
        Some(weekly(1))
    );

    assert_eq!(
        with_recurrence_anchor(
            Some(&monthly(2)),
            "2026-02-28",
            Some(&monthly_anchored(31, 1))
        )
        .unwrap(),
        Some(monthly_anchored(31, 2))
    );
    assert_eq!(
        with_recurrence_anchor(
            Some(&yearly(1)),
            "2026-06-15",
            Some(&monthly_anchored(31, 1))
        )
        .unwrap(),
        Some(yearly_anchored(15, 1))
    );
    assert_eq!(
        with_recurrence_anchor(Some(&monthly_anchored(31, 1)), "2026-02-28", None).unwrap(),
        Some(monthly_anchored(31, 1))
    );
    let _ = (EN, with_max_occurrences(daily(1), 1));
}
