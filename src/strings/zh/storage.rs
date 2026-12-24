use crate::strings::StorageMessages;

fn unsupported_desc(found: u32, supported: u32) -> String {
    format!(
        "当前文件版本为 v{found}，高于此应用支持的 v{supported}，可能是由更新版本的 Relay 写入的。"
    )
}

fn export_saved(path: &str) -> String {
    format!("原始文件已导出到：{path}")
}

fn action_failed(detail: &str) -> String {
    format!("操作未完成，原文件未被删除：{detail}")
}

pub const STORAGE: StorageMessages = StorageMessages {
    loading: "正在加载你的工作区…",
    retry: "重试",
    restore_backup: "从最近备份恢复",
    export_raw: "导出原始文件",
    start_fresh: "新建工作区…",
    confirm_fresh_title: "确认以初始数据重新开始？",
    confirm_fresh_desc: "当前原文件会先被移动为同目录下的隔离备份（绝不直接删除），然后才写入初始数据。建议先导出原始文件。",
    confirm_fresh_action: "隔离原文件并新建",
    read_failed_title: "暂时无法读取数据文件",
    read_failed_desc: "读取 state.json 时遇到系统错误（例如文件被其他程序短暂占用）。原文件保持原样，请重试读取。",
    corrupt_title: "数据文件已损坏",
    corrupt_desc: "state.json 不是完整的 JSON 数据。为避免覆盖你的内容，应用已停止自动保存。",
    unsupported_title: "数据文件版本不兼容",
    unsupported_desc,
    backup_available_note: "检测到一份可正常读取的最近备份（state.json.bak）。",
    original_untouched_note: "在你明确选择恢复方案之前，磁盘上的原文件不会被修改或删除。",
    no_path_banner: "无法访问系统数据目录，本次更改仅保存在内存中，退出后会丢失。",
    storage_path_unavailable: "系统数据目录不可用",
    save_failed_banner: "更改暂时未能保存到磁盘，应用会自动重试。若持续失败请检查磁盘空间或文件占用。",
    close_failed_title: "退出前保存失败",
    close_failed_desc: "最新的更改尚未写入磁盘。你可以选择重试保存、取消退出，或放弃未保存的更改退出（原文件不受影响）。",
    close_retry: "重试保存并退出",
    close_discard: "放弃更改并退出",
    close_cancel: "取消退出",
    export_saved,
    action_failed,
};
