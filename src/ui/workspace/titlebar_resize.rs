//! Eight-direction window edge/corner resize hit zones for the undecorated window.

use iced::alignment::Vertical;
use iced::mouse::Interaction;
use iced::widget::{column, mouse_area, row, space};
use iced::window::Direction;
use iced::{Element, Length};

use crate::app::Message;
use crate::logic::titlebar::RESIZE_EDGE_PX;

const CORNER_SIZE: f32 = 8.0;

fn zone(
    direction: Direction,
    width: Length,
    height: Length,
    cursor: Interaction,
) -> Element<'static, Message> {
    mouse_area(space().width(width).height(height))
        .on_press(Message::WindowResizeEdge(direction))
        .interaction(cursor)
        .into()
}

fn corner(direction: Direction, cursor: Interaction) -> Element<'static, Message> {
    zone(
        direction,
        Length::Fixed(CORNER_SIZE),
        Length::Fixed(CORNER_SIZE),
        cursor,
    )
}

pub(super) fn resize_overlay<'a>() -> Element<'a, Message> {
    let edge = RESIZE_EDGE_PX;
    let north = zone(
        Direction::North,
        Length::Fill,
        Length::Fixed(edge),
        Interaction::ResizingVertically,
    );
    let south = zone(
        Direction::South,
        Length::Fill,
        Length::Fixed(edge),
        Interaction::ResizingVertically,
    );
    let west = zone(
        Direction::West,
        Length::Fixed(edge),
        Length::Fill,
        Interaction::ResizingHorizontally,
    );
    let east = zone(
        Direction::East,
        Length::Fixed(edge),
        Length::Fill,
        Interaction::ResizingHorizontally,
    );

    let top_band = row![
        corner(Direction::NorthWest, Interaction::ResizingDiagonallyDown),
        column![north, space().height(Length::Fill)]
            .width(Length::Fill)
            .height(Length::Fill),
        corner(Direction::NorthEast, Interaction::ResizingDiagonallyUp),
    ]
    .width(Length::Fill)
    .height(Length::Fixed(CORNER_SIZE))
    .align_y(Vertical::Top);

    let middle_band = row![west, space().width(Length::Fill).height(Length::Fill), east,]
        .width(Length::Fill)
        .height(Length::Fill);

    let bottom_band = row![
        corner(Direction::SouthWest, Interaction::ResizingDiagonallyUp),
        column![space().height(Length::Fill), south]
            .width(Length::Fill)
            .height(Length::Fill),
        corner(Direction::SouthEast, Interaction::ResizingDiagonallyDown),
    ]
    .width(Length::Fill)
    .height(Length::Fixed(CORNER_SIZE))
    .align_y(Vertical::Bottom);

    column![top_band, middle_band, bottom_band]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
