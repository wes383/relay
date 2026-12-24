//! Deterministic screenshot CLI runner (`--screenshot <dir>`).
//!
//! Captures fresh in-memory seeded scenes with `BootConfig` clock/date/theme
//! pinning and writes PNGs plus a `manifest.json` without touching user data.

mod png_io;
mod scene;
mod state;

use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicI32, Ordering};

use iced::{Size, window};

use crate::logic::screenshot::{ScreenshotOptions, parse_options};
use crate::theme;

use self::state::ScreenshotApp;

pub fn run_from_env() -> Option<Result<ExitCode, String>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match parse_options(&args) {
        Ok(None) => None,
        Ok(Some(options)) => Some(run(options)),
        Err(message) => Some(Err(message)),
    }
}

pub fn run(options: ScreenshotOptions) -> Result<ExitCode, String> {
    let first = &options.scenes[0];
    let initial_size = Size::new(first.width as f32, first.height as f32);
    let exit_code = Arc::new(AtomicI32::new(0));
    let boot_exit_code = Arc::clone(&exit_code);

    iced::application(
        move || ScreenshotApp::boot(options.clone(), Arc::clone(&boot_exit_code)),
        ScreenshotApp::update,
        ScreenshotApp::view,
    )
    .title("Relay — Screenshot Harness")
    .window(window::Settings {
        decorations: false,
        icon: theme::window_icon(),
        platform_specific: window::settings::PlatformSpecific {
            undecorated_shadow: true,
            ..window::settings::PlatformSpecific::default()
        },
        ..window::Settings::default()
    })
    .window_size(initial_size)
    .centered()
    .exit_on_close_request(true)
    .font(theme::INTER_REGULAR)
    .font(theme::INTER_MEDIUM)
    .font(theme::INTER_SEMIBOLD)
    .font(theme::INTER_BOLD)
    .font(theme::RELAY_WORDMARK_MEDIUM)
    .default_font(theme::default_font())
    .theme(ScreenshotApp::theme)
    .subscription(ScreenshotApp::subscription)
    .run()
    .map_err(|error| error.to_string())
    .map(|()| {
        if exit_code.load(Ordering::SeqCst) == 0 {
            ExitCode::SUCCESS
        } else {
            ExitCode::from(1)
        }
    })
}
