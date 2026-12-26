//! Persisted payload types and storage load result contracts.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::logic::date_format::DateFieldOrder;
use crate::logic::i18n::Locale;
use crate::logic::layout::{INSPECTOR_DEFAULT_WIDTH, SIDEBAR_DEFAULT_WIDTH};
use crate::logic::startup::{LastVisitedView, StartupView};
use crate::logic::theme::{DEFAULT_THEME, ThemePreference};
use crate::logic::time_format::{TimeFormatPreference, detect_time_format_from_languages};
use crate::logic::week_start::WeekStart;
use crate::logic::workspace_data::{AppData, ViewMode};
use crate::logic::{date_format, i18n, week_start};

pub const STORAGE_VERSION: u32 = 1;
pub const STORAGE_APP_DIR: &str = "Relay";
pub const STORAGE_FILE_NAME: &str = "state.json";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct UserSettings {
    pub locale: Locale,
    pub theme: ThemePreference,
    pub date_format: DateFieldOrder,
    pub time_format: TimeFormatPreference,
    pub week_start: WeekStart,
    pub startup_view: StartupView,
    pub startup_list_id: Option<String>,
    pub default_view_mode: ViewMode,
    /// Closing the window hides it to the tray instead of exiting.
    pub close_to_tray: bool,
    /// Register the global quick-capture hotkey (`Ctrl+Alt+Space`).
    #[serde(default = "default_true")]
    pub global_quick_capture: bool,
}

fn default_true() -> bool {
    true
}

impl UserSettings {
    pub fn detect_from_languages<S: AsRef<str>>(languages: &[S]) -> Self {
        Self {
            locale: i18n::detect_locale_from_languages(languages),
            theme: DEFAULT_THEME,
            date_format: date_format::detect_date_order_from_languages(languages),
            time_format: detect_time_format_from_languages(languages),
            week_start: week_start::detect_week_start_from_languages(languages),
            startup_view: StartupView::All,
            startup_list_id: None,
            default_view_mode: ViewMode::List,
            close_to_tray: false,
            global_quick_capture: true,
        }
    }
}

impl Default for UserSettings {
    fn default() -> Self {
        Self::detect_from_languages(&[] as &[&str])
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkspaceLayout {
    pub sidebar_collapsed: bool,
    pub sidebar_width: u16,
    pub inspector_width: u16,
}

impl Default for WorkspaceLayout {
    fn default() -> Self {
        Self {
            sidebar_collapsed: false,
            sidebar_width: SIDEBAR_DEFAULT_WIDTH,
            inspector_width: INSPECTOR_DEFAULT_WIDTH,
        }
    }
}

impl WorkspaceLayout {
    pub fn normalized(self) -> Self {
        use crate::logic::layout::{clamp_inspector_width, clamp_sidebar_width};
        Self {
            sidebar_width: clamp_sidebar_width(self.sidebar_width),
            inspector_width: clamp_inspector_width(self.inspector_width),
            ..self
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct StoredState {
    pub version: u32,
    pub data: AppData,
    pub settings: UserSettings,
    pub layout: WorkspaceLayout,
    pub last_visited: LastVisitedView,
}

impl Default for StoredState {
    fn default() -> Self {
        Self {
            version: STORAGE_VERSION,
            data: AppData::default(),
            settings: UserSettings::default(),
            layout: WorkspaceLayout::default(),
            last_visited: LastVisitedView::default(),
        }
    }
}

impl StoredState {
    pub fn new(
        data: AppData,
        settings: UserSettings,
        layout: WorkspaceLayout,
        last_visited: LastVisitedView,
    ) -> Self {
        Self {
            version: STORAGE_VERSION,
            data,
            settings,
            layout: layout.normalized(),
            last_visited,
        }
    }

    pub fn fresh(today: &str, settings: UserSettings) -> Self {
        Self::fresh_with_clock(today, settings, crate::logic::workspace_data::now_millis())
    }

    pub fn fresh_with_clock(today: &str, settings: UserSettings, now_ms: i64) -> Self {
        let locale = settings.locale;
        Self::new(
            crate::logic::workspace_data::create_initial_data_with_clock(today, locale, now_ms),
            settings,
            WorkspaceLayout::default(),
            LastVisitedView::default(),
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StorageError {
    Io(String),
    Serialize(String),
}

impl fmt::Display for StorageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) | Self::Serialize(error) => formatter.write_str(error),
        }
    }
}

impl std::error::Error for StorageError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadFailureKind {
    ReadFailed,
    CorruptFile,
    UnsupportedVersion(u32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadFailure {
    pub kind: LoadFailureKind,
    pub detail: String,
    pub backup_available: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadStatus {
    /// Loaded valid existing data (`seeded: false`) or fresh defaults because no file exists (`seeded: true`).
    Ready { seeded: bool },
    /// Original file could not be trusted; caller must keep it untouched and offer recovery choices.
    LoadFailed(LoadFailure),
    /// No application data directory is available; session is in-memory only.
    NoPath,
}

#[derive(Debug, Clone)]
pub struct LoadOutcome {
    pub state: StoredState,
    pub status: LoadStatus,
    pub backup_state: Option<StoredState>,
    /// True only when writing is safe (never on `LoadFailed` / `NoPath`).
    pub needs_writeback: bool,
}
