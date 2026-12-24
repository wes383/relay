//! Text input and multiline text editor wrappers.

use iced::font::Weight;
use iced::widget::{Id, text_input as iced_text_input};
use iced::{Element, Length, Padding};

use super::style::{editor_style, input_style};
use crate::theme::{self, FONT_SM, Palette};

fn input<'a, Message: Clone + 'a>(
    placeholder: &'a str,
    value: &'a str,
    on_input: impl Fn(String) -> Message + 'a,
    id: Option<Id>,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let mut widget = iced_text_input(placeholder, value)
        .padding(Padding::from([8, 12]))
        .size(FONT_SM)
        .font(theme::font(Weight::Normal))
        .width(Length::Fill)
        .on_input(on_input)
        .style(move |theme, status| input_style(palette)(theme, status));
    if let Some(id) = id {
        widget = widget.id(id);
    }
    widget.into()
}

pub fn text_input<'a, Message: Clone + 'a>(
    placeholder: &'a str,
    value: &'a str,
    on_input: impl Fn(String) -> Message + 'a,
    p: &Palette,
) -> Element<'a, Message> {
    input(placeholder, value, on_input, None, p)
}

pub fn text_input_with_id<'a, Message: Clone + 'a>(
    placeholder: &'a str,
    value: &'a str,
    on_input: impl Fn(String) -> Message + 'a,
    id: Id,
    p: &Palette,
) -> Element<'a, Message> {
    input(placeholder, value, on_input, Some(id), p)
}

pub fn text_input_with_id_submit<'a, Message: Clone + 'a>(
    placeholder: &'a str,
    value: &'a str,
    on_input: impl Fn(String) -> Message + 'a,
    on_submit: Message,
    id: Id,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    iced_text_input(placeholder, value)
        .id(id)
        .padding(Padding::from([8, 12]))
        .size(FONT_SM)
        .font(theme::font(Weight::Normal))
        .width(Length::Fill)
        .on_input(on_input)
        .on_submit(on_submit)
        .style(move |theme, status| input_style(palette)(theme, status))
        .into()
}

fn editor<'a, Message: Clone + 'a>(
    content: &'a iced::widget::text_editor::Content,
    placeholder: &'a str,
    on_action: impl Fn(iced::widget::text_editor::Action) -> Message + 'a,
    id: Option<Id>,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let mut widget = iced::widget::text_editor::TextEditor::new(content)
        .placeholder(placeholder)
        .padding(Padding::from([8, 12]))
        .size(FONT_SM)
        .font(theme::font(Weight::Normal))
        .height(Length::Fixed(96.0))
        .on_action(on_action)
        .style(move |theme, status| editor_style(palette)(theme, status));
    if let Some(id) = id {
        widget = widget.id(id);
    }
    widget.into()
}

pub fn text_editor<'a, Message: Clone + 'a>(
    content: &'a iced::widget::text_editor::Content,
    placeholder: &'a str,
    on_action: impl Fn(iced::widget::text_editor::Action) -> Message + 'a,
    p: &Palette,
) -> Element<'a, Message> {
    editor(content, placeholder, on_action, None, p)
}

pub fn text_editor_with_id<'a, Message: Clone + 'a>(
    content: &'a iced::widget::text_editor::Content,
    placeholder: &'a str,
    on_action: impl Fn(iced::widget::text_editor::Action) -> Message + 'a,
    id: Id,
    p: &Palette,
) -> Element<'a, Message> {
    editor(content, placeholder, on_action, Some(id), p)
}
