use crate::strings::types::*;

fn batch_selected(count: usize) -> String {
    format!("{count} selected")
}
fn batch_delete_desc(count: usize) -> String {
    format!("Delete the {count} selected tasks?")
}
fn import_desc(lists: usize, tasks: usize) -> String {
    format!("Backup contains {lists} lists and {tasks} tasks.")
}
fn merge_result(lists: usize, tasks: usize) -> String {
    format!("Added {lists} lists and {tasks} tasks.")
}
fn tray_tooltip(today_count: usize) -> String {
    if today_count == 0 {
        "Relay".to_owned()
    } else {
        format!("Relay · {today_count} due today")
    }
}

pub const BATCH: BatchMessages = BatchMessages {
    selected: batch_selected,
    complete: "Complete",
    incomplete: "Mark incomplete",
    priority: "Priority",
    move_to_list: "Move to list",
    delete: "Delete",
    clear: "Clear selection",
    delete_title: "Delete selected tasks",
    delete_desc: batch_delete_desc,
};

pub const TRANSFER: TransferMessages = TransferMessages {
    export_title: "Export data",
    import_title: "Import data",
    import_desc,
    merge_hint: "Merge keeps your current data and only adds lists and tasks missing from the backup.",
    merge: "Merge import",
    replace: "Replace all data",
    replace_hint: "Replace overwrites the current lists, tasks, and settings with the backup.",
    merge_result,
};

pub const TRAY: TrayMessages = TrayMessages {
    open: "Open Relay",
    quick_capture: "Quick capture",
    quit: "Quit",
    tooltip: tray_tooltip,
};
