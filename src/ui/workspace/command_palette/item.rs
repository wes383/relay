use super::*;
use crate::app::{Message, RelayApp};
use crate::logic::command_palette::PALETTE_ITEM_HEIGHT;
use crate::logic::workspace_data::{Task, format_due_short};
use crate::strings::Messages;
use crate::theme::{self, Palette};
use crate::ui::controls::{ellipsis_text, hover_select};
use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::button as iced_button;
use iced::widget::text_input::Status as InputStatus;
use iced::widget::{button, container, row, text, text_input};
use iced::{Background, Border, Element, Length, Padding, Shadow, Theme};

pub(in crate::ui::workspace::command_palette) fn command_item<'a>(
    task: &'a Task,
    app: &'a RelayApp,
    selected: bool,
    index: usize,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let list_name = app
        .data
        .lists
        .iter()
        .find(|list| list.id == task.list_id)
        .map(|list| list.name.clone())
        .unwrap_or_else(|| m.common.uncategorized.to_owned());
    let due = format_due_short(
        task,
        &app.today,
        app.settings.locale,
        app.settings.date_format,
    );
    let title_color = if selected {
        palette.ink.c950
    } else {
        palette.ink.c900
    };
    let title = container(ellipsis_text(
        task.title.clone(),
        12.0,
        theme::font(Weight::Normal),
        title_color,
    ))
    .width(Length::Fill)
    .clip(true);
    let meta = text(format!("{list_name} · {due}"))
        .size(10.5)
        .font(theme::font(Weight::Normal))
        .color(palette.ink.c700)
        .wrapping(iced::widget::text::Wrapping::None);
    let body = container(
        row![
            crate::ui::workspace::status_icon::status_icon(
                task.done,
                task.priority,
                15.0,
                &palette
            ),
            title,
            meta,
        ]
        .spacing(10.0)
        .align_y(Vertical::Center)
        .width(Length::Fill),
    )
    .padding(Padding {
        left: 10.0,
        right: 10.0,
        ..Padding::ZERO
    })
    .height(Length::Fill)
    .align_y(Vertical::Center);
    let button = iced_button(body)
        .width(Length::Fill)
        .height(Length::Fixed(PALETTE_ITEM_HEIGHT))
        .padding(0)
        .on_press(Message::CommandPaletteSelectTask(task.id.clone()))
        .style(move |_, _| button::Style {
            background: selected.then_some(Background::Color(palette.ink.c150)),
            text_color: title_color,
            border: Border::default().rounded(COMMAND_ITEM_RADIUS),
            shadow: Shadow::default(),
            snap: true,
        });
    hover_select(button, Message::CommandPaletteHover(index))
}

pub(in crate::ui::workspace::command_palette) fn command_panel_style(
    p: Palette,
) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        text_color: Some(p.popover_foreground),
        background: Some(Background::Color(p.popover)),
        border: Border {
            color: theme::alpha(p.foreground, 0.10),
            width: 1.0,
            radius: COMMAND_RADIUS.into(),
        },
        shadow: Shadow::default(),
        ..Default::default()
    }
}

pub(in crate::ui::workspace::command_palette) fn command_input_style(
    p: Palette,
    status: InputStatus,
) -> text_input::Style {
    let border = match status {
        InputStatus::Focused { .. } => p.ink.c500,
        InputStatus::Hovered => theme::alpha(p.input, 0.55),
        InputStatus::Active | InputStatus::Disabled => theme::alpha(p.input, 0.30),
    };
    text_input::Style {
        background: Background::Color(theme::alpha(p.input, 0.30)),
        border: Border {
            color: border,
            width: 1.0,
            radius: 9.6.into(),
        },
        icon: p.muted_foreground,
        placeholder: p.muted_foreground,
        value: p.foreground,
        selection: p.selection,
    }
}
