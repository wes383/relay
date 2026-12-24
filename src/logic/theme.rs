//! Theme preference resolution (from `theme.ts`).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemePreference {
    Light,
    Dark,
    System,
}

impl ThemePreference {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
            Self::System => "system",
        }
    }
}

pub const DEFAULT_THEME: ThemePreference = ThemePreference::System;

pub const THEME_PREFERENCES: [ThemePreference; 3] = [
    ThemePreference::Light,
    ThemePreference::Dark,
    ThemePreference::System,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolvedTheme {
    Light,
    Dark,
}

impl ResolvedTheme {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

pub fn normalize_theme(value: Option<&str>) -> Option<ThemePreference> {
    match value {
        Some("light") => Some(ThemePreference::Light),
        Some("dark") => Some(ThemePreference::Dark),
        Some("system") => Some(ThemePreference::System),
        _ => None,
    }
}

pub fn resolve_theme(preference: ThemePreference, system_prefers_dark: bool) -> ResolvedTheme {
    match preference {
        ThemePreference::System => {
            if system_prefers_dark {
                ResolvedTheme::Dark
            } else {
                ResolvedTheme::Light
            }
        }
        ThemePreference::Light => ResolvedTheme::Light,
        ThemePreference::Dark => ResolvedTheme::Dark,
    }
}
