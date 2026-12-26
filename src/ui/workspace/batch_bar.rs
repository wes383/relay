//! List-view batch action bar shown while one or more tasks are selected.

use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::{container, row, space, text};
use iced::{Background, Border, Element, Length, Padding};

use crate::app::{BatchMenu, Message, RelayApp};
use crate::logic::workspace_data::TaskPriority;
use crate::strings::Messages;
use crate::theme::{self, Palette};
use crate::ui::controls::{ButtonSize, ButtonVariant, button};
use crate::ui::overlay::{AnchorAlign, SelectConfig, SelectEvents, SelectOption, select};

const BAR_RADIUS: f32 = 10.0;
const PRIORITY_WIDTH: f32 = 104.0;
const LIST_WIDTH: f32 = 132.0;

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

    let priority_options: Vec<SelectOption<'a, TaskPriority>> = [
        TaskPriority::P1,
        TaskPriority::P2,
        TaskPriority::P3,
        TaskPriority::P4,
    ]
    .into_iter()
    .map(|priority| SelectOption::new(priority, priority.label()))
    .collect();
    let priority_config = SelectConfig::new(
        app.batch_menu() == Some(BatchMenu::Priority),
        SelectEvents {
            on_open: Message::BatchMenuToggle(BatchMenu::Priority),
            on_dismiss: Message::BatchMenuClose,
        },
        Length::Fixed(PRIORITY_WIDTH),
        PRIORITY_WIDTH,
    )
    .align(AnchorAlign::End);
    let priority = select(
        m.batch.priority,
        priority_options,
        None::<&TaskPriority>,
        priority_config,
        Message::BatchSetPriority,
        p,
    );

    let list_options: Vec<SelectOption<'a, String>> = app
        .data
        .lists
        .iter()
        .map(|list| SelectOption::new(list.id.clone(), list.name.as_str()))
        .collect();
    let list_config = SelectConfig::new(
        app.batch_menu() == Some(BatchMenu::MoveToList),
        SelectEvents {
            on_open: Message::BatchMenuToggle(BatchMenu::MoveToList),
            on_dismiss: Message::BatchMenuClose,
        },
        Length::Fixed(LIST_WIDTH),
        LIST_WIDTH,
    )
    .align(AnchorAlign::End);
    let move_to_list = select(
        m.batch.move_to_list,
        list_options,
        None::<&String>,
        list_config,
        Message::BatchMoveToList,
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

    let label = text((m.batch.selected)(count))
        .size(12.5)
        .font(theme::font(Weight::Medium))
        .color(p.ink.c950);
    let actions = row![toggle, priority, move_to_list, delete, clear]
        .spacing(8.0)
        .align_y(Vertical::Center);
    let bar = row![label, space().width(Length::Fill), actions]
        .spacing(10.0)
        .align_y(Vertical::Center)
        .width(Length::Fill);
    let palette = *p;
    let padded = container(bar)
        .width(Length::Fill)
        .padding(Padding {
            top: 8.0,
            bottom: 8.0,
            left: 12.0,
            right: 12.0,
        })
        .style(move |_| container::Style {
            background: Some(Background::Color(palette.ink.c50)),
            border: Border::default()
                .color(palette.line_subtle)
                .width(1.0)
                .rounded(BAR_RADIUS),
            ..Default::default()
        });
    let pad_x = super::content::content_padding(app.window_width()).left;
    Some(
        container(padded)
            .width(Length::Fill)
            .padding(Padding {
                top: 4.0,
                bottom: 4.0,
                left: pad_x,
                right: pad_x,
            })
            .into(),
    )
}
