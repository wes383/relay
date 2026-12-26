use std::sync::atomic::{AtomicI64, Ordering};
use std::time::Instant;

use iced::Size;
use iced::Task;
use iced::theme::Mode;

use crate::app::config::BootConfig;
use crate::app::{Message, RelayApp};
use crate::logic::clock::Clock;
use crate::logic::i18n::Locale;
use crate::logic::screenshot::SceneSpec;
use crate::logic::workspace_data::ViewMode;
use crate::storage::{StoredState, UserSettings};

static FIXED_NOW_MS: AtomicI64 = AtomicI64::new(0);

fn harness_wall_millis() -> i64 {
    FIXED_NOW_MS.load(Ordering::Relaxed)
}

fn noon_utc_millis(today: &str) -> i64 {
    chrono::NaiveDate::parse_from_str(today, "%Y-%m-%d")
        .ok()
        .and_then(|date| date.and_hms_opt(4, 0, 0))
        .map(|datetime| datetime.and_utc().timestamp_millis())
        .unwrap_or(1_798_272_000_000)
}

/// Builds a fresh in-memory workspace with pinned date, clock, and OS theme,
/// then applies the scene's navigation, view mode, and selection state.
pub(super) fn build_scene_app(scene: &SceneSpec, today: &str) -> (RelayApp, Task<Message>) {
    let now_ms = noon_utc_millis(today);
    FIXED_NOW_MS.store(now_ms, Ordering::Relaxed);
    let language = match scene.locale {
        Locale::Zh => "zh-CN",
        Locale::En => "en-US",
    };
    let settings = UserSettings::detect_from_languages(&[language]);
    let initial_state = StoredState::fresh_with_clock(today, settings.clone(), now_ms);

    let (mut app, boot_task) = RelayApp::boot_with(BootConfig {
        storage_path: None,
        fixed_today: Some(today.to_owned()),
        clock: Clock::new(harness_wall_millis, Instant::now),
        settings_override: Some(settings),
        initial_state: Some(initial_state),
        persist: false,
        window_size: (scene.width as f32, scene.height as f32),
        system_mode: Some(if scene.dark { Mode::Dark } else { Mode::Light }),
        system_integration: false,
        open_main_window: false,
    });

    let target_size = Size::new(scene.width as f32, scene.height as f32);
    let _ = app.update(Message::WindowResized(target_size));
    let _ = app.update(Message::SelectNav(scene.nav));
    app.active_list_id = None;
    app.settings_open = scene.open_settings;
    let _ = app.update(Message::SelectViewMode(scene.view_mode));
    if scene.view_mode == ViewMode::Calendar {
        app.calendar_mode = scene.calendar_mode;
    }
    app.calendar_anchor = today.to_owned();
    app.calendar_now_minutes = 10 * 60;
    app.selected_task_id = if scene.select_task {
        app.data.tasks.first().map(|task| task.id.clone())
    } else {
        None
    };
    app.task_sheet_open = false;
    app.mobile_nav_open = false;
    app.inspector_closing = false;

    (app, boot_task)
}
