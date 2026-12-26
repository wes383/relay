//! Themed base controls built on iced_widget primitives.

mod style;

mod button;
mod checkbox;
mod chevron;
mod cursor_override;
mod display;
mod ellipsis_text;
mod hover_area;
mod hover_intent;
mod hover_select;
mod ignore_input;
mod input;
mod motion;
mod pointer_area;
mod press_surface;
mod progress;
mod resize_handle;
mod reveal_height;
mod reveal_width;
mod right_click_area;
mod rounded_border;
mod switch;
mod tooltip;
mod translate;

pub use button::{ButtonSize, ButtonVariant, button, button_content};
pub use checkbox::{checkbox, checkbox_only};
pub(crate) use chevron::rotating_chevron;
pub(crate) use cursor_override::cursor_override;
pub use display::{AvatarSize, BadgeVariant, avatar, badge, kbd};
pub use ellipsis_text::ellipsis_text;
pub(crate) use ellipsis_text::measure_width;
pub use hover_area::hover_area;
pub(crate) use hover_intent::hover_intent;
pub use hover_select::hover_select;
pub(crate) use ignore_input::IgnoreInput;
pub use input::{
    text_editor, text_editor_with_id, text_input, text_input_with_id, text_input_with_id_submit,
};
pub(crate) use motion::Motion;
pub use pointer_area::pointer_area;
pub(crate) use press_surface::{press_surface, sidebar_row_surface};
pub use progress::progress;
pub(crate) use resize_handle::{ResizeEdge, resize_handle};
pub(crate) use reveal_height::reveal_height;
pub(crate) use reveal_width::{RevealAnchor, reveal_width};
pub(crate) use right_click_area::right_click_area;
pub(crate) use rounded_border::rounded_border_overlay;
pub(crate) use style::{
    PAGE_SCROLLBAR_GUTTER, menu_scrollbar, page_scrollbar, scrollable_style,
    scrollable_style_with_visibility, scrollbar,
};
pub use switch::switch;
pub use tooltip::{tooltip, tooltip_with_shortcut};
pub(crate) use translate::translate;
