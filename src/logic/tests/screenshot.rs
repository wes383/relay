use crate::logic::calendar::CalendarMode;
use crate::logic::i18n::Locale;
use crate::logic::screenshot::{
    DEFAULT_SCREENSHOT_TODAY, baseline_scenes, locale_tag, parse_options, parse_today,
    parse_window_size, resolve_scenes,
};
use crate::logic::workspace_data::{NavId, ViewMode};

#[test]
fn baseline_scenes_match_readme_table() {
    let scenes = baseline_scenes();
    assert_eq!(scenes.len(), 8);
    let expected = [
        ("preview-desktop.png", 1440, 900, Locale::Zh, false),
        ("preview-desktop-dark.png", 1440, 900, Locale::Zh, true),
        ("preview-desktop-en.png", 1440, 900, Locale::En, false),
        ("preview-board.png", 1440, 900, Locale::Zh, false),
        ("preview-calendar.png", 1440, 900, Locale::Zh, false),
        ("preview-settings.png", 1440, 900, Locale::Zh, false),
        ("preview-tablet.png", 1100, 800, Locale::Zh, false),
        ("preview-mobile.png", 430, 932, Locale::Zh, false),
    ];
    for (scene, (file, w, h, locale, dark)) in scenes.iter().zip(expected) {
        assert_eq!(scene.file_name, file);
        assert_eq!((scene.width, scene.height), (w, h));
        assert_eq!(scene.locale, locale);
        assert_eq!(scene.dark, dark);
        assert_eq!(scene.nav, NavId::MyTasks);
        assert_eq!(
            locale_tag(scene.locale),
            match locale {
                Locale::Zh => "zh-CN",
                Locale::En => "en-US",
            }
        );
    }
    assert_eq!(scenes[3].view_mode, ViewMode::Board);
    assert_eq!(scenes[4].view_mode, ViewMode::Calendar);
    assert_eq!(scenes[4].calendar_mode, CalendarMode::Month);
    assert!(scenes[5].open_settings);
    assert!(!scenes[5].select_task);
    assert!(!scenes[6].select_task);
    assert!(!scenes[7].select_task);
}

#[test]
fn resolve_scenes_supports_aliases_dedup_and_canonical_order() {
    let requested = vec![
        "mobile".to_string(),
        "preview-desktop.png".to_string(),
        "desktop".to_string(),
        "preview-board".to_string(),
    ];
    let resolved = resolve_scenes(&requested).expect("valid aliases");
    let ids: Vec<&str> = resolved.iter().map(|scene| scene.id.as_str()).collect();
    assert_eq!(ids, vec!["desktop", "board", "mobile"]);

    assert_eq!(resolve_scenes(&[]).unwrap(), baseline_scenes());
    let err = resolve_scenes(&["nope".to_string()]).unwrap_err();
    assert!(err.contains("unknown screenshot scene"));
}

#[test]
fn size_and_date_parsing_rejects_invalid_values() {
    assert_eq!(parse_window_size("1440x900").unwrap(), (1440, 900));
    assert_eq!(parse_window_size("430X932").unwrap(), (430, 932));
    assert_eq!(parse_window_size("1100,800").unwrap(), (1100, 800));
    assert!(parse_window_size("1440").is_err());
    assert!(parse_window_size("0x900").is_err());
    assert!(parse_window_size("99999x900").is_err());

    assert_eq!(parse_today("2026-12-23").unwrap(), "2026-12-23");
    assert!(parse_today("2026-02-29").is_err());
    assert!(parse_today("2024-2-9").is_err());
}

#[test]
fn parse_options_disabled_without_screenshot_flag() {
    let args = vec!["--gallery".to_string()];
    assert_eq!(parse_options(&args).unwrap(), None);
}

#[test]
fn parse_options_applies_overrides_and_validates_flags() {
    let args: Vec<String> = [
        "--screenshot",
        "out/dir",
        "--scene",
        "board,calendar",
        "--today",
        "2026-12-25",
        "--size",
        "1280x800",
        "--locale",
        "en-US",
        "--theme",
        "dark",
        "--settle-ms",
        "1500",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    let opts = parse_options(&args).unwrap().expect("screenshot enabled");
    assert_eq!(opts.output_dir.to_string_lossy(), "out/dir");
    assert_eq!(opts.today, "2026-12-25");
    assert_eq!(opts.settle_ticks, 15);
    assert_eq!(opts.scenes.len(), 2);
    for scene in &opts.scenes {
        assert_eq!((scene.width, scene.height), (1280, 800));
        assert_eq!(scene.locale, Locale::En);
        assert!(scene.dark);
    }

    let defaults: Vec<String> = vec!["--screenshot=out".to_owned()];
    let default_opts = parse_options(&defaults).unwrap().unwrap();
    assert_eq!(default_opts.today, DEFAULT_SCREENSHOT_TODAY);
    assert_eq!(default_opts.scenes.len(), 8);

    for bad in [
        vec!["--screenshot"],
        vec!["--screenshot", "out", "--bogus"],
        vec!["--screenshot", "out", "--theme", "blue"],
        vec!["--screenshot", "out", "--today", "not-a-date"],
        vec!["--screenshot", "out", "--scene", "unknown"],
    ] {
        let bad_args: Vec<String> = bad.into_iter().map(str::to_owned).collect();
        assert!(
            parse_options(&bad_args).is_err(),
            "should reject {bad_args:?}"
        );
    }
}
