//! Group-fade support for floating panels.
//!
//! Iced 0.14 has no group-opacity layer transform, so menus and popovers fade
//! by deriving a palette whose alpha channels are scaled by the animation
//! progress. Floating panel styles multiply their shadow alpha by `Palette.fade`
//! so elevation fades together with the surface.

use iced::Color;

use super::{InkScale, Palette};

fn fade(color: Color, factor: f32) -> Color {
    Color {
        a: (color.a * factor).clamp(0.0, 1.0),
        ..color
    }
}

fn fade_ink(ink: InkScale, factor: f32) -> InkScale {
    InkScale {
        c50: fade(ink.c50, factor),
        c100: fade(ink.c100, factor),
        c150: fade(ink.c150, factor),
        c200: fade(ink.c200, factor),
        c250: fade(ink.c250, factor),
        c300: fade(ink.c300, factor),
        c400: fade(ink.c400, factor),
        c500: fade(ink.c500, factor),
        c600: fade(ink.c600, factor),
        c700: fade(ink.c700, factor),
        c750: fade(ink.c750, factor),
        c800: fade(ink.c800, factor),
        c850: fade(ink.c850, factor),
        c900: fade(ink.c900, factor),
        c950: fade(ink.c950, factor),
    }
}

/// Returns a copy of `p` whose colors are multiplied by `factor` (0..1).
///
/// A factor of 1.0 returns the palette unchanged so resting frames match the
/// base palette bit-for-bit.
pub fn faded(p: &Palette, factor: f32) -> Palette {
    if factor >= 1.0 {
        return *p;
    }
    let factor = factor.clamp(0.0, 1.0);
    Palette {
        fade: p.fade * factor,
        canvas: fade(p.canvas, factor),
        white: fade(p.white, factor),
        background: fade(p.background, factor),
        foreground: fade(p.foreground, factor),
        card: fade(p.card, factor),
        card_foreground: fade(p.card_foreground, factor),
        popover: fade(p.popover, factor),
        popover_foreground: fade(p.popover_foreground, factor),
        primary: fade(p.primary, factor),
        primary_foreground: fade(p.primary_foreground, factor),
        secondary: fade(p.secondary, factor),
        secondary_foreground: fade(p.secondary_foreground, factor),
        muted: fade(p.muted, factor),
        muted_foreground: fade(p.muted_foreground, factor),
        accent: fade(p.accent, factor),
        accent_foreground: fade(p.accent_foreground, factor),
        destructive: fade(p.destructive, factor),
        destructive_strong: fade(p.destructive_strong, factor),
        border: fade(p.border, factor),
        input: fade(p.input, factor),
        ring: fade(p.ring, factor),
        ink: fade_ink(p.ink, factor),
        line_subtle: fade(p.line_subtle, factor),
        danger_solid: fade(p.danger_solid, factor),
        danger_solid_hover: fade(p.danger_solid_hover, factor),
        danger_foreground: fade(p.danger_foreground, factor),
        danger_line: fade(p.danger_line, factor),
        danger_line_hover: fade(p.danger_line_hover, factor),
        p1: fade(p.p1, factor),
        p1_soft: fade(p.p1_soft, factor),
        p2: fade(p.p2, factor),
        p2_strong: fade(p.p2_strong, factor),
        p2_soft: fade(p.p2_soft, factor),
        p3: fade(p.p3, factor),
        p3_strong: fade(p.p3_strong, factor),
        p3_soft: fade(p.p3_soft, factor),
        sidebar: fade(p.sidebar, factor),
        sidebar_foreground: fade(p.sidebar_foreground, factor),
        sidebar_primary: fade(p.sidebar_primary, factor),
        sidebar_primary_foreground: fade(p.sidebar_primary_foreground, factor),
        sidebar_accent: fade(p.sidebar_accent, factor),
        sidebar_accent_foreground: fade(p.sidebar_accent_foreground, factor),
        sidebar_border: fade(p.sidebar_border, factor),
        sidebar_ring: fade(p.sidebar_ring, factor),
        charts: [
            fade(p.charts[0], factor),
            fade(p.charts[1], factor),
            fade(p.charts[2], factor),
            fade(p.charts[3], factor),
            fade(p.charts[4], factor),
        ],
        scrollbar: fade(p.scrollbar, factor),
        scrollbar_hover: fade(p.scrollbar_hover, factor),
        focus_ring: fade(p.focus_ring, factor),
        selection: fade(p.selection, factor),
        backdrop: fade(p.backdrop, factor),
        ..*p
    }
}

/// Scales an existing color's alpha by `factor`, preserving its current alpha.
///
/// Unlike `theme::alpha` (which replaces alpha), this keeps a palette that is
/// already group-faded translucent when a style applies an extra opacity such
/// as disabled text. For opaque colors it is identical to `theme::alpha`.
pub fn scale_alpha(color: Color, factor: f32) -> Color {
    fade(color, factor)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::palette;

    #[test]
    fn faded_at_full_factor_is_identity() {
        let light = palette(false);
        let dark = palette(true);
        assert_eq!(faded(&light, 1.0), light);
        assert_eq!(faded(&dark, 1.0), dark);
        assert_eq!(faded(&light, 1.5), light);
    }

    #[test]
    fn faded_scales_every_alpha_and_preserves_rgb() {
        let light = palette(false);
        let half = faded(&light, 0.5);
        assert_eq!(half.fade, 0.5);
        assert_eq!(half.popover.a, 0.5);
        assert_eq!(half.popover.r, light.popover.r);
        assert_eq!(half.ink.c900.a, 0.5);
        assert_eq!(half.ink.c900.r, light.ink.c900.r);
        assert_eq!(half.charts[0].a, 0.5);
        assert!((half.backdrop.a - light.backdrop.a * 0.5).abs() < 1.0e-6);
        assert_eq!(faded(&half, 0.5).popover.a, 0.25);
    }

    #[test]
    fn scale_alpha_multiplies_existing_alpha() {
        let light = palette(false);
        let dim = faded(&light, 0.5).ink.c900;
        assert_eq!(scale_alpha(dim, 0.45).a, 0.225);
        assert_eq!(
            scale_alpha(light.ink.c900, 0.45),
            crate::theme::alpha(light.ink.c900, 0.45)
        );
    }
}
