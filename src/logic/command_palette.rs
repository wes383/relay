//! Command palette geometry and selection scroll math.

pub const PALETTE_WIDTH: f32 = 460.0;
pub const PALETTE_MAX_LIST_HEIGHT: f32 = 320.0;
pub const PALETTE_EDGE: f32 = 16.0;
pub const PALETTE_INPUT_CHROME: f32 = 40.0;
pub const PALETTE_TOP_RATIO: f32 = 0.25;
pub const PALETTE_LIST_PADDING: f32 = 4.0;
pub const PALETTE_GROUP_PADDING: f32 = 4.0;
pub const PALETTE_HEADING_HEIGHT: f32 = 28.0;
pub const PALETTE_ITEM_HEIGHT: f32 = 34.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PaletteGeometry {
    pub width: f32,
    pub top: f32,
    pub list_max_height: f32,
}

/// Computes panel width, top offset (a quarter of the window, slightly above
/// the web's one-third position so a tall result list still reads as upper),
/// and the list height cap so the panel stays inside the viewport.
pub fn palette_geometry(window_width: f32, window_height: f32) -> PaletteGeometry {
    let width = PALETTE_WIDTH.min((window_width - PALETTE_EDGE * 2.0).max(0.0));
    let top = (window_height * PALETTE_TOP_RATIO).max(PALETTE_EDGE);
    let available = window_height - top - PALETTE_EDGE - PALETTE_INPUT_CHROME;
    let list_max_height = PALETTE_MAX_LIST_HEIGHT.min(available.max(0.0));
    PaletteGeometry {
        width,
        top,
        list_max_height,
    }
}

/// Returns the scroll offset needed to keep `selected` visible, moving as
/// little as possible from `current`, and clamped to the scrollable range.
pub fn list_scroll_offset(
    list_max_height: f32,
    item_count: usize,
    selected: usize,
    current: f32,
) -> f32 {
    if item_count == 0 {
        return 0.0;
    }
    let viewport = (list_max_height - PALETTE_LIST_PADDING * 2.0).max(0.0);
    if viewport <= 0.0 {
        return 0.0;
    }
    let content_height = PALETTE_GROUP_PADDING * 2.0
        + PALETTE_HEADING_HEIGHT
        + item_count as f32 * PALETTE_ITEM_HEIGHT;
    let max_offset = (content_height - viewport).max(0.0);
    let index = selected.min(item_count - 1);
    let item_top =
        PALETTE_GROUP_PADDING + PALETTE_HEADING_HEIGHT + index as f32 * PALETTE_ITEM_HEIGHT;
    let item_bottom = item_top + PALETTE_ITEM_HEIGHT;
    let offset = current.clamp(0.0, max_offset);
    let next = if item_bottom <= viewport {
        0.0
    } else if item_top < offset {
        item_top
    } else if item_bottom > offset + viewport {
        item_bottom - viewport
    } else {
        offset
    };
    next.clamp(0.0, max_offset)
}
