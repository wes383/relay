//! Floating capsule batch action bar shown while one or more tasks are selected.

use iced::alignment::{Horizontal, Vertical};
use iced::font::Weight;
use iced::widget::{container, row, space, text};
use iced::{Background, Border, Element, Length, Padding, Point};

use crate::app::{Message, RelayApp};
use crate::strings::Messages;
use crate::theme::{self, Palette, RADIUS_PILL};
use crate::ui::controls::{ButtonSize, ButtonVariant, button, press_surface};
use crate::ui::icons::{Icon, icon};

const ACTION_HEIGHT: f32 = 28.0;

pub(super) fn batch_bar<'a>(
    app: &'a RelayApp,
    m: &'static Messages,
    p: &Palette,
) -> Option<Element<'a, Message>> {
    let count = app.batch_selected_count();
    if count == 0 {
        return None;
    }
    let all_done = app.batch_all_done();
    let toggle_label = if all_done {
        m.batch.incomplete
    } else {
        m.batch.complete
    };
    let toggle_message = if all_done {
        Message::BatchMarkIncomplete
    } else {
        Message::BatchMarkDone
    };
    let toggle = button(
        toggle_label,
        ButtonVariant::Outline,
        ButtonSize::Sm,
        Some(toggle_message),
        p,
    );
    let delete = button(
        m.batch.delete,
        ButtonVariant::Destructive,
        ButtonSize::Sm,
        Some(Message::BatchRequestDelete),
        p,
    );
    let clear = button(
        m.batch.clear,
        ButtonVariant::Ghost,
        ButtonSize::Sm,
        Some(Message::BatchClear),
        p,
    );
    let more_icon = container(icon(Icon::Ellipsis, 16.0, p.ink.c700))
        .width(Length::Fixed(ACTION_HEIGHT))
        .height(Length::Fixed(ACTION_HEIGHT))
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center);
    let more = press_surface(
        more_icon,
        false,
        false,
        p,
        false,
        ACTION_HEIGHT / 2.0,
        |cursor, local, width| Message::ContextMenuOpenBatch {
            position: Point::new(cursor.x - local.x + width, cursor.y - local.y),
        },
    );
    let divider_color = p.ink.c200;
    let divider = container(space())
        .width(Length::Fixed(1.0))
        .height(Length::Fixed(16.0))
        .style(move |_| container::Style {
            background: Some(Background::Color(divider_color)),
            ..Default::default()
        });
    let label = text((m.batch.selected)(count))
        .size(12.5)
        .font(theme::font(Weight::Medium))
        .color(p.ink.c950);
    let bar = row![label, divider, toggle, delete, clear, more]
        .spacing(6.0)
        .align_y(Vertical::Center);
    let palette = *p;
    let capsule = container(bar)
        .width(Length::Shrink)
        .height(Length::Shrink)
        .padding(Padding {
            top: 6.0,
            bottom: 6.0,
            left: 14.0,
            right: 8.0,
        })
        .style(move |_| container::Style {
            text_color: Some(palette.ink.c900),
            background: Some(Background::Color(palette.popover)),
            border: Border::default()
                .color(palette.ink.c200)
                .width(1.0)
                .rounded(RADIUS_PILL),
            shadow: theme::shadow::fade(theme::shadow::floating_panel(palette.dark), palette.fade),
            ..Default::default()
        });
    Some(capsule.into())
}
