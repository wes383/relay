use crate::strings::types::*;

fn subtask_progress(done: usize, total: usize) -> String {
    format!("{done}/{total} 子任务")
}
fn priority_aria(label: &str) -> String {
    format!("优先级 {label}")
}
fn complete_priority_aria(label: &str) -> String {
    format!("标记为已完成，优先级 {label}")
}
fn view_date_aria(date: &str) -> String {
    format!("查看 {date}")
}
fn task_group_aria(label: &str) -> String {
    format!("{label}待办")
}
fn board_aria(label: &str) -> String {
    format!("{label}看板")
}
fn expand_group(label: &str) -> String {
    format!("展开“{label}”")
}
fn collapse_group(label: &str) -> String {
    format!("收起“{label}”")
}
fn add_to_group(label: &str) -> String {
    format!("向“{label}”添加待办")
}
fn current_aria(name: &str) -> String {
    format!("语言：{name}")
}
fn list_actions(name: &str) -> String {
    format!("{name} 清单操作")
}
fn sort_aria(label: &str) -> String {
    format!("排序：{label}")
}
fn group_aria(label: &str) -> String {
    format!("分组：{label}")
}
fn delete_task_desc(title: &str) -> String {
    format!("“{title}”将被移除，此操作无法撤销。")
}
fn delete_list_with_tasks(name: &str, count: usize) -> String {
    format!("“{name}”及其中的 {count} 项待办会一并删除，此操作无法撤销。")
}
fn delete_list_desc(name: &str) -> String {
    format!("“{name}”将被移除，此操作无法撤销。")
}

pub const DOCUMENT: DocumentMessages = DocumentMessages {
    title: "Relay — 把工作向前推进",
    description: "Relay 是一款 Linear 风格的极简任务管理界面，帮助你聚焦今天真正重要的事。",
};

pub const COMMON: CommonMessages = CommonMessages {
    cancel: "取消",
    save: "保存",
    delete: "删除",
    new_task: "新建待办",
    edit_task: "编辑待办",
    delete_task: "删除待办",
    mark_complete: "标记为已完成",
    mark_incomplete: "标记为未完成",
    uncategorized: "未归类",
    all_day: "全天",
    overdue: "已逾期",
    unscheduled: "未安排",
    subtask_progress,
    priority_aria,
    complete_priority_aria,
    view_date_aria,
    task_group_aria,
    board_aria,
    expand_group,
    collapse_group,
    add_to_group,
};

pub const LANGUAGE: LanguageMessages = LanguageMessages {
    label: "语言",
    change_aria: "切换语言",
    current_aria,
};

pub const SETTINGS: SettingsMessages = SettingsMessages {
    title: "设置",
    language: "语言",
    theme: "主题",
    theme_options: ThemeOptions {
        light: "浅色",
        dark: "深色",
        system: "跟随系统",
    },
    date_format: "日期格式",
    date_format_options: DateFormatOptions {
        ymd: "年/月/日",
        mdy: "月/日/年",
        dmy: "日/月/年",
    },
    time_format: "时间格式",
    time_format_options: TimeFormatOptions {
        h24: "24 小时制",
        h12: "12 小时制",
    },
    week_start: "一周的第一天",
    week_start_options: WeekStartOptions {
        sunday: "周日",
        monday: "周一",
        saturday: "周六",
    },
    open_on_launch: "启动时打开",
    open_on_launch_options: StartupViewOptions {
        all: "全部",
        today: "今天",
        last_visited: "上次停留",
        list: "指定清单",
    },
    startup_list: "启动清单",
    default_layout: "默认布局",
    default_layout_options: LayoutOptions {
        list: "列表",
        board: "看板",
        calendar: "日历",
    },
    close_to_tray: "关闭窗口时最小化到托盘",
    launch_at_startup: "开机自动启动",
    global_quick_capture: "全局快捷键快速记录（Ctrl+Alt+Space）",
    export_data: "导出数据",
    import_data: "导入数据",
    export_action: "导出…",
    import_action: "导入…",
    version: "版本",
};

pub const SIDEBAR: SidebarMessages = SidebarMessages {
    expand: "展开侧边栏",
    collapse: "收起侧边栏",
    nav_aria: "待办导航",
    lists: "清单",
    new_list: "新建清单",
    search: "搜索",
    list_actions,
    rename_and_icon: "重命名与图标",
    delete_list: "删除清单",
    resize: "调整侧边栏宽度",
    drag_expand: "拖拽展开侧边栏",
};

pub const TOPBAR: TopbarMessages = TopbarMessages {
    open_menu_aria: "打开导航菜单",
    sort_fallback: "排序",
    group_fallback: "分组",
    sort_aria,
    group_aria,
    search_aria: "搜索",
    new_task_aria: "新建待办",
    window_minimize: "最小化",
    window_maximize: "最大化",
    window_restore: "还原",
    window_close: "关闭窗口",
    titlebar_count,
    history_back: "后退",
    history_forward: "前进",
};

fn titlebar_count(count: usize) -> String {
    format!("{count} 项")
}

pub const WORKSPACE: WorkspaceMessages = WorkspaceMessages {
    resize_inspector: "调整待办详情宽度",
    navigation: "导航",
    close_nav: "关闭导航菜单",
    task_details: "待办详情",
    delete_task_title: "删除待办？",
    delete_task_desc,
    delete_list_title: "删除清单？",
    delete_list_with_tasks,
    delete_list_desc,
    search_title: "搜索待办",
    search_desc: "按标题或描述搜索待办",
    search_placeholder: "搜索待办标题或描述…",
    search_empty: "没有找到匹配的待办",
    search_group: "待办",
};
