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
