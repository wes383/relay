//! Bilingual copy catalog ported 1:1 from `messages.ts` (355 entries), plus quick-add bar copy.

mod en;
#[cfg(feature = "gallery")]
mod gallery;
mod types;
mod zh;

#[cfg(feature = "gallery")]
pub use gallery::{GalleryMessages, gallery};
pub use types::*;

use crate::logic::i18n::Locale;

/// Product name shown in the sidebar brand row (hardcoded "Relay" in the web app).
pub const APP_NAME: &str = "Relay";

static ZH: Messages = Messages {
    document: zh::DOCUMENT,
    common: zh::COMMON,
    language: zh::LANGUAGE,
    settings: zh::SETTINGS,
    sidebar: zh::SIDEBAR,
    topbar: zh::TOPBAR,
    workspace: zh::WORKSPACE,
    task_list: zh::TASK_LIST,
    calendar: zh::CALENDAR,
    day_panel: zh::DAY_PANEL,
    inspector: zh::INSPECTOR,
    dialogs: zh::DIALOGS,
    date_picker: zh::DATE_PICKER,
    reminder: zh::REMINDER,
    recurrence_controls: zh::RECURRENCE_CONTROLS,
    context_menu: zh::CONTEXT_MENU,
    quick_add: zh::QUICK_ADD,
    batch: zh::BATCH,
    transfer: zh::TRANSFER,
    tray: zh::TRAY,
    toast: zh::TOAST,
    storage: zh::STORAGE,
};

static EN: Messages = Messages {
    document: en::DOCUMENT,
    common: en::COMMON,
    language: en::LANGUAGE,
    settings: en::SETTINGS,
    sidebar: en::SIDEBAR,
    topbar: en::TOPBAR,
    workspace: en::WORKSPACE,
    task_list: en::TASK_LIST,
    calendar: en::CALENDAR,
    day_panel: en::DAY_PANEL,
    inspector: en::INSPECTOR,
    dialogs: en::DIALOGS,
    date_picker: en::DATE_PICKER,
    reminder: en::REMINDER,
    recurrence_controls: en::RECURRENCE_CONTROLS,
    context_menu: en::CONTEXT_MENU,
    quick_add: en::QUICK_ADD,
    batch: en::BATCH,
    transfer: en::TRANSFER,
    tray: en::TRAY,
    toast: en::TOAST,
    storage: en::STORAGE,
};

pub fn messages(locale: Locale) -> &'static Messages {
    match locale {
        Locale::Zh => &ZH,
        Locale::En => &EN,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_matches_web_shape() {
        let zh = messages(Locale::Zh);
        let en = messages(Locale::En);
        assert_eq!(zh.document.title, "Relay — 把工作向前推进");
        assert_eq!(en.document.title, "Relay — Move work forward");
        assert_eq!((zh.common.subtask_progress)(2, 5), "2/5 子任务");
        assert_eq!((zh.topbar.titlebar_count)(3), "3 项");
        assert_eq!((en.topbar.titlebar_count)(1), "1 task");
        assert_eq!((en.topbar.titlebar_count)(4), "4 tasks");
        assert_eq!((en.common.subtask_progress)(1, 1), "1/1 subtask");
        assert_eq!((en.common.subtask_progress)(1, 2), "1/2 subtasks");
        assert_eq!(
            (zh.workspace.delete_list_with_tasks)("工作", 2),
            "“工作”及其中的 2 项待办会一并删除，此操作无法撤销。"
        );
        assert_eq!(
            (en.workspace.delete_list_with_tasks)("Work", 1),
            "“Work” and its 1 task will be deleted. This can’t be undone."
        );
        assert_eq!(
            (en.inspector.edit_property_aria)("Priority"),
            "Edit priority"
        );
        assert_eq!((zh.inspector.edit_property_aria)("优先级"), "编辑优先级");
        assert_eq!((en.calendar.task_count)(1), "1 task");
        assert_eq!((en.calendar.task_count)(3), "3 tasks");
        assert_eq!((zh.calendar.all_day_date)("12月23日"), "12月23日 全天");
        assert_eq!((en.calendar.all_day_date)("Dec 23"), "Dec 23 · All day");
        assert_eq!((zh.inspector.progress_aria)(1, 3), "子任务完成 1 / 3");
        assert_eq!(
            (en.toast.completed_next)("Dec 24"),
            "Completed · Next Dec 24"
        );
        assert_eq!(
            (zh.toast.completed_next)("12月24日"),
            "已完成 · 下次 12月24日"
        );
        assert_eq!(zh.reminder.at_due_time, "准点");
        assert_eq!(en.reminder.none, "No reminder");
        assert_eq!((zh.reminder.minutes_before)(60), "提前 1 小时");
        assert_eq!((zh.reminder.minutes_before)(90), "提前 1 小时 30 分钟");
        assert_eq!((en.reminder.minutes_before)(60), "1 hour before");
        assert_eq!((en.reminder.minutes_before)(5), "5 minutes before");
        assert_eq!((zh.reminder.due_in)(15), "还有 15 分钟到期");
        assert_eq!((en.reminder.due_in)(1), "Due in 1 minute");
        assert_eq!(en.reminder.due_now, "Due now");
    }

    // The typed catalog must mirror all 355 leaf entries (strings + functions).
    #[test]
    fn catalog_sections_are_available_in_both_locales() {
        for locale in [Locale::Zh, Locale::En] {
            let m = messages(locale);
            assert!(!m.document.title.is_empty());
            assert!(!m.settings.theme_options.system.is_empty());
            assert!(!m.sidebar.lists.is_empty());
            assert!(!m.topbar.search_aria.is_empty());
            assert!(!m.topbar.window_minimize.is_empty());
            assert!(!m.topbar.window_maximize.is_empty());
            assert!(!m.topbar.window_restore.is_empty());
            assert!(!m.topbar.window_close.is_empty());
            assert!(!m.workspace.search_title.is_empty());
            assert!(!m.task_list.empty_title.is_empty());
            assert!(!m.calendar.unscheduled.is_empty());
            assert!(!m.day_panel.title.is_empty());
            assert!(!m.inspector.subtasks.is_empty());
            assert!(!m.dialogs.create_title.is_empty());
            assert!(!m.date_picker.quick_today.is_empty());
            assert!(!m.recurrence_controls.every.is_empty());
            assert!(!m.context_menu.no_lists.is_empty());
            assert!(!m.quick_add.placeholder.is_empty());
            assert!(!m.quick_add.preview_empty.is_empty());
            assert!(!m.quick_add.submit.is_empty());
            assert!(!m.quick_add.open_details.is_empty());
            assert!(!m.quick_add.enter_action.is_empty());
            assert!(!m.quick_add.escape_action.is_empty());
            assert!(!m.toast.completed.is_empty());
            assert!(!m.dialogs.create_desc.is_empty());
            assert!(!m.dialogs.list_desc.is_empty());
            assert!(!m.date_picker.period_am.is_empty());
            assert!(!m.date_picker.period_pm.is_empty());
            assert!(!m.storage.storage_path_unavailable.is_empty());
        }
    }

    #[test]
    fn domain_option_lists_respect_requested_locale() {
        use crate::logic::workspace_data::{
            get_completed_sort_options, get_group_by_options, get_priority_options,
            get_sort_options,
        };

        assert_eq!(get_completed_sort_options(Locale::En)[0].label, "Completed");
        assert_eq!(get_sort_options(Locale::En)[0].label, "Due date");
        assert_eq!(get_group_by_options(Locale::En)[0].label, "By date");
        assert_eq!(get_priority_options(Locale::En)[0].description, "Highest");

        assert_eq!(get_completed_sort_options(Locale::Zh)[0].label, "完成时间");
        assert_eq!(get_sort_options(Locale::Zh)[0].label, "到期时间");
        assert_eq!(get_group_by_options(Locale::Zh)[0].label, "按时间");
        assert_eq!(get_priority_options(Locale::Zh)[0].description, "最高");
    }
}
