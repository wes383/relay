use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::{column, container, row, text};
use iced::{Background, Border, Color, Element, Length, Padding};

use crate::app::{Message, QuickAddState, RelayApp};
use crate::logic::date_picker::format_picker_date_label;
use crate::logic::recurrence::describe_recurrence;
use crate::logic::time_format::format_time_value;
use crate::logic::workspace_data::TaskPriority;
use crate::strings::Messages;
use crate::theme::{self, Palette, RADIUS_SM};
use crate::ui::icons::{Icon, icon};

pub(crate) fn quick_add_preview<'a>(
    state: &'a QuickAddState,
    app: &'a RelayApp,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    if state.input.trim().is_empty() {
        return text(m.quick_add.preview_empty)
            .size(11.5)
            .font(theme::font(Weight::Normal))
            .color(palette.muted_foreground)
            .into();
    }
    let parsed = &state.parsed;
    let locale = app.settings.locale;
    let mut chips: Vec<Element<'a, Message>> = Vec::new();

    let list_chip = state.resolved_list_id().map(|list_id| {
        match app.data.lists.iter().find(|list| list.id == list_id) {
            Some(list) => (list.icon.icon(), list.name.clone()),
            None => (Icon::Folder, m.common.uncategorized.to_owned()),
        }
    });
    if let Some((list_icon, label)) = list_chip {
        chips.push(meta_chip(list_icon, label, palette.ink.c700, &palette));
    }

    let date = format_picker_date_label(
        parsed.due_date.as_deref().unwrap_or(""),
        &app.today,
        locale,
        app.settings.date_format,
    );
    let time = format_time_value(parsed.due_time.as_deref(), locale, app.settings.time_format);
    let due = match (date.is_empty(), time.is_empty()) {
        (false, false) => format!("{date} {time}"),
        (false, true) => date,
        (true, false) => time,
        (true, true) => String::new(),
    };
    if !due.is_empty() {
        let due_icon = if parsed.due_date.is_some() {
            Icon::CalendarDays
        } else {
            Icon::Clock
        };
        chips.push(meta_chip(due_icon, due, palette.ink.c700, &palette));
    }
    if let Some(rule) = parsed.recurrence.as_ref() {
        let label = describe_recurrence(Some(rule), locale, Some(app.settings.date_format));
        if !label.is_empty() {
            chips.push(meta_chip(Icon::Repeat, label, palette.ink.c700, &palette));
        }
    }
    if let Some(priority) = parsed.priority {
        let tone = match priority {
            TaskPriority::P1 => palette.p1,
            TaskPriority::P2 => palette.p2,
            TaskPriority::P3 => palette.p3,
            TaskPriority::P4 => palette.ink.c600,
        };
        chips.push(meta_chip(
            Icon::Flag,
            priority.label().to_owned(),
            tone,
            &palette,
        ));
    }

    let title: Element<'a, Message> = if parsed.clean_title.trim().is_empty() {
        text(m.quick_add.title_missing)
            .size(13.5)
            .font(theme::font(Weight::Normal))
            .color(palette.muted_foreground)
            .into()
    } else {
        text(parsed.clean_title.trim().to_owned())
            .size(13.5)
            .font(theme::font(Weight::Medium))
            .color(palette.ink.c950)
            .into()
    };
    let mut body = column![
        text(m.quick_add.preview_label)
            .size(10.5)
            .font(theme::font(Weight::Medium))
            .color(palette.muted_foreground),
        title,
    ]
    .spacing(4.0)
    .width(Length::Fill);
    if !chips.is_empty() {
        body = body.push(
            container(row(chips).spacing(6.0).align_y(Vertical::Center))
                .width(Length::Fill)
                .clip(true),
        );
    }
    body.into()
}

fn meta_chip<'a>(
    glyph: Icon,
    label: String,
    icon_color: Color,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    container(
        row![
            icon(glyph, 12.0, icon_color),
            text(label)
                .size(11.0)
                .font(theme::font(Weight::Medium))
                .color(palette.ink.c800)
                .wrapping(iced::widget::text::Wrapping::None),
        ]
        .spacing(5.0)
        .align_y(Vertical::Center),
    )
    .padding(Padding::from([4, 8]))
    .style(move |_| container::Style {
        background: Some(Background::Color(palette.ink.c150)),
        border: Border::default().rounded(RADIUS_SM),
        ..Default::default()
    })
    .into()
}
