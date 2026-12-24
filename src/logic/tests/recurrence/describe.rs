use super::helpers::{
    daily, monthly, monthly_anchored, weekly, weekly_with_days, workdays, yearly,
};
use crate::logic::recurrence::{
    CustomRecurrence, RecurrenceFreq, RecurrencePresetId, describe_recurrence, is_workday_rule,
    preset_for_rule, rule_for_preset,
};
use crate::logic::tests::recurrence::helpers::ZH;

// describe("规则描述与预设互转")
// web test: "describeRecurrence"
#[test]
fn describes_recurrence_in_chinese() {
    assert_eq!(describe_recurrence(None, ZH, None), "不重复");
    assert_eq!(describe_recurrence(Some(&daily(1)), ZH, None), "每天");
    assert_eq!(describe_recurrence(Some(&daily(2)), ZH, None), "每 2 天");
    assert_eq!(describe_recurrence(Some(&workdays()), ZH, None), "工作日");
    assert_eq!(describe_recurrence(Some(&weekly(1)), ZH, None), "每周");
    assert_eq!(describe_recurrence(Some(&weekly(3)), ZH, None), "每 3 周");
    assert_eq!(
        describe_recurrence(Some(&weekly_with_days(1, &[5, 1, 3])), ZH, None),
        "每周一、周三、周五"
    );
    assert_eq!(
        describe_recurrence(Some(&weekly_with_days(2, &[1, 5])), ZH, None),
        "每 2 周的周一、周五"
    );
    assert_eq!(
        describe_recurrence(Some(&weekly_with_days(2, &[0, 6])), ZH, None),
        "每 2 周的周六、周日"
    );
    assert_eq!(describe_recurrence(Some(&monthly(1)), ZH, None), "每月");
    assert_eq!(
        describe_recurrence(Some(&monthly(3)), ZH, None),
        "每 3 个月"
    );
    assert_eq!(describe_recurrence(Some(&yearly(1)), ZH, None), "每年");
    assert_eq!(describe_recurrence(Some(&yearly(2)), ZH, None), "每 2 年");
}

// web test: "isWorkdayRule 只匹配每周一至周五"
#[test]
fn workday_rule_matches_only_monday_to_friday() {
    assert!(is_workday_rule(Some(&workdays())));
    assert!(is_workday_rule(Some(&weekly_with_days(
        1,
        &[5, 4, 3, 2, 1]
    ))));
    assert!(!is_workday_rule(Some(&weekly_with_days(
        2,
        &[1, 2, 3, 4, 5]
    ))));
    assert!(!is_workday_rule(Some(&weekly(1))));
    assert!(!is_workday_rule(None));
}

fn custom(
    freq: Option<RecurrenceFreq>,
    interval: Option<f64>,
    weekdays: Option<Vec<u8>>,
) -> CustomRecurrence {
    CustomRecurrence {
        freq,
        interval,
        weekdays,
    }
}

// web test: "ruleForPreset"
#[test]
fn rule_for_preset_cases() {
    assert_eq!(
        rule_for_preset(RecurrencePresetId::None, None).unwrap(),
        None
    );
    assert_eq!(
        rule_for_preset(RecurrencePresetId::Daily, None).unwrap(),
        Some(daily(1))
    );
    assert_eq!(
        rule_for_preset(RecurrencePresetId::Workdays, None).unwrap(),
        Some(workdays())
    );
    assert_eq!(
        rule_for_preset(RecurrencePresetId::Weekly, None).unwrap(),
        Some(weekly(1))
    );
    assert_eq!(
        rule_for_preset(
            RecurrencePresetId::Weekly,
            Some(&custom(None, None, Some(vec![5, 1, 5])))
        )
        .unwrap(),
        Some(weekly_with_days(1, &[1, 5]))
    );
    assert_eq!(
        rule_for_preset(
            RecurrencePresetId::Weekly,
            Some(&custom(None, None, Some(vec![])))
        )
        .unwrap(),
        Some(weekly(1))
    );
    assert_eq!(
        rule_for_preset(
            RecurrencePresetId::Custom,
            Some(&custom(
                Some(RecurrenceFreq::Weekly),
                Some(2.0),
                Some(vec![3, 1])
            ))
        )
        .unwrap(),
        Some(weekly_with_days(2, &[1, 3]))
    );
    assert_eq!(
        rule_for_preset(
            RecurrencePresetId::Custom,
            Some(&custom(
                Some(RecurrenceFreq::Daily),
                Some(2.0),
                Some(vec![1, 3])
            ))
        )
        .unwrap(),
        Some(daily(2))
    );
    assert_eq!(
        rule_for_preset(RecurrencePresetId::Monthly, None).unwrap(),
        Some(monthly(1))
    );
    assert_eq!(
        rule_for_preset(RecurrencePresetId::Yearly, None).unwrap(),
        Some(yearly(1))
    );
    assert_eq!(
        rule_for_preset(RecurrencePresetId::Custom, None).unwrap(),
        Some(daily(2))
    );
    assert_eq!(
        rule_for_preset(
            RecurrencePresetId::Custom,
            Some(&custom(Some(RecurrenceFreq::Monthly), Some(5.0), None))
        )
        .unwrap(),
        Some(monthly(5))
    );
    assert_eq!(
        rule_for_preset(
            RecurrencePresetId::Custom,
            Some(&custom(Some(RecurrenceFreq::Weekly), Some(0.0), None))
        )
        .unwrap(),
        Some(weekly(1))
    );
    assert_eq!(
        rule_for_preset(
            RecurrencePresetId::Custom,
            Some(&custom(Some(RecurrenceFreq::Daily), Some(5000.0), None))
        )
        .unwrap(),
        Some(daily(999))
    );
    assert_eq!(
        rule_for_preset(
            RecurrencePresetId::Custom,
            Some(&custom(Some(RecurrenceFreq::Yearly), Some(f64::NAN), None))
        )
        .unwrap(),
        Some(yearly(2))
    );
}

// web test: "presetForRule"
#[test]
fn preset_for_rule_cases() {
    assert_eq!(preset_for_rule(None), RecurrencePresetId::None);
    assert_eq!(preset_for_rule(Some(&daily(1))), RecurrencePresetId::Daily);
    assert_eq!(preset_for_rule(Some(&daily(2))), RecurrencePresetId::Custom);
    assert_eq!(
        preset_for_rule(Some(&workdays())),
        RecurrencePresetId::Workdays
    );
    assert_eq!(
        preset_for_rule(Some(&weekly(1))),
        RecurrencePresetId::Weekly
    );
    assert_eq!(
        preset_for_rule(Some(&weekly(2))),
        RecurrencePresetId::Custom
    );
    assert_eq!(
        preset_for_rule(Some(&weekly_with_days(1, &[1, 3, 5]))),
        RecurrencePresetId::Weekly
    );
    assert_eq!(
        preset_for_rule(Some(&weekly_with_days(1, &[0, 6]))),
        RecurrencePresetId::Weekly
    );
    assert_eq!(
        preset_for_rule(Some(&weekly_with_days(2, &[1, 3, 5]))),
        RecurrencePresetId::Custom
    );
    assert_eq!(
        preset_for_rule(Some(&weekly_with_days(1, &[5, 4, 3, 2, 1]))),
        RecurrencePresetId::Workdays
    );
    assert_eq!(
        preset_for_rule(Some(&monthly(1))),
        RecurrencePresetId::Monthly
    );
    assert_eq!(
        preset_for_rule(Some(&monthly(2))),
        RecurrencePresetId::Custom
    );
    assert_eq!(
        preset_for_rule(Some(&monthly_anchored(31, 1))),
        RecurrencePresetId::Monthly
    );
    assert_eq!(
        preset_for_rule(Some(&monthly_anchored(31, 2))),
        RecurrencePresetId::Custom
    );
    assert_eq!(
        preset_for_rule(Some(&yearly(1))),
        RecurrencePresetId::Yearly
    );
    assert_eq!(
        preset_for_rule(Some(&yearly(2))),
        RecurrencePresetId::Custom
    );
}
