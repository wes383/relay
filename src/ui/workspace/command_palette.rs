//! Command palette overlay: search input and task results list.

use iced::alignment::{Horizontal, Vertical};

use iced::font::Weight;

use iced::widget::scrollable::Direction;

use iced::widget::{column, container, opaque, scrollable, stack, text, text_input};

use iced::{Element, Length, Padding, Vector};

use crate::app::{
    CommandPaletteState, Message, RelayApp, command_palette_input_id, command_palette_list_id,
};

use crate::logic::animation::OVERLAY_SLIDE;

use crate::logic::command_palette::{
    PALETTE_GROUP_PADDING, PALETTE_HEADING_HEIGHT, PALETTE_LIST_PADDING, palette_geometry,
};

use crate::strings::{Messages, messages};

use crate::theme::{self, Palette};

use crate::ui::controls::{IgnoreInput, Motion, scrollable_style, scrollbar};

use crate::ui::icons::{Icon, icon};

use crate::ui::overlay::backdrop_with_opacity;

mod item;

pub(in crate::ui::workspace::command_palette) use self::item::command_item;

pub(in crate::ui::workspace::command_palette) use self::item::command_panel_style;

pub(in crate::ui::workspace::command_palette) use self::item::command_input_style;

const COMMAND_RADIUS: f32 = 14.0;

const COMMAND_ITEM_RADIUS: f32 = 8.0;

pub(super) fn command_palette_layer<'a>(
    app: &'a RelayApp,
    p: &Palette,
) -> Option<Element<'a, Message>> {
    let state = app.command_palette()?;
    let motion = app.command_palette_motion();
    let palette = *p;
    let m = messages(app.settings.locale);
    // Iterate cached match indices in place; only a cold cache allocates.
    let fallback: Vec<usize>;
    let indices: &[usize] = match app.command_palette_result_indices() {
        Some(indices) => indices,
        None => {
            fallback = app.command_palette_search_indices();
            &fallback
        }
    };
    let selected = if indices.is_empty() {
        0
    } else {
        state.selected.min(indices.len() - 1)
    };
    let geometry = palette_geometry(app.window_width(), app.window_height());
    let width = geometry.width;
    let top = geometry.top;
    let list_max = geometry.list_max_height;

    let search = container(command_input(state, m, &palette))
        .padding(Padding {
            top: 4.0,
            right: 4.0,
            bottom: 0.0,
            left: 4.0,
        })
        .width(Length::Fill);
    let list = container(command_list(app, indices, selected, list_max, m, &palette))
        .padding(Padding {
            top: 4.0,
            ..Padding::ZERO
        })
        .width(Length::Fill);

    let panel: Element<'a, Message> = container(column![search, list])
        .width(Length::Fixed(width))
        .style(command_panel_style(palette))
        .clip(true)
        .into();
    let panel: Element<'a, Message> = Motion::new(
        opaque(panel),
        Vector::new(0.0, (1.0 - motion.progress.clamp(0.0, 1.0)) * OVERLAY_SLIDE),
    )
    .into();
    let positioned = container(panel)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top,
            ..Padding::ZERO
        })
        .align_x(Horizontal::Center)
        .align_y(Vertical::Top);
    let layer = stack![
        backdrop_with_opacity(
            if motion.closing {
                None
            } else {
                Some(Message::CommandPaletteClose)
            },
            &palette,
            motion.progress,
        ),
        positioned
    ]
    .width(Length::Fill)
    .height(Length::Fill);
    if motion.closing {
        Some(IgnoreInput::new(layer).into())
    } else {
        Some(layer.into())
    }
}

fn command_input<'a>(
    state: &'a CommandPaletteState,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let field = text_input(m.workspace.search_placeholder, &state.query)
        .id(command_palette_input_id())
        .padding(Padding {
            top: 8.0,
            right: 10.0,
            bottom: 8.0,
            left: 30.0,
        })
        .line_height(1.28)
        .size(12.5)
        .font(theme::font(Weight::Normal))
        .width(Length::Fill)
        .on_input(Message::CommandPaletteQueryChanged)
        .on_submit(Message::CommandPaletteSubmit)
        .style(move |_, status| command_input_style(palette, status));
    let glyph = container(icon(
        Icon::Search,
        16.0,
        theme::alpha(p.muted_foreground, 0.5),
    ))
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(Padding {
        left: 10.0,
        ..Padding::ZERO
    })
    .align_x(Horizontal::Left)
    .align_y(Vertical::Center);
    stack![field, glyph].width(Length::Fill).into()
}

fn command_list<'a>(
    app: &'a RelayApp,
    indices: &[usize],
    selected: usize,
    list_max: f32,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let content: Element<'a, Message> = if indices.is_empty() {
        container(
            text(m.workspace.search_empty)
                .size(12.0)
                .font(theme::font(Weight::Normal))
                .color(palette.ink.c700),
        )
        .width(Length::Fill)
        .padding(Padding {
            top: 32.0,
            bottom: 32.0,
            ..Padding::ZERO
        })
        .align_x(Horizontal::Center)
        .into()
    } else {
        let heading = container(
            text(m.workspace.search_group)
                .size(12.0)
                .font(theme::font(Weight::Medium))
                .color(palette.muted_foreground),
        )
        .width(Length::Fill)
        .height(Length::Fixed(PALETTE_HEADING_HEIGHT))
        .padding(Padding {
            left: 8.0,
            right: 8.0,
            ..Padding::ZERO
        })
        .align_y(Vertical::Center);
        let lists_by_id: std::collections::HashMap<&str, &str> = app
            .data
            .lists
            .iter()
            .map(|list| (list.id.as_str(), list.name.as_str()))
            .collect();
        let mut items: Vec<Element<'a, Message>> = vec![heading.into()];
        for (index, &task_index) in indices.iter().enumerate() {
            let Some(task) = app.data.tasks.get(task_index) else {
                continue;
            };
            let list_name = lists_by_id
                .get(task.list_id.as_str())
                .copied()
                .unwrap_or(m.common.uncategorized);
            items.push(command_item(
                task,
                list_name,
                app,
                index == selected,
                index,
                &palette,
            ));
        }
        container(column(items).width(Length::Fill))
            .width(Length::Fill)
            .padding(Padding::from(PALETTE_GROUP_PADDING))
            .into()
    };
    let scroll = scrollable(content)
        .id(command_palette_list_id())
        .direction(Direction::Vertical(scrollbar()))
        .width(Length::Fill)
        .style(scrollable_style(palette));
    container(scroll)
        .width(Length::Fill)
        .padding(Padding::from(PALETTE_LIST_PADDING))
        .max_height(list_max)
        .into()
}
