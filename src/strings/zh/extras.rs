use crate::strings::types::*;

fn batch_selected(count: usize) -> String {
    format!("已选 {count} 项")
}
fn batch_delete_desc(count: usize) -> String {
    format!("确定删除所选的 {count} 项任务吗？")
}
fn import_desc(lists: usize, tasks: usize) -> String {
    format!("备份包含 {lists} 个清单、{tasks} 项任务。")
}
fn merge_result(lists: usize, tasks: usize) -> String {
    format!("已添加 {lists} 个清单、{tasks} 项任务。")
}
fn tray_tooltip(today_count: usize) -> String {
    if today_count == 0 {
        "Relay".to_owned()
    } else {
        format!("Relay · 今日 {today_count} 项")
    }
}

pub const BATCH: BatchMessages = BatchMessages {
    selected: batch_selected,
    complete: "完成",
    incomplete: "标记未完成",
    priority: "优先级",
    move_to_list: "移动到清单",
    delete: "删除",
    clear: "取消选择",
    delete_title: "删除所选任务",
    delete_desc: batch_delete_desc,
};

pub const TRANSFER: TransferMessages = TransferMessages {
    export_title: "导出数据",
    import_title: "导入数据",
    import_desc,
    merge_hint: "合并会保留当前数据，仅添加备份中不存在的清单和任务。",
    merge: "合并导入",
    replace: "替换全部数据",
    replace_hint: "替换会用备份完全覆盖当前的清单、任务和设置。",
    merge_result,
};

pub const TRAY: TrayMessages = TrayMessages {
    open: "打开 Relay",
    quick_capture: "快速记录",
    quit: "退出",
    tooltip: tray_tooltip,
};
