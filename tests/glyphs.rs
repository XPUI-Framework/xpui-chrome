//! The bar glyphs drawn through an application's pen: their hairlines are
//! as wide as the `.stroke` round them, else the theme's `Stroke`, asks,
//! and never under 2 pixels.

use xpui::host::ThemeMetric;
use xpui::testing::{self, Node};
use xpui::{BarButton, Modifiers, NavigationScreen, Point, Text};

/// The lines a toolbar's `add` draws, at the theme's `stroke`, under a
/// `.line_width(in_force)` unless that is 0.
fn add_at_stroke(stroke: i32) -> Vec<String> {
    add_under(stroke, 0)
}

fn add_under(stroke: i32, in_force: i32) -> Vec<String> {
    testing::install();
    testing::reset();
    testing::set_metric(ThemeMetric::Stroke, stroke);
    let bar = NavigationScreen::new(Text::new("x")).toolbar([BarButton::new(
        xpui_chrome::glyph::add,
        "New",
        1_u8,
    )]);
    let mut screen = testing::lower(Modifiers::<u8>::line_width(bar, in_force));
    screen.measure(testing::screen());
    screen.render(Point::ORIGIN);
    testing::ops_log()
        .iter()
        .map(|op| op.to_line())
        .filter(|line| line.starts_with("line"))
        .collect()
}

/// One setting thickens every glyph in the bar, an app's chrome's included:
/// at 2, each stroke is two hairlines side by side.
#[test]
fn a_theme_stroke_of_two_draws_the_plus_two_pixels_wide() {
    assert_eq!(
        add_at_stroke(2),
        [
            "line        (436,27) -> (452,27)",
            "line        (436,28) -> (452,28)",
            "line        (443,20) -> (443,36)",
            "line        (444,20) -> (444,36)",
        ]
    );
}

/// Unset, as a zeroed `Metrics` leaves it, or at 1, the plus is drawn as
/// at 2: a glyph is never a hairline, which breaks up on the highlight's
/// dots when slanted.
#[test]
fn a_theme_stroke_of_zero_or_one_draws_the_plus_two_pixels_wide() {
    assert_eq!(add_at_stroke(0), add_at_stroke(2));
    assert_eq!(add_at_stroke(1), add_at_stroke(2));
}

/// A `.stroke` round the screen draws the chrome's glyph as wide, over the
/// theme's.
#[test]
fn a_stroke_round_the_bar_draws_the_plus_that_wide() {
    assert_eq!(add_under(1, 2), add_at_stroke(2));
    assert_eq!(add_under(3, 2), add_at_stroke(2));
}

/// The lines a toolbar draws for `glyph`, at the theme's stroke.
fn glyph_lines(glyph: fn(&xpui::Pen, xpui::Rect)) -> Vec<String> {
    testing::install();
    testing::reset();
    let bar = NavigationScreen::new(Text::new("x")).toolbar([BarButton::new(glyph, "Go", 1_u8)]);
    let mut screen = testing::lower(bar);
    screen.measure(testing::screen());
    screen.render(Point::ORIGIN);
    testing::ops_log()
        .iter()
        .map(|op| op.to_line())
        .filter(|line| line.starts_with("line"))
        .collect()
}

/// Previous points left from the square's left edge, and next is the same
/// mark mirrored across the square, so the pair reads as one control.
#[test]
fn the_chevrons_point_out_of_opposite_edges_of_one_square() {
    let left = glyph_lines(xpui_chrome::glyph::chevron_left);
    assert_eq!(
        left,
        [
            "line        (436,27) -> (452,35)",
            "line        (436,28) -> (452,36)",
            "line        (436,27) -> (452,19)",
            "line        (436,28) -> (452,20)",
        ]
    );
    // Swap the square's two edges, 436 and 452, through a placeholder.
    let mut mirrored: Vec<String> = left
        .iter()
        .map(|line| {
            line.replace("436", "#")
                .replace("452", "436")
                .replace('#', "452")
        })
        .collect();
    let mut right = glyph_lines(xpui_chrome::glyph::chevron_right);
    right.sort();
    mirrored.sort();
    assert_eq!(right, mirrored);
}
