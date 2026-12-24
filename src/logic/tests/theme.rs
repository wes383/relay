use crate::logic::theme::{
    DEFAULT_THEME, ResolvedTheme, THEME_PREFERENCES, ThemePreference, normalize_theme,
    resolve_theme,
};

// web test: "默认跟随系统"
#[test]
fn default_follows_system() {
    assert_eq!(DEFAULT_THEME, ThemePreference::System);
}

// web test: "选项与规范化"
#[test]
fn options_and_normalization() {
    assert_eq!(
        THEME_PREFERENCES,
        [
            ThemePreference::Light,
            ThemePreference::Dark,
            ThemePreference::System
        ]
    );
    assert_eq!(normalize_theme(Some("light")), Some(ThemePreference::Light));
    assert_eq!(normalize_theme(Some("dark")), Some(ThemePreference::Dark));
    assert_eq!(
        normalize_theme(Some("system")),
        Some(ThemePreference::System)
    );
    assert_eq!(normalize_theme(Some("sepia")), None);
    assert_eq!(normalize_theme(None), None);
}

// web test: "具体主题不随系统变化，跟随系统时按系统偏好解析"
#[test]
fn explicit_theme_ignores_system_and_system_follows_preference() {
    assert_eq!(
        resolve_theme(ThemePreference::Light, true),
        ResolvedTheme::Light
    );
    assert_eq!(
        resolve_theme(ThemePreference::Light, false),
        ResolvedTheme::Light
    );
    assert_eq!(
        resolve_theme(ThemePreference::Dark, true),
        ResolvedTheme::Dark
    );
    assert_eq!(
        resolve_theme(ThemePreference::Dark, false),
        ResolvedTheme::Dark
    );
    assert_eq!(
        resolve_theme(ThemePreference::System, true),
        ResolvedTheme::Dark
    );
    assert_eq!(
        resolve_theme(ThemePreference::System, false),
        ResolvedTheme::Light
    );
}
