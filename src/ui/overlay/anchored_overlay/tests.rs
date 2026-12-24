use super::*;

fn anchor(x: f32, y: f32, width: f32, height: f32) -> Rectangle {
    Rectangle {
        x,
        y,
        width,
        height,
    }
}

#[test]
fn opens_below_when_space_is_available() {
    let position = popup_position(
        anchor(100.0, 100.0, 120.0, 32.0),
        AnchorAlign::Start,
        4.0,
        Size::new(200.0, 150.0),
        Size::new(800.0, 600.0),
    );
    assert_eq!(position, Point::new(100.0, 136.0));
}

#[test]
fn flips_above_when_bottom_space_is_too_small() {
    let position = popup_position(
        anchor(100.0, 500.0, 120.0, 32.0),
        AnchorAlign::Start,
        4.0,
        Size::new(200.0, 150.0),
        Size::new(800.0, 600.0),
    );
    assert_eq!(position, Point::new(100.0, 346.0));
}

#[test]
fn clamps_horizontally_within_viewport_margin() {
    let start = popup_position(
        anchor(0.0, 100.0, 80.0, 32.0),
        AnchorAlign::Start,
        4.0,
        Size::new(200.0, 100.0),
        Size::new(400.0, 600.0),
    );
    assert_eq!(start.x, VIEWPORT_MARGIN);

    let end = popup_position(
        anchor(350.0, 100.0, 80.0, 32.0),
        AnchorAlign::End,
        4.0,
        Size::new(200.0, 100.0),
        Size::new(400.0, 600.0),
    );
    assert_eq!(end.x, 400.0 - 200.0 - VIEWPORT_MARGIN);
}

#[test]
fn centers_on_the_anchor_axis() {
    let position = popup_position(
        anchor(100.0, 100.0, 160.0, 32.0),
        AnchorAlign::Center,
        4.0,
        Size::new(80.0, 40.0),
        Size::new(800.0, 600.0),
    );
    assert_eq!(position.x, 140.0);
}
