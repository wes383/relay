//! Elevation shadow tokens (colors, vertical offsets, and blur radii).
//!
//! Every shadow rendered by `src/ui/` comes from here so `view()` and style
//! closures never embed ad-hoc hex literals or `Color::from_rgba` shadow colors.
//! Values mirror the Web `box-shadow` / overlay elevation tokens bit-for-bit.

use iced::{Color, Shadow, Vector};

use super::rgba;

/// Tailwind zinc-900 (`#18181b`) ink used by neutral Web box-shadows.
pub const SHADOW_INK_HEX: u32 = 0x18181b;

/// Shared neutral shadow ink (`#18181b`) at the given opacity.
pub const fn shadow_ink(alpha: f32) -> Color {
    rgba(SHADOW_INK_HEX, alpha)
}

/// Pure black shadow color at the given opacity.
pub const fn shadow_black(alpha: f32) -> Color {
    rgba(0x000000, alpha)
}

fn shadow(color: Color, offset_y: f32, blur: f32) -> Shadow {
    Shadow {
        color,
        offset: Vector::new(0.0, offset_y),
        blur_radius: blur,
    }
}

/// Scales a shadow's alpha by a group-fade factor (1.0 leaves it untouched).
pub fn fade(shadow: Shadow, factor: f32) -> Shadow {
    if factor >= 1.0 {
        return shadow;
    }
    Shadow {
        color: Color {
            a: (shadow.color.a * factor.clamp(0.0, 1.0)).clamp(0.0, 1.0),
            ..shadow.color
        },
        ..shadow
    }
}

/// Tooltip elevation (`0 6px 18px` with 16% ink).
pub fn tooltip() -> Shadow {
    shadow(shadow_ink(0.16), 6.0, 18.0)
}

/// Toast card elevation (`0 10px 24px`, black 50% in dark mode, ink 18% in light).
pub fn toast(dark: bool) -> Shadow {
    let color = if dark {
        shadow_black(0.5)
    } else {
        shadow_ink(0.18)
    };
    shadow(color, 10.0, 24.0)
}

/// Settings `Select` dropdown panel shadow (`0 8px 24px`).
pub fn select_menu(dark: bool) -> Shadow {
    shadow(shadow_black(if dark { 0.45 } else { 0.14 }), 8.0, 24.0)
}

/// Context menu panel shadow (`0 8px 24px`).
pub fn context_menu(dark: bool) -> Shadow {
    shadow(shadow_ink(if dark { 0.45 } else { 0.24 }), 8.0, 24.0)
}

/// Date picker panel shadow (`0 6px 18px`); keeps the historical light-mode
/// `0.094 / 0.106` channel rounding so static pixels do not shift.
pub fn date_panel(dark: bool) -> Shadow {
    let color = if dark {
        shadow_black(0.45)
    } else {
        Color::from_rgba(0.094, 0.094, 0.106, 0.18)
    };
    shadow(color, 6.0, 18.0)
}

/// Right sheet panel inside overlay modals (`0 10px 30px`).
pub fn sheet_panel(dark: bool) -> Shadow {
    shadow(shadow_black(if dark { 0.45 } else { 0.12 }), 10.0, 30.0)
}

/// Floating popover and menu panel (`0 6px 18px`).
pub fn floating_panel(dark: bool) -> Shadow {
    shadow(shadow_black(if dark { 0.45 } else { 0.12 }), 6.0, 18.0)
}

/// Slide-over side sheets (mobile navigation and inspector sheet, `0 12px 40px`).
pub fn side_sheet(dark: bool) -> Shadow {
    shadow(shadow_ink(if dark { 0.45 } else { 0.12 }), 12.0, 40.0)
}

/// Window chrome 1 px separator shadow (`0 1px 2px` at 2% ink).
pub fn card_chrome() -> Shadow {
    shadow(shadow_ink(0.02), 1.0, 2.0)
}

/// Calendar event chip resting / hover elevation.
pub fn calendar_chip(hovered: bool) -> Shadow {
    if hovered {
        shadow(shadow_ink(0.08), 2.0, 6.0)
    } else {
        shadow(shadow_ink(0.04), 1.0, 2.0)
    }
}

/// Unscheduled-tasks floating popover shadow (`0 10px 24px` at 24% ink).
pub fn unscheduled_panel() -> Shadow {
    shadow(shadow_ink(0.24), 10.0, 24.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shadow_ink_matches_exact_24_24_27_channels() {
        let c = shadow_ink(0.16);
        let expected = Color::from_rgba(24.0 / 255.0, 24.0 / 255.0, 27.0 / 255.0, 0.16);
        assert_eq!(c, expected);
    }

    #[test]
    fn fixed_tokens_preserve_geometry_and_opacity() {
        assert_eq!(tooltip().offset, Vector::new(0.0, 6.0));
        assert_eq!(tooltip().blur_radius, 18.0);
        assert_eq!(toast(true).color, shadow_black(0.5));
        assert_eq!(toast(false).color, shadow_ink(0.18));
        assert_eq!(select_menu(false).color, shadow_black(0.14));
        assert_eq!(context_menu(false).color, shadow_ink(0.24));
        assert_eq!(side_sheet(true).offset, Vector::new(0.0, 12.0));
        assert_eq!(side_sheet(true).blur_radius, 40.0);
        assert_eq!(calendar_chip(true).color, shadow_ink(0.08));
        assert_eq!(calendar_chip(false).color, shadow_ink(0.04));
        assert_eq!(date_panel(false).color.a, 0.18);
    }

    #[test]
    fn fade_scales_shadow_alpha_and_keeps_geometry() {
        let base = context_menu(false);
        assert_eq!(fade(base, 1.0), base);
        let half = fade(base, 0.5);
        assert_eq!(half.color.a, 0.12);
        assert_eq!(half.offset, base.offset);
        assert_eq!(half.blur_radius, base.blur_radius);
    }
}
