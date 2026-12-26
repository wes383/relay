use crate::logic::context_menu::reminder_menu_choices;
use crate::logic::i18n::Locale;
use crate::logic::reminder::{ReminderChoice, reminder_select_choices};

#[test]
fn reminder_choice_maps_leads_and_localizes_rows() {
    assert_eq!(ReminderChoice::for_lead(None), ReminderChoice::None);
    assert_eq!(ReminderChoice::for_lead(Some(0)), ReminderChoice::AtDueTime);
    assert_eq!(
        ReminderChoice::for_lead(Some(15)),
        ReminderChoice::MinutesBefore(15)
    );
    assert_eq!(ReminderChoice::for_lead(Some(7)), ReminderChoice::Custom);
    let zh = reminder_select_choices(Locale::Zh);
    let en = reminder_select_choices(Locale::En);
    assert_eq!(zh.len(), 7);
    assert_eq!(en.len(), 7);
    assert_eq!(zh[0], (ReminderChoice::None, "不提醒"));
    assert_eq!(zh[5], (ReminderChoice::MinutesBefore(60), "提前 1 小时"));
    assert_eq!(zh[6], (ReminderChoice::Custom, "自定义…"));
    assert_eq!(en[0], (ReminderChoice::None, "No reminder"));
    assert_eq!(en[5], (ReminderChoice::MinutesBefore(60), "1 hour before"));
    assert_eq!(en[6], (ReminderChoice::Custom, "Custom…"));
}

#[test]
fn context_menu_reminder_choices_are_preset_only_in_both_locales() {
    assert_eq!(
        reminder_menu_choices(Locale::Zh),
        vec![
            (None, "不提醒"),
            (Some(0), "准点"),
            (Some(5), "提前 5 分钟"),
            (Some(15), "提前 15 分钟"),
            (Some(30), "提前 30 分钟"),
            (Some(60), "提前 1 小时"),
        ]
    );
    assert_eq!(
        reminder_menu_choices(Locale::En),
        vec![
            (None, "No reminder"),
            (Some(0), "At due time"),
            (Some(5), "5 minutes before"),
            (Some(15), "15 minutes before"),
            (Some(30), "30 minutes before"),
            (Some(60), "1 hour before"),
        ]
    );
}
