//! Pure workspace layout helpers: responsive tiers, panel sizes, and resize math.

pub const SIDEBAR_MIN_WIDTH: u16 = 208;
pub const SIDEBAR_MAX_WIDTH: u16 = 340;
pub const SIDEBAR_DEFAULT_WIDTH: u16 = 224;
/// Collapsing the desktop sidebar hides it entirely (no icon rail), so it
/// occupies no horizontal space; expansion uses the title bar toggle or a
/// rightward drag on the collapsed left-edge resize handle.
pub const SIDEBAR_COLLAPSED_WIDTH: u16 = 0;
/// Web `SIDEBAR_DRAG_TOGGLE_THRESHOLD`: overdrag distance that toggles collapse.
pub const SIDEBAR_DRAG_TOGGLE_THRESHOLD: f32 = 64.0;
/// Hit width of the sidebar resize handle overlay.
pub const SIDEBAR_HANDLE_HIT_WIDTH: f32 = 8.0;

pub const INSPECTOR_MIN_WIDTH: u16 = 280;
pub const INSPECTOR_MAX_WIDTH: u16 = 520;
pub const INSPECTOR_DEFAULT_WIDTH: u16 = 336;

/// Mirrors the web breakpoints: `min-[1280px]` docked inspector, `lg` (1024)
/// two-column layout, and `sm` (640) card chrome / page padding.
pub const DESKTOP_MIN_WIDTH: f32 = 1280.0;
pub const COMPACT_MIN_WIDTH: f32 = 1024.0;
pub const CARD_MIN_WIDTH: f32 = 640.0;

/// Vertical inset of the sidebar resize indicator line (web `top/bottom: 26px`).
pub const SIDEBAR_HANDLE_INSET: f32 = 26.0;
/// Top/bottom alpha fade of the sidebar indicator line (web mask `10px`).
pub const SIDEBAR_HANDLE_FADE: f32 = 10.0;

/// Web board column widths: `w-[258px] xl:w-[272px]`.
pub const fn board_column_width(window_width: f32) -> f32 {
    if window_width >= DESKTOP_MIN_WIDTH {
        272.0
    } else {
        258.0
    }
}

/// Card width inside a board column after column border/padding and scroll padding.
pub const fn board_card_width(window_width: f32) -> f32 {
    board_column_width(window_width) - 24.0
}

/// Horizontal board rail inset: `w-3 sm:w-6 lg:w-7`.
pub const fn board_rail_padding(window_width: f32) -> f32 {
    if window_width >= COMPACT_MIN_WIDTH {
        28.0
    } else if window_width >= CARD_MIN_WIDTH {
        24.0
    } else {
        12.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutTier {
    Desktop,
    Compact,
    Narrow,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OuterPadding {
    pub top: f32,
    pub bottom: f32,
    pub left: f32,
    pub right: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResizeTarget {
    Sidebar,
    Inspector,
}

pub const fn layout_tier(window_width: f32) -> LayoutTier {
    if window_width >= DESKTOP_MIN_WIDTH {
        LayoutTier::Desktop
    } else if window_width >= COMPACT_MIN_WIDTH {
        LayoutTier::Compact
    } else {
        LayoutTier::Narrow
    }
}

pub const fn sidebar_visible(tier: LayoutTier) -> bool {
    matches!(tier, LayoutTier::Desktop | LayoutTier::Compact)
}

pub const fn inspector_docked(tier: LayoutTier) -> bool {
    matches!(tier, LayoutTier::Desktop)
}

/// Outer padding around the right content card. Web classes:
/// `p-0 sm:p-2 lg:py-2.5 lg:pl-0 lg:pr-2.5`. When the desktop sidebar is
/// collapsed it occupies no space, so the card keeps the same inset on the
/// left as on the right instead of hugging the window edge.
pub const fn outer_padding(window_width: f32, sidebar_collapsed: bool) -> OuterPadding {
    if window_width >= COMPACT_MIN_WIDTH {
        OuterPadding {
            top: 10.0,
            bottom: 10.0,
            left: if sidebar_collapsed { 10.0 } else { 0.0 },
            right: 10.0,
        }
    } else if window_width >= CARD_MIN_WIDTH {
        OuterPadding {
            top: 8.0,
            bottom: 8.0,
            left: 8.0,
            right: 8.0,
        }
    } else {
        OuterPadding {
            top: 0.0,
            bottom: 0.0,
            left: 0.0,
            right: 0.0,
        }
    }
}

/// `sm:` and above gives the right panel its 1 px border, 16 px radius and shadow.
pub const fn card_chrome(window_width: f32) -> bool {
    window_width >= CARD_MIN_WIDTH
}

pub const fn clamp_sidebar_width(width: u16) -> u16 {
    if width < SIDEBAR_MIN_WIDTH {
        SIDEBAR_MIN_WIDTH
    } else if width > SIDEBAR_MAX_WIDTH {
        SIDEBAR_MAX_WIDTH
    } else {
        width
    }
}

pub const fn clamp_inspector_width(width: u16) -> u16 {
    if width < INSPECTOR_MIN_WIDTH {
        INSPECTOR_MIN_WIDTH
    } else if width > INSPECTOR_MAX_WIDTH {
        INSPECTOR_MAX_WIDTH
    } else {
        width
    }
}

/// Width available to the content panel inside the right card, after sidebar,
/// outer padding, card border, and (when docked) the inspector.
pub fn content_panel_width(
    window_width: f32,
    sidebar_collapsed: bool,
    sidebar_width: u16,
    inspector_width: Option<u16>,
) -> f32 {
    let tier = layout_tier(window_width);
    let sidebar = if sidebar_visible(tier) {
        effective_sidebar_width(sidebar_collapsed, sidebar_width)
    } else {
        0.0
    };
    let outer = outer_padding(window_width, sidebar_collapsed);
    let borders = if card_chrome(window_width) { 2.0 } else { 0.0 };
    let inspector = if inspector_docked(tier) {
        inspector_width.map_or(0.0, |width| f32::from(clamp_inspector_width(width)))
    } else {
        0.0
    };
    (window_width - sidebar - outer.left - outer.right - borders - inspector).max(0.0)
}

pub fn effective_sidebar_width(collapsed: bool, width: u16) -> f32 {
    if collapsed {
        f32::from(SIDEBAR_COLLAPSED_WIDTH)
    } else {
        f32::from(clamp_sidebar_width(width))
    }
}

/// Left offset of the sidebar resize handle. Expanded: centered on the
/// sidebar's right edge (the right card's left border). Collapsed: centered on
/// the card's left border just inside the window's left edge, so dragging the
/// left edge right past the overdrag threshold expands the sidebar.
pub fn sidebar_handle_left(collapsed: bool, window_width: f32, sidebar_width: u16) -> f32 {
    let anchor = if collapsed {
        outer_padding(window_width, true).left
    } else {
        effective_sidebar_width(false, sidebar_width)
    };
    (anchor - SIDEBAR_HANDLE_HIT_WIDTH / 2.0).max(0.0)
}

/// Converts a pointer x-position into the next panel width. Sidebar handles sit
/// on the panel's right edge; inspector handles sit on its left edge.
pub fn resized_width(target: ResizeTarget, start_width: u16, start_x: f32, current_x: f32) -> u16 {
    let (delta, min, max) = match target {
        ResizeTarget::Sidebar => (current_x - start_x, SIDEBAR_MIN_WIDTH, SIDEBAR_MAX_WIDTH),
        ResizeTarget::Inspector => (
            start_x - current_x,
            INSPECTOR_MIN_WIDTH,
            INSPECTOR_MAX_WIDTH,
        ),
    };
    let raw = (f32::from(start_width) + delta).round();
    if raw <= f32::from(min) {
        min
    } else if raw >= f32::from(max) {
        max
    } else {
        raw as u16
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarOverdrag {
    Collapse,
    Expand,
}

/// Sidebar overdrag toggles, matching Web `ResizeHandle.onOverdrag`:
/// dragging from the minimum expanded width 64 px left collapses the sidebar,
/// and a collapsed sidebar overdragged 64 px right expands it.
pub fn sidebar_overdrag(
    collapsed: bool,
    start_width: u16,
    start_x: f32,
    current_x: f32,
) -> Option<SidebarOverdrag> {
    let delta = current_x - start_x;
    if collapsed {
        return (delta >= SIDEBAR_DRAG_TOGGLE_THRESHOLD).then_some(SidebarOverdrag::Expand);
    }
    if start_width > SIDEBAR_MIN_WIDTH {
        return None;
    }
    let raw = f32::from(start_width) + delta;
    let min = f32::from(SIDEBAR_MIN_WIDTH);
    (raw < min && min - raw >= SIDEBAR_DRAG_TOGGLE_THRESHOLD).then_some(SidebarOverdrag::Collapse)
}
