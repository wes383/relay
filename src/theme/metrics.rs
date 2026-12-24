//! Layout metrics derived from `globals.css` and the shadcn/ui primitives.

// Radius scale: `--radius: 0.75rem` (12 px) with globals.css multipliers.
pub const RADIUS: f32 = 12.0;
pub const RADIUS_SM: f32 = 7.2;
pub const RADIUS_MD: f32 = 9.6;
pub const RADIUS_LG: f32 = 12.0;
pub const RADIUS_XL: f32 = 16.8;
pub const RADIUS_2XL: f32 = 21.6;
pub const RADIUS_3XL: f32 = 26.4;
pub const RADIUS_4XL: f32 = 31.2;
pub const RADIUS_PILL: f32 = 999.0;

// Component-specific radii (px values in shadcn/ui sources).
pub const RADIUS_CHECKBOX: f32 = 4.0;
pub const RADIUS_KBD: f32 = 6.0;
pub const RADIUS_MENU_ITEM: f32 = 7.0;
pub const RADIUS_TOAST: f32 = 14.0;
pub const RADIUS_TOAST_ACTION: f32 = 8.0;
pub const RADIUS_CARD: f32 = 16.0;

// Font sizes (px) and line heights (px) from Tailwind defaults.
pub const FONT_XS: f32 = 12.0;
pub const FONT_SM: f32 = 14.0;
pub const FONT_BASE: f32 = 16.0;
pub const FONT_LG: f32 = 18.0;
pub const FONT_XL: f32 = 20.0;

pub const LINE_XS: f32 = 16.0;
pub const LINE_SM: f32 = 20.0;
pub const LINE_BASE: f32 = 24.0;
pub const LINE_LG: f32 = 28.0;

// Control heights (Tailwind h-* scale).
pub const CONTROL_XS: f32 = 24.0;
pub const CONTROL_SM: f32 = 28.0;
pub const CONTROL_MD: f32 = 32.0;
pub const CONTROL_LG: f32 = 36.0;
pub const CONTROL_INPUT_MOBILE: f32 = 36.0;
pub const CONTROL_PUBLIC_TOUCH: f32 = 36.0;

// Icon sizes.
pub const ICON_XS: f32 = 12.0;
pub const ICON_SM: f32 = 14.0;
pub const ICON_MD: f32 = 16.0;
pub const ICON_LG: f32 = 20.0;

// Spacing scale (Tailwind 4 px unit).
pub const SPACE_0_5: f32 = 2.0;
pub const SPACE_1: f32 = 4.0;
pub const SPACE_1_5: f32 = 6.0;
pub const SPACE_2: f32 = 8.0;
pub const SPACE_2_5: f32 = 10.0;
pub const SPACE_3: f32 = 12.0;
pub const SPACE_3_5: f32 = 14.0;
pub const SPACE_4: f32 = 16.0;
pub const SPACE_5: f32 = 20.0;
pub const SPACE_6: f32 = 24.0;
pub const SPACE_8: f32 = 32.0;

// Common fixed dimensions.
pub const OVERLAY_BACKDROP_ALPHA: f32 = 0.12;
pub const DIALOG_MAX_WIDTH: f32 = 384.0;
pub const DIALOG_BODY_MAX_HEIGHT: f32 = 360.0;
pub const SHEET_DEFAULT_WIDTH: f32 = 384.0;
pub const TOAST_MAX_WIDTH: f32 = 356.0;
pub const TOAST_MIN_HEIGHT: f32 = 52.0;
pub const TEXTAREA_MIN_HEIGHT: f32 = 80.0;
pub const CHECKBOX_SIZE: f32 = 16.0;
pub const AVATAR_SM: f32 = 24.0;
pub const AVATAR_MD: f32 = 32.0;
pub const AVATAR_LG: f32 = 40.0;

// Focus ring: 3 px translucent ring (shadcn `focus-visible:ring-3`).
pub const FOCUS_RING_WIDTH: f32 = 3.0;
pub const FOCUS_RING_ALPHA: f32 = 0.5;
