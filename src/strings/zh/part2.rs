use crate::strings::types::*;

fn calendar_more(count: usize) -> String {
    format!("+{count} 更多")
}
fn calendar_task_count(count: usize) -> String {
    format!("共 {count} 项")
}
fn all_day_date(date_label: &str) -> String {
    format!("{date_label} 全天")
}
fn day_count(total: usize) -> String {
    format!("共 {total} 项待办")
}
fn progress_aria(done: usize, total: usize) -> String {
    format!("子任务完成 {done} / {total}")
}
fn delete_subtask_aria(title: &str) -> String {
    format!("删除子任务：{title}")
}
fn edit_property_aria(label: &str) -> String {
    format!("编辑{label}")
}

pub const TASK_LIST: TaskListMessages = TaskListMessages {
    filter_aria: "待办筛选视图",
    group_by_label: "分组方式",
    sort_by_label: "排序方式",
    list_view: "列表视图",
    board_view: "看板视图",
    timeline: "时间线",
    calendar_view: "日历视图",
    board_empty: "暂无待办",
    completed_empty_title: "还没有已完成的待办",
    completed_empty_desc: "在待办列表里勾选完成后，会出现在这里。",
    empty_title: "这里还没有待办",
};

pub const CALENDAR: CalendarMessages = CalendarMessages {
    modes: CalendarModes {
        month: "月",
        week: "周",
        day: "日",
    },
    today: "今天",
    prev_month: "上一个月",
    prev_week: "上一周",
    prev_day: "上一天",
    next_month: "下一个月",
    next_week: "下一周",
    next_day: "下一天",
    unscheduled: "未安排",
    unscheduled_tasks: "未安排待办",
    granularity_aria: "日历视图粒度",
    more: calendar_more,
    task_count: calendar_task_count,
    all_day_date,
};

pub const DAY_PANEL: DayPanelMessages = DayPanelMessages {
    aria: "当天待办列表",
    title: "当天待办",
    close: "关闭详情",
    count: day_count,
    empty: "当天没有待办",
};

pub const INSPECTOR: InspectorMessages = InspectorMessages {
    aria: "待办详情",
    title: "待办详情",
    more_actions: "更多操作",
    close: "关闭详情",
    empty: "选择一项待办查看详情",
    list: "清单",
    priority: "优先级",
    due_date: "截止日期",
    repeat: "重复",
    completed_at: "完成时间",
    subtasks: "子任务",
    progress_aria,
    delete_subtask_aria,
    add_subtask_placeholder: "添加子任务，回车确认",
    new_subtask_aria: "新子任务标题",
    add_subtask_aria: "添加子任务",
    add_subtask: "添加子任务",
    edit_title_aria: "编辑标题",
    edit_description_aria: "编辑描述",
    description_placeholder: "补充一些背景、步骤或提醒…",
    no_description: "暂无描述",
    edit_property_aria,
    date: "日期",
    time: "时间",
    clear_date: "清除日期",
    completed_date_time: "完成日期与时间",
    set_now: "设为现在",
    select_days: "选择星期",
    stop_condition: "停止条件",
    end_date_error: "结束日期不能早于截止日期。",
};

pub const DIALOGS: DialogsMessages = DialogsMessages {
    create_title: "新建待办",
    edit_title: "编辑待办",
    create_desc: "记录一件要完成的事，稍后可以继续补充细节。",
    edit_desc: "修改待办信息，保存后会立即生效。",
    title_label: "标题",
    title_placeholder: "例如：整理本周读书笔记",
    description_label: "描述",
    description_placeholder: "补充一些背景、步骤或提醒…",
    list_label: "所属清单",
    list_placeholder: "选择清单",
    repeat_label: "重复",
    repeat_placeholder: "选择重复方式",
    select_days: "选择星期",
    stop_condition: "停止条件",
    repeat_no_due_hint: "未设置截止日期，保存后会自动设为今天。",
    priority_label: "优先级",
    create_submit: "创建待办",
    save_submit: "保存修改",
    title_required_error: "请输入待办标题",
    select_end_date_error: "请选择循环结束日期",
    end_date_before_due_error: "结束日期不能早于截止日期",
    check_repeat_stop_error: "请检查循环停止条件",
    invalid_due_error: "请输入有效的截止日期和时间",
    create_list_title: "新建清单",
    edit_list_title: "编辑清单",
    list_desc: "给清单起个名字，并选择一个线条图标。",
    list_name_label: "清单名称",
    list_name_placeholder: "例如：阅读 / 旅行 / 副业",
    list_name_required_error: "请输入清单名称",
    icon_label: "图标",
    create_list_submit: "创建清单",
};

pub const DATE_PICKER: DatePickerMessages = DatePickerMessages {
    clear_date: "清除日期",
    time: "时间",
    clear_time: "清除时间",
    due_date: "截止日期",
    select_date: "选择日期",
    period_am: "上午",
    period_pm: "下午",
    hour_column_label: "HH",
    minute_column_label: "MM",
    quick_today: "今天",
    quick_tomorrow: "明天",
    quick_day_after_tomorrow: "后天",
    quick_weekend: "本周末",
    quick_next_monday: "下周一",
    quick_yesterday: "昨天",
    quick_two_days_ago: "前天",
};

fn reminder_minutes_before(minutes: u32) -> String {
    if minutes >= 60 && minutes.is_multiple_of(60) {
        format!("提前 {} 小时", minutes / 60)
    } else if minutes > 60 {
        format!("提前 {} 小时 {} 分钟", minutes / 60, minutes % 60)
    } else {
        format!("提前 {minutes} 分钟")
    }
}
fn reminder_due_in(minutes: u32) -> String {
    format!("还有 {minutes} 分钟到期")
}

pub const REMINDER: ReminderMessages = ReminderMessages {
    label: "提醒",
    none: "不提醒",
    at_due_time: "准点",
    minutes_before: reminder_minutes_before,
    custom_minutes_placeholder: "提前多少分钟（1–10080）",
    custom_option: "自定义…",
    custom_invalid_error: "请输入 1–10080 之间的分钟数",
    needs_time: "设置截止时间后可提醒",
    needs_time_hint: "先设置截止日期和时间，再添加提醒。",
    due_now: "现在到期",
    due_in: reminder_due_in,
};

pub const RECURRENCE_CONTROLS: RecurrenceControlsMessages = RecurrenceControlsMessages {
    unit_picker_aria: "重复间隔单位",
    weekdays_aria: "选择每周重复的星期，可多选",
    stop_aria: "循环停止条件",
    end_date_aria: "选择循环结束日期",
    select_end_date_placeholder: "选择结束日期",
    end_date_hint: "下一次日期超过这一天后停止重复。",
    count_before: "共",
    count_after: "次后停止",
    count_aria: "循环总次数",
    count_hint: "总次数包含首次待办，达到上限后不再生成下一次。",
    every: "每",
    interval_aria: "重复间隔",
};

pub const CONTEXT_MENU: ContextMenuMessages = ContextMenuMessages {
    set_priority: "设置优先级",
    move_to_list: "移动到清单",
    choose_list: "选择清单",
    no_lists: "暂无清单",
};

pub const QUICK_ADD: QuickAddMessages = QuickAddMessages {
    window_title: "快速添加",
    placeholder: "添加任务，试试「明天下午3点 开会 #工作 p1」",
    input_aria: "快速添加任务",
    preview_label: "待创建",
    preview_empty: "输入任务标题，可附带日期、循环、#清单 和 p1–p4 优先级",
    title_missing: "请输入任务标题",
    submit: "添加",
    submit_aria: "创建任务",
    open_details: "详情",
    enter_action: "创建",
    escape_action: "关闭",
};

fn toast_completed_next(date: &str) -> String {
    format!("已完成 · 下次 {date}")
}
fn toast_priority_changed(label: &str) -> String {
    format!("优先级已改为 {label}")
}
fn toast_moved_to_list(label: &str) -> String {
    format!("已移动到「{label}」清单")
}
fn toast_moved_to(label: &str) -> String {
    format!("已移动到「{label}」")
}
fn toast_batch_completed(count: usize) -> String {
    format!("已标记 {count} 项为完成")
}
fn toast_batch_reopened(count: usize) -> String {
    format!("已标记 {count} 项为未完成")
}
fn toast_batch_priority(count: usize) -> String {
    format!("已修改 {count} 项优先级")
}
fn toast_batch_moved(count: usize) -> String {
    format!("已移动 {count} 项任务")
}
fn toast_batch_reminder(count: usize) -> String {
    format!("已更新 {count} 项任务的提醒")
}
fn toast_batch_deleted(count: usize) -> String {
    format!("已删除 {count} 项任务")
}

pub const TOAST: ToastMessages = ToastMessages {
    undo: "撤销",
    completed_next: toast_completed_next,
    completed_recurrence_ended: "已完成 · 循环结束",
    completed: "已完成待办",
    marked_incomplete: "已标记为未完成",
    priority_changed: toast_priority_changed,
    moved_to_list: toast_moved_to_list,
    moved_to: toast_moved_to,
    batch_completed: toast_batch_completed,
    batch_reopened: toast_batch_reopened,
    batch_priority: toast_batch_priority,
    batch_moved: toast_batch_moved,
    batch_reminder: toast_batch_reminder,
    batch_deleted: toast_batch_deleted,
    exported: "数据已导出",
    export_failed: "导出失败",
    imported: "数据已导入",
    import_failed: "导入失败",
    hotkey_failed: "无法注册全局快捷键，可能已被其他程序占用",
    autostart_failed: "无法更新开机自启设置",
};
