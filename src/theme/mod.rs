//! Relay design system: palettes, metrics, and bundled fonts.
//!
//! Tokens are ported from `src/app/globals.css` (light and dark), with spacing
//! and control metrics following the shadcn/ui components used by the web app.

mod fade;
mod icon;
mod metrics;
mod palette;
pub mod shadow;
mod system;

pub use fade::{faded, scale_alpha};
pub use icon::{ICON_PIXELS, ICON_PIXELS_RGBA, window_icon};

pub use system::detect_initial_mode as initial_system_mode;

pub use metrics::*;
pub use palette::{InkScale, Palette, palette};

pub use crate::logic::theme::{
    DEFAULT_THEME, ResolvedTheme, THEME_PREFERENCES, ThemePreference, normalize_theme,
    resolve_theme, resolve_theme as resolve,
};

use iced::font::{Family, Weight};
use iced::{Color, Font, Theme};

pub const INTER_REGULAR: &[u8] = include_bytes!("../../assets/fonts/Inter-Regular.ttf");
pub const INTER_MEDIUM: &[u8] = include_bytes!("../../assets/fonts/Inter-Medium.ttf");
pub const INTER_SEMIBOLD: &[u8] = include_bytes!("../../assets/fonts/Inter-SemiBold.ttf");
pub const INTER_BOLD: &[u8] = include_bytes!("../../assets/fonts/Inter-Bold.ttf");
pub const RELAY_WORDMARK_MEDIUM: &[u8] =
    include_bytes!("../../assets/fonts/RelayWordmark-Geist-Medium.ttf");

pub fn font(weight: Weight) -> Font {
    Font {
        family: Family::Name("Inter"),
        weight,
        ..Font::DEFAULT
    }
}

pub fn default_font() -> Font {
    font(Weight::Normal)
}

pub fn brand_font() -> Font {
    Font {
        family: Family::Name("Geist"),
        weight: Weight::Medium,
        ..Font::DEFAULT
    }
}

/// Light/dark `iced::Theme` cached once per process and cloned per call so the
/// app view does not rebuild the custom palette every frame.
pub fn theme(dark: bool) -> Theme {
    static LIGHT: std::sync::OnceLock<Theme> = std::sync::OnceLock::new();
    static DARK: std::sync::OnceLock<Theme> = std::sync::OnceLock::new();
    let slot = if dark { &DARK } else { &LIGHT };
    slot.get_or_init(|| build_theme(dark)).clone()
}

fn build_theme(dark: bool) -> Theme {
    let p = palette(dark);
    let name = if dark { "Relay Dark" } else { "Relay Light" };
    Theme::custom(
        name,
        iced::theme::Palette {
            background: p.canvas,
            text: p.foreground,
            primary: p.primary,
            success: rgb(0x16a34a),
            warning: rgb(0xd97706),
            danger: p.danger_solid,
        },
    )
}

/// Same palette as [`theme`], but with a transparent window clear color so a
/// transparent popup window can draw its own rounded, shadowed card.
pub fn transparent_theme(dark: bool) -> Theme {
    static LIGHT: std::sync::OnceLock<Theme> = std::sync::OnceLock::new();
    static DARK: std::sync::OnceLock<Theme> = std::sync::OnceLock::new();
    let slot = if dark { &DARK } else { &LIGHT };
    slot.get_or_init(|| {
        let p = palette(dark);
        let name = if dark {
            "Relay Dark Transparent"
        } else {
            "Relay Light Transparent"
        };
        Theme::custom(
            name,
            iced::theme::Palette {
                background: Color::TRANSPARENT,
                text: p.foreground,
                primary: p.primary,
                success: rgb(0x16a34a),
                warning: rgb(0xd97706),
                danger: p.danger_solid,
            },
        )
    })
    .clone()
}

pub const fn rgb(hex: u32) -> Color {
    Color::from_rgba(
        ((hex >> 16) & 0xff) as f32 / 255.0,
        ((hex >> 8) & 0xff) as f32 / 255.0,
        (hex & 0xff) as f32 / 255.0,
        1.0,
    )
}

pub const fn rgba(hex: u32, alpha: f32) -> Color {
    Color::from_rgba(
        ((hex >> 16) & 0xff) as f32 / 255.0,
        ((hex >> 8) & 0xff) as f32 / 255.0,
        (hex & 0xff) as f32 / 255.0,
        alpha,
    )
}

/// Linearly blends two opaque colors; useful for hover and disabled tints.
pub fn mix(from: Color, to: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color {
        r: from.r + (to.r - from.r) * t,
        g: from.g + (to.g - from.g) * t,
        b: from.b + (to.b - from.b) * t,
        a: from.a + (to.a - from.a) * t,
    }
}

/// Returns a copy of `color` with the given alpha component.
pub fn alpha(color: Color, a: f32) -> Color {
    Color { a, ..color }
}

#[cfg(test)]
mod tests {
    use super::*;

    // web token: "globals.css :root primary / canvas"
    #[test]
    fn light_palette_matches_css_tokens() {
        let p = palette(false);
        assert!(!p.dark);
        assert_eq!(p.canvas, rgb(0xf6f6f6));
        assert_eq!(p.background, rgb(0xffffff));
        assert_eq!(p.foreground, rgb(0x18181b));
        assert_eq!(p.primary, rgb(0x18181b));
        assert_eq!(p.primary_foreground, rgb(0xffffff));
        assert_eq!(p.border, rgb(0xe4e4e7));
        assert_eq!(p.input, rgb(0xd4d4d8));
        assert_eq!(p.destructive, rgb(0xb91c1c));
        assert_eq!(p.ink.c950, rgb(0x18181b));
        assert_eq!(p.p1, rgb(0xdc2626));
        assert_eq!(p.p2_strong, rgb(0xc2410c));
        assert_eq!(p.p3_soft, rgb(0xeff6ff));
        assert_eq!(p.selection, rgba(0x18181b, 0.12));
        assert_eq!(p.scrollbar, rgba(0x18181b, 0.16));
        assert_eq!(p.focus_ring, rgba(0x18181b, 0.26));
    }

    // web token: "globals.css .dark"
    #[test]
    fn dark_palette_matches_css_tokens() {
        let p = palette(true);
        assert!(p.dark);
        assert_eq!(p.canvas, rgb(0x0c0c0e));
        assert_eq!(p.background, rgb(0x18181b));
        assert_eq!(p.foreground, rgb(0xf4f4f5));
        assert_eq!(p.primary, rgb(0xf4f4f5));
        assert_eq!(p.primary_foreground, rgb(0x18181b));
        assert_eq!(p.border, rgb(0x3e3e46));
        assert_eq!(p.input, rgb(0x50505a));
        assert_eq!(p.destructive, rgb(0xf87171));
        assert_eq!(p.ink.c950, rgb(0xf4f4f5));
        assert_eq!(p.p1, rgb(0xf87171));
        assert_eq!(p.p2_strong, rgb(0xfdba74));
        assert_eq!(p.p3_soft, rgb(0x17263f));
        assert_eq!(p.selection, rgba(0xf4f4f5, 0.18));
        assert_eq!(p.scrollbar, rgba(0xf4f4f5, 0.2));
        assert_eq!(p.focus_ring, rgba(0xf4f4f5, 0.4));
    }

    #[test]
    fn radius_scale_follows_root_radius() {
        assert_eq!(RADIUS, 12.0);
        assert_eq!(RADIUS_SM, 7.2);
        assert_eq!(RADIUS_MD, 9.6);
        assert_eq!(RADIUS_LG, 12.0);
        assert_eq!(RADIUS_XL, 16.8);
        assert_eq!(RADIUS_2XL, 21.6);
        assert_eq!(RADIUS_3XL, 26.4);
        assert_eq!(RADIUS_4XL, 31.2);
    }

    #[test]
    fn theme_preference_resolution_matches_web() {
        assert_eq!(DEFAULT_THEME, ThemePreference::System);
        assert_eq!(
            resolve_theme(ThemePreference::System, false),
            ResolvedTheme::Light
        );
        assert_eq!(
            resolve_theme(ThemePreference::System, true),
            ResolvedTheme::Dark
        );
        assert_eq!(
            resolve_theme(ThemePreference::Light, true),
            ResolvedTheme::Light
        );
        assert_eq!(
            resolve_theme(ThemePreference::Dark, false),
            ResolvedTheme::Dark
        );
    }
}
