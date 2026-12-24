use crate::theme::Palette;
use iced::border::Border;
use iced::widget::scrollable::{AutoScroll, Rail, Scrollbar, Scroller};
use iced::widget::{container, scrollable};
use iced::{Background, Color, Shadow, Theme};

/// Slim pill scrollbar geometry shared by page panes, dialogs, lists, and the
/// command palette.
pub(crate) fn scrollbar() -> Scrollbar {
    Scrollbar::new()
        .width(6.0)
        .margin(0.0)
        .scroller_width(6.0)
        .spacing(2.0)
}

/// Floating menu scrollbar matching the Web context menu: an 8 px gutter with
/// a 4 px visible thumb and a 4 px vertical track inset.
pub(crate) fn menu_scrollbar() -> Scrollbar {
    Scrollbar::new()
        .width(8.0)
        .margin(0.0)
        .scroller_width(4.0)
        .spacing(0.0)
        .vertical_track_inset(4.0)
}

/// Horizontal space a visible [`page_scrollbar`] reserves on the right of
/// scrollable content: track width (10) + embedded scrollbar spacing (2).
pub(crate) const PAGE_SCROLLBAR_GUTTER: f32 = 12.0;

/// Page scrollbar with a 2 px visual gap from the panel's edges (right edge
/// when vertical, left/right edges when horizontal).
pub(crate) fn page_scrollbar() -> Scrollbar {
    scrollbar().width(10.0).track_inset(2.0)
}

/// Shared slim pill scrollbar style using the Relay scrollbar tokens.
pub(crate) fn scrollable_style(
    p: Palette,
) -> impl Fn(&Theme, scrollable::Status) -> scrollable::Style {
    scrollable_style_with_visibility(p, true)
}

/// Like [`scrollable_style`], but keeps the scroller transparent when `visible` is false.
pub(crate) fn scrollable_style_with_visibility(
    p: Palette,
    visible: bool,
) -> impl Fn(&Theme, scrollable::Status) -> scrollable::Style {
    move |_, status| {
        let emphasized = matches!(
            status,
            scrollable::Status::Hovered {
                is_vertical_scrollbar_hovered: true,
                ..
            } | scrollable::Status::Dragged {
                is_vertical_scrollbar_dragged: true,
                ..
            }
        );
        let scroller_color = if !visible {
            Color::TRANSPARENT
        } else if emphasized {
            p.scrollbar_hover
        } else {
            p.scrollbar
        };
        let rail = Rail {
            background: None,
            border: Border::default(),
            scroller: Scroller {
                background: Background::Color(scroller_color),
                border: Border::default().rounded(999.0),
            },
        };
        scrollable::Style {
            container: container::Style::default(),
            vertical_rail: rail,
            horizontal_rail: rail,
            gap: None,
            auto_scroll: AutoScroll {
                background: Background::Color(Color::TRANSPARENT),
                border: Border::default(),
                shadow: Shadow::default(),
                icon: Color::TRANSPARENT,
            },
        }
    }
}
