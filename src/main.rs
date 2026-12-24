#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![forbid(unsafe_code)]

use iced::{Size, window};
use relay_desktop::app::RelayApp;
use relay_desktop::logic::layout;
use relay_desktop::theme;

fn main() -> std::process::ExitCode {
    if let Some(result) = relay_desktop::app::screenshot::run_from_env() {
        return match result {
            Ok(code) => code,
            Err(error) => {
                eprintln!("[screenshot] {error}");
                std::process::ExitCode::from(1)
            }
        };
    }
    if let Err(error) = run_workspace() {
        eprintln!("[relay] {error}");
        return std::process::ExitCode::from(1);
    }
    std::process::ExitCode::SUCCESS
}

fn run_workspace() -> iced::Result {
    #[cfg(feature = "gallery")]
    if std::env::args().any(|arg| arg == "--gallery") {
        return run_gallery();
    }

    iced::application(RelayApp::boot, RelayApp::update, RelayApp::view)
        .title(RelayApp::window_title)
        .window(window::Settings {
            decorations: false,
            icon: theme::window_icon(),
            min_size: Some(Size::new(layout::CARD_MIN_WIDTH, 480.0)),
            platform_specific: window::settings::PlatformSpecific {
                undecorated_shadow: true,
                ..window::settings::PlatformSpecific::default()
            },
            ..window::Settings::default()
        })
        .window_size(RelayApp::window_size())
        .centered()
        .font(theme::INTER_REGULAR)
        .font(theme::INTER_MEDIUM)
        .font(theme::INTER_SEMIBOLD)
        .font(theme::INTER_BOLD)
        .font(theme::RELAY_WORDMARK_MEDIUM)
        .default_font(theme::default_font())
        .theme(RelayApp::theme)
        .subscription(RelayApp::subscription)
        .exit_on_close_request(false)
        .run()
}

#[cfg(feature = "gallery")]
fn run_gallery() -> iced::Result {
    use relay_desktop::ui::gallery::Gallery;

    iced::application(Gallery::boot, Gallery::update, Gallery::view)
        .title(Gallery::window_title)
        .window(window::Settings {
            icon: theme::window_icon(),
            ..window::Settings::default()
        })
        .window_size(Gallery::window_size())
        .centered()
        .font(theme::INTER_REGULAR)
        .font(theme::INTER_MEDIUM)
        .font(theme::INTER_SEMIBOLD)
        .font(theme::INTER_BOLD)
        .font(theme::RELAY_WORDMARK_MEDIUM)
        .default_font(theme::default_font())
        .theme(Gallery::theme)
        .subscription(Gallery::subscription)
        .run()
}
