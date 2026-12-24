use crate::strings::StorageMessages;

fn unsupported_desc(found: u32, supported: u32) -> String {
    format!(
        "This file uses version v{found}, which is newer than the v{supported} supported by this app."
    )
}

fn export_saved(path: &str) -> String {
    format!("Original file exported to: {path}")
}

fn action_failed(detail: &str) -> String {
    format!("The action could not be completed. Your original file was not deleted: {detail}")
}

pub const STORAGE: StorageMessages = StorageMessages {
    loading: "Loading your workspace…",
    retry: "Retry",
    restore_backup: "Restore from latest backup",
    export_raw: "Export raw file",
    start_fresh: "Start fresh…",
    confirm_fresh_title: "Start over with initial data?",
    confirm_fresh_desc: "Your existing file will first be moved aside as a quarantined backup in the same folder (never deleted outright) before initial data is written. Exporting a copy first is recommended.",
    confirm_fresh_action: "Quarantine original and start fresh",
    read_failed_title: "Can't read your data file right now",
    read_failed_desc: "Reading state.json failed (for example, another program may be holding a temporary lock). The original file is untouched.",
    corrupt_title: "Data file is corrupted",
    corrupt_desc: "state.json is not complete JSON data. Automatic saving has been paused so nothing gets overwritten.",
    unsupported_title: "Incompatible data file version",
    unsupported_desc,
    backup_available_note: "A readable latest backup (state.json.bak) was found.",
    original_untouched_note: "The file on disk will not be modified or deleted until you explicitly choose a recovery option.",
    no_path_banner: "The system data folder is unavailable. Changes are kept in memory only and will be lost when you quit.",
    storage_path_unavailable: "the system data folder is unavailable",
    save_failed_banner: "Changes couldn't be saved to disk yet. Relay will keep retrying automatically.",
    close_failed_title: "Couldn't save before quitting",
    close_failed_desc: "Your latest changes haven't been written to disk. Retry saving, cancel quitting, or quit without saving (the existing file on disk stays as it was).",
    close_retry: "Retry save and quit",
    close_discard: "Discard changes and quit",
    close_cancel: "Cancel",
    export_saved,
    action_failed,
};
