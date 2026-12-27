//! Settings page: language, theme, date/time format, week start, and startup defaults.

use iced::alignment::Horizontal;

use iced::widget::scrollable::Direction;

use iced::widget::{column, container, scrollable, text};

use iced::{Border, Element, Length, Padding};

use crate::app::{Message, RelayApp, SettingsMenu};

use crate::logic::date_format::DATE_FORMAT_PREFERENCES;

use crate::logic::i18n::LOCALE_OPTIONS;

use crate::logic::layout::{LayoutTier, layout_tier};

use crate::logic::theme::THEME_PREFERENCES;

use crate::logic::time_format::TIME_FORMAT_PREFERENCES;

use crate::logic::week_start::WEEK_START_OPTIONS;

use crate::strings::messages;

use crate::theme::{self, Palette};

use crate::ui::controls::{page_scrollbar, scrollable_style};

use crate::ui::overlay::SelectOption;

mod rows;

mod startup;

mod system;

pub(in crate::ui::workspace::settings) use self::rows::setting_row;

pub(in crate::ui::workspace::settings) use self::rows::divider;

pub(in crate::ui::workspace::settings) use self::rows::settings_select;

pub(in crate::ui::workspace::settings) use self::rows::mobile_header;

const PAGE_MAX_WIDTH: f32 = 680.0;

const PAGE_PADDING: f32 = 32.0;

const NARROW_PAGE_PADDING_X: f32 = 20.0;

const NARROW_PAGE_PADDING_Y: f32 = 32.0;

const SELECT_WIDTH: f32 = 176.0;

const NARROW_SELECT_WIDTH: f32 = 150.0;

const ROW_PADDING_X: f32 = 20.0;

const NARROW_ROW_PADDING_X: f32 = 16.0;

const ROW_PADDING_Y: f32 = 14.0;

const CARD_RADIUS: f32 = 14.0;

const MOBILE_HEADER_HEIGHT: f32 = 47.0;
const SETTINGS_SCROLLBAR_INSET_Y: f32 = 12.0;

pub(super) fn settings_panel<'a>(app: &'a RelayApp, p: &Palette) -> Element<'a, Message> {
    let m = messages(app.settings.locale);
    let ms = m.settings;
    let narrow = layout_tier(app.window_width()) == LayoutTier::Narrow;
    let select_width = if narrow {
        NARROW_SELECT_WIDTH
    } else {
        SELECT_WIDTH
    };
    let row_padding_x = if narrow {
        NARROW_ROW_PADDING_X
    } else {
        ROW_PADDING_X
    };

    let locale_options = LOCALE_OPTIONS
        .iter()
        .map(|option| SelectOption::new(option.value, option.label))
        .collect();
    let theme_options = THEME_PREFERENCES
        .iter()
        .map(|option| {
            let label = match option {
                theme::ThemePreference::Light => ms.theme_options.light,
                theme::ThemePreference::Dark => ms.theme_options.dark,
                theme::ThemePreference::System => ms.theme_options.system,
            };
            SelectOption::new(*option, label)
        })
        .collect();
    let date_options = DATE_FORMAT_PREFERENCES
        .iter()
        .map(|option| {
            let label = match option {
                crate::logic::date_format::DateFormatPreference::Ymd => ms.date_format_options.ymd,
                crate::logic::date_format::DateFormatPreference::Mdy => ms.date_format_options.mdy,
                crate::logic::date_format::DateFormatPreference::Dmy => ms.date_format_options.dmy,
            };
            SelectOption::new(*option, label)
        })
        .collect();
    let time_options = TIME_FORMAT_PREFERENCES
        .iter()
        .map(|option| {
            let label = match option {
                crate::logic::time_format::TimeFormatPreference::H24 => ms.time_format_options.h24,
                crate::logic::time_format::TimeFormatPreference::H12 => ms.time_format_options.h12,
            };
            SelectOption::new(*option, label)
        })
        .collect();
    let week_options = WEEK_START_OPTIONS
        .iter()
        .map(|option| {
            let label = match option {
                crate::logic::week_start::WeekStart::Sunday => ms.week_start_options.sunday,
                crate::logic::week_start::WeekStart::Monday => ms.week_start_options.monday,
                crate::logic::week_start::WeekStart::Saturday => ms.week_start_options.saturday,
            };
            SelectOption::new(*option, label)
        })
        .collect();

    let language = settings_select(
        app,
        SettingsMenu::Language,
        locale_options,
        &app.settings.locale,
        Message::SettingsSetLocale,
        select_width,
        p,
    );
    let theme = settings_select(
        app,
        SettingsMenu::Theme,
        theme_options,
        &app.settings.theme,
        Message::SettingsSetTheme,
        select_width,
        p,
    );
    let date_format = settings_select(
        app,
        SettingsMenu::DateFormat,
        date_options,
        &app.settings.date_format,
        Message::SettingsSetDateFormat,
        select_width,
        p,
    );
    let time_format = settings_select(
        app,
        SettingsMenu::TimeFormat,
        time_options,
        &app.settings.time_format,
        Message::SettingsSetTimeFormat,
        select_width,
        p,
    );
    let week_start = settings_select(
        app,
        SettingsMenu::WeekStart,
        week_options,
        &app.settings.week_start,
        Message::SettingsSetWeekStart,
        select_width,
        p,
    );

    let mut row_elements: Vec<Element<'a, Message>> = vec![
        setting_row(ms.language, language, row_padding_x, p),
        divider(p),
        setting_row(ms.theme, theme, row_padding_x, p),
        divider(p),
        setting_row(ms.date_format, date_format, row_padding_x, p),
        divider(p),
        setting_row(ms.time_format, time_format, row_padding_x, p),
        divider(p),
        setting_row(ms.week_start, week_start, row_padding_x, p),
    ];
    row_elements.extend(startup::startup_rows(
        app,
        &ms,
        select_width,
        row_padding_x,
        p,
    ));
    row_elements.extend(system::system_rows(app, &ms, row_padding_x, p));
    let rows = column(row_elements).width(Length::Fill);
    let palette = *p;
    let card = container(rows)
        .width(Length::Fill)
        .clip(true)
        .style(move |_| container::Style {
            background: Some(iced::Background::Color(palette.background)),
            border: Border::default()
                .color(palette.ink.c200)
                .width(1.0)
                .rounded(CARD_RADIUS),
            ..Default::default()
        });

    let title = text(ms.title)
        .size(22.0)
        .font(theme::font(iced::font::Weight::Semibold))
        .color(p.ink.c950);
    let version = container(
        text(format!("{} {}", ms.version, env!("CARGO_PKG_VERSION")))
            .size(12.0)
            .color(p.ink.c600),
    )
    .width(Length::Fill)
    .align_x(Horizontal::Center);
    let content = column![title, card, version]
        .spacing(32.0)
        .width(Length::Fill)
        .max_width(PAGE_MAX_WIDTH);
    let body = container(content)
        .width(Length::Fill)
        .padding(Padding {
            top: if narrow {
                NARROW_PAGE_PADDING_Y
            } else {
                PAGE_PADDING
            },
            bottom: if narrow {
                NARROW_PAGE_PADDING_Y
            } else {
                PAGE_PADDING
            },
            left: if narrow {
                NARROW_PAGE_PADDING_X
            } else {
                PAGE_PADDING
            },
            right: if narrow {
                NARROW_PAGE_PADDING_X
            } else {
                PAGE_PADDING
            },
        })
        .align_x(Horizontal::Center);
    // Keep the scrollbar track inside the card's top/bottom rounded corners.
    let scrollbar = page_scrollbar().vertical_track_inset(SETTINGS_SCROLLBAR_INSET_Y);
    let scroll = scrollable(body)
        .direction(Direction::Vertical(scrollbar))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(scrollable_style(*p));
    let page = container(scroll).width(Length::Fill).height(Length::Fill);
    if narrow {
        column![mobile_header(m, p), page]
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    } else {
        page.into()
    }
}
