//! Gallery page layout and overlay composition.

use iced::alignment::{Horizontal, Vertical};
use iced::font::Weight;
use iced::widget::scrollable::Direction;
use iced::widget::{Row, column, container, row, scrollable, space, stack, text};
use iced::{Background, Element, Length, Padding};

use super::Message;
use super::controls::{buttons_section, display_section, inputs_section, selection_section};
use super::overlays::modal_layer;
use super::state::Gallery;
use super::triggers::overlays_section;
use crate::logic::i18n::Locale;
use crate::strings::{GalleryMessages, Messages, gallery, messages};
use crate::theme::{
    self, FONT_XS, ICON_LG, Palette, SPACE_1, SPACE_2, SPACE_3, THEME_PREFERENCES, ThemePreference,
    palette,
};
use crate::ui::controls::{ButtonSize, ButtonVariant, button, scrollable_style, scrollbar};
use crate::ui::icons::{Icon, icon};
use crate::ui::overlay::toast_layer;

pub fn view(app: &Gallery) -> Element<'_, Message> {
    let p = palette(app.is_dark());
    let g = gallery(app.locale);
    let m = messages(app.locale);
    let mut layers: Vec<Element<'_, Message>> = vec![page(app, g, m, &p)];
    if let Some(kind) = app.modal {
        layers.push(modal_layer(app, kind, &p));
    }
    if !app.toasts.is_empty() {
        layers.push(toast_layer(&app.toasts, &p));
    }
    // Keep the page inside a stack even without overlays: switching the root
    // widget between the page and a stack resets widget-tree state (including
    // scroll offsets) whenever a dialog, sheet, or toast opens.
    let content: Element<'_, Message> = stack(layers)
        .width(Length::Fill)
        .height(Length::Fill)
        .into();
    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(p.canvas)),
            text_color: Some(p.foreground),
            ..Default::default()
        })
        .into()
}

fn page<'a>(
    app: &'a Gallery,
    g: &'a GalleryMessages,
    m: &'a Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let sections = column![
        buttons_section(g, p),
        inputs_section(app, g, m, p),
        selection_section(app, g, p),
        display_section(app, g, p),
        overlays_section(app, g, m, p),
    ]
    .spacing(16)
    .width(Length::Fill);

    let content = column![header(app, g, m, p), sections]
        .spacing(20)
        .width(Length::Fill)
        .max_width(980.0);
    let body = container(content)
        .width(Length::Fill)
        .padding(Padding::from([24, 24]))
        .align_x(Horizontal::Center);
    scrollable(body)
        .direction(Direction::Vertical(scrollbar()))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(scrollable_style(*p))
        .into()
}

fn header<'a>(
    app: &'a Gallery,
    g: &'a GalleryMessages,
    m: &'a Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let brand = icon(Icon::ListTodo, ICON_LG, p.foreground);
    let title = text(g.title)
        .font(theme::font(Weight::Semibold))
        .size(20.0)
        .color(p.foreground);
    let subtitle = text(g.subtitle)
        .font(theme::font(Weight::Normal))
        .size(12.0)
        .color(p.muted_foreground);

    let theme_options = m.settings.theme_options;
    let theme_buttons: Vec<Element<'a, Message>> = THEME_PREFERENCES
        .iter()
        .map(|&preference| {
            let label = match preference {
                ThemePreference::Light => theme_options.light,
                ThemePreference::Dark => theme_options.dark,
                ThemePreference::System => theme_options.system,
            };
            let selected = app.theme_pref == preference;
            let variant = if selected {
                ButtonVariant::Default
            } else {
                ButtonVariant::Ghost
            };
            button(
                label,
                variant,
                ButtonSize::Sm,
                Some(Message::ThemeSelected(preference)),
                p,
            )
        })
        .collect();

    let language_buttons: Vec<Element<'a, Message>> = Locale::ALL
        .iter()
        .map(|&locale| {
            let label = match locale {
                Locale::Zh => g.language_zh,
                Locale::En => g.language_en,
            };
            let selected = app.locale == locale;
            let variant = if selected {
                ButtonVariant::Default
            } else {
                ButtonVariant::Ghost
            };
            button(
                label,
                variant,
                ButtonSize::Sm,
                Some(Message::LocaleSelected(locale)),
                p,
            )
        })
        .collect();

    let caption = |label: &'a str| {
        text(label)
            .size(FONT_XS)
            .font(theme::font(Weight::Medium))
            .color(p.muted_foreground)
    };
    let controls = column![
        row![
            caption(g.theme_label),
            Row::with_children(theme_buttons).spacing(SPACE_1)
        ]
        .spacing(SPACE_2)
        .align_y(Vertical::Center),
        row![
            caption(g.language_label),
            Row::with_children(language_buttons).spacing(SPACE_1)
        ]
        .spacing(SPACE_2)
        .align_y(Vertical::Center),
    ]
    .spacing(SPACE_2)
    .align_x(Horizontal::Right);

    row![
        brand,
        column![title, subtitle].spacing(2),
        space().width(Length::Fill),
        controls,
    ]
    .spacing(SPACE_3)
    .align_y(Vertical::Center)
    .width(Length::Fill)
    .into()
}
