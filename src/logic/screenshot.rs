//! Pure scene specifications and CLI parsing for deterministic screenshots.

use std::path::PathBuf;

use super::calendar::CalendarMode;
use super::i18n::Locale;
use super::workspace_data::{NavId, ViewMode};

pub const DEFAULT_SCREENSHOT_TODAY: &str = "2026-12-23";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SceneSpec {
    pub id: String,
    pub file_name: String,
    pub width: u32,
    pub height: u32,
    pub locale: Locale,
    pub dark: bool,
    pub nav: NavId,
    pub view_mode: ViewMode,
    pub calendar_mode: CalendarMode,
    pub open_settings: bool,
    pub select_task: bool,
}

/// Canonical scenes matching `docs/baseline/README.md` filenames and viewports.
pub fn baseline_scenes() -> Vec<SceneSpec> {
    let zh = |id: &str, file: &str, width: u32, height: u32| SceneSpec {
        id: id.to_owned(),
        file_name: file.to_owned(),
        width,
        height,
        locale: Locale::Zh,
        dark: false,
        nav: NavId::MyTasks,
        view_mode: ViewMode::List,
        calendar_mode: CalendarMode::Month,
        open_settings: false,
        select_task: true,
    };
    vec![
        zh("desktop", "preview-desktop.png", 1440, 900),
        SceneSpec {
            dark: true,
            ..zh("desktop-dark", "preview-desktop-dark.png", 1440, 900)
        },
        SceneSpec {
            locale: Locale::En,
            ..zh("desktop-en", "preview-desktop-en.png", 1440, 900)
        },
        SceneSpec {
            view_mode: ViewMode::Board,
            ..zh("board", "preview-board.png", 1440, 900)
        },
        SceneSpec {
            view_mode: ViewMode::Calendar,
            ..zh("calendar", "preview-calendar.png", 1440, 900)
        },
        SceneSpec {
            open_settings: true,
            select_task: false,
            ..zh("settings", "preview-settings.png", 1440, 900)
        },
        SceneSpec {
            select_task: false,
            ..zh("tablet", "preview-tablet.png", 1100, 800)
        },
        SceneSpec {
            select_task: false,
            ..zh("mobile", "preview-mobile.png", 430, 932)
        },
    ]
}

pub fn locale_tag(locale: Locale) -> &'static str {
    match locale {
        Locale::Zh => "zh-CN",
        Locale::En => "en-US",
    }
}

pub fn resolve_scenes(requested: &[String]) -> Result<Vec<SceneSpec>, String> {
    let all = baseline_scenes();
    if requested.is_empty() {
        return Ok(all);
    }
    let mut chosen = Vec::new();
    for token in requested {
        let trimmed = token.trim();
        let stem = trimmed.strip_suffix(".png").unwrap_or(trimmed);
        let short = stem.strip_prefix("preview-").unwrap_or(stem);
        let found = all
            .iter()
            .find(|scene| scene.id == short || scene.file_name == trimmed);
        let Some(scene) = found else {
            return Err(format!(
                "unknown screenshot scene '{token}'; valid: {}",
                all.iter()
                    .map(|scene| scene.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        };
        if !chosen.iter().any(|item: &SceneSpec| item.id == scene.id) {
            chosen.push(scene.clone());
        }
    }
    chosen.sort_by_key(|scene| {
        all.iter()
            .position(|candidate| candidate.id == scene.id)
            .unwrap_or(usize::MAX)
    });
    Ok(chosen)
}

pub fn parse_window_size(raw: &str) -> Result<(u32, u32), String> {
    let cleaned = raw.trim().to_ascii_lowercase();
    let (w, h) = cleaned
        .split_once('x')
        .or_else(|| cleaned.split_once(','))
        .ok_or_else(|| format!("invalid window size '{raw}'; expected WxH such as 1440x900"))?;
    let width: u32 = w
        .trim()
        .parse()
        .map_err(|_| format!("invalid window width in '{raw}'"))?;
    let height: u32 = h
        .trim()
        .parse()
        .map_err(|_| format!("invalid window height in '{raw}'"))?;
    if width < 100 || height < 100 || width > 10_000 || height > 10_000 {
        return Err(format!(
            "window size '{raw}' out of supported range 100..=10000"
        ));
    }
    Ok((width, height))
}

pub fn parse_today(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    let bytes = trimmed.as_bytes();
    let shape_ok = bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(i, byte)| i == 4 || i == 7 || byte.is_ascii_digit());
    if !shape_ok {
        return Err(format!("invalid date '{raw}'; expected YYYY-MM-DD"));
    }
    chrono::NaiveDate::parse_from_str(trimmed, "%Y-%m-%d")
        .map(|date| date.format("%Y-%m-%d").to_string())
        .map_err(|_| format!("invalid date '{raw}'; expected YYYY-MM-DD"))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScreenshotOptions {
    pub output_dir: PathBuf,
    pub scenes: Vec<SceneSpec>,
    pub today: String,
    pub settle_ticks: u32,
}

fn option_value<'a>(
    args: &'a [String],
    index: usize,
    flag: &str,
    inline: Option<&'a str>,
) -> Result<(&'a str, usize), String> {
    if let Some(value) = inline {
        return Ok((value, index));
    }
    args.get(index + 1)
        .map(|value| (value.as_str(), index + 1))
        .ok_or_else(|| format!("missing value for {flag}"))
}

/// Parses screenshot CLI flags; returns `Ok(None)` when `--screenshot` is absent.
pub fn parse_options(args: &[String]) -> Result<Option<ScreenshotOptions>, String> {
    let has_screenshot = args
        .iter()
        .any(|arg| arg == "--screenshot" || arg.starts_with("--screenshot="));
    if !has_screenshot {
        return Ok(None);
    }

    let mut output_dir: Option<PathBuf> = None;
    let mut requested_scenes: Vec<String> = Vec::new();
    let mut today = DEFAULT_SCREENSHOT_TODAY.to_owned();
    let mut size_override: Option<(u32, u32)> = None;
    let mut locale_override: Option<Locale> = None;
    let mut dark_override: Option<bool> = None;
    let mut settle_ms: u64 = 1_200;

    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        let (flag, inline) = match arg.split_once('=') {
            Some((name, value)) => (name, Some(value)),
            None => (arg, None),
        };
        match flag {
            "--screenshot" => {
                let (value, next) = option_value(args, index, flag, inline)?;
                output_dir = Some(PathBuf::from(value));
                index = next;
            }
            "--scene" => {
                let (value, next) = option_value(args, index, flag, inline)?;
                for item in value.split(',').filter(|part| !part.trim().is_empty()) {
                    requested_scenes.push(item.trim().to_owned());
                }
                index = next;
            }
            "--today" => {
                let (value, next) = option_value(args, index, flag, inline)?;
                today = parse_today(value)?;
                index = next;
            }
            "--size" => {
                let (value, next) = option_value(args, index, flag, inline)?;
                size_override = Some(parse_window_size(value)?);
                index = next;
            }
            "--locale" => {
                let (value, next) = option_value(args, index, flag, inline)?;
                locale_override = Some(match value.trim().to_ascii_lowercase().as_str() {
                    "zh" | "zh-cn" | "zh-hans" => Locale::Zh,
                    "en" | "en-us" | "en-gb" => Locale::En,
                    _ => return Err(format!("unsupported locale '{value}'; use zh-CN or en-US")),
                });
                index = next;
            }
            "--theme" => {
                let (value, next) = option_value(args, index, flag, inline)?;
                dark_override = Some(match value.trim().to_ascii_lowercase().as_str() {
                    "light" => false,
                    "dark" => true,
                    _ => return Err(format!("unsupported theme '{value}'; use light or dark")),
                });
                index = next;
            }
            "--settle-ms" => {
                let (value, next) = option_value(args, index, flag, inline)?;
                settle_ms = value
                    .trim()
                    .parse::<u64>()
                    .map_err(|_| format!("invalid --settle-ms '{value}'"))?
                    .max(500);
                index = next;
            }
            other => return Err(format!("unknown screenshot argument '{other}'")),
        }
        index += 1;
    }

    let mut scenes = resolve_scenes(&requested_scenes)?;
    for scene in &mut scenes {
        if let Some((width, height)) = size_override {
            scene.width = width;
            scene.height = height;
        }
        if let Some(locale) = locale_override {
            scene.locale = locale;
        }
        if let Some(dark) = dark_override {
            scene.dark = dark;
        }
    }

    Ok(Some(ScreenshotOptions {
        output_dir: output_dir.ok_or_else(|| "missing --screenshot directory".to_owned())?,
        scenes,
        today,
        settle_ticks: (settle_ms / 100).clamp(5, 100) as u32,
    }))
}
