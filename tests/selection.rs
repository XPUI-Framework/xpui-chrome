//! A selected list row is marked in the app's selection style: the
//! highlight's grey for an app that keeps it, the ring for one that picks
//! the ring, and the row's words drawn on the mark either way.
//!
//! A file of its own: `App::new` installs its navigator for the whole
//! process, and no test here navigates.

use xpui::host::RowField;
use xpui::testing::{self, DrawOp};
use xpui::{App, Ink, Rect, Screen, SelectionStyle, Shape, Text, View};
use xpui_chrome::Metrics;

struct Shelf;

impl Screen for Shelf {
    type Message = ();

    fn body(&self) -> impl View<()> {
        Text::new("Shelf")
    }

    fn update(&mut self, _message: ()) {}
}

fn cells(index: usize, field: RowField) -> Option<&'static str> {
    let title = *["Wi-Fi", "Storage"].get(index)?;
    (field == RowField::Title).then_some(title)
}

/// Two rows painted with the second selected, in an app that marks its
/// selections in `style`: the shapes drawn, where the second row's title
/// was drawn in the log, and that row's bounds.
fn second_row_selected(style: SelectionStyle) -> (Vec<(usize, DrawOp)>, usize, Rect) {
    testing::install();
    testing::reset();
    let _app = App::new(Shelf).selection_style(style);
    let metrics = Metrics::DEFAULT;
    xpui_chrome::draw_list(
        &testing::TestHost,
        &metrics,
        Rect::new(0, 60, 480, 400),
        2,
        1,
        &cells,
    );
    let ops = testing::ops_log();
    let title = ops
        .iter()
        .position(|op| matches!(op, DrawOp::Text { text, .. } if text == "Storage"))
        .expect("the selected row's title is drawn");
    let shapes = ops
        .into_iter()
        .enumerate()
        .filter(|(_, op)| matches!(op, DrawOp::Shape { .. }))
        .collect();
    let stride = metrics.list_row_height + metrics.list_row_gap;
    (
        shapes,
        title,
        Rect::new(0, 60 + stride, 480, metrics.list_row_height),
    )
}

/// The highlight: one light-grey fill over the row, rounded, before its
/// words, and no outline.
#[test]
fn a_row_in_a_highlight_app_is_filled_grey_behind_its_words() {
    let (shapes, title, row) = second_row_selected(SelectionStyle::highlight());
    let [
        (
            at,
            DrawOp::Shape {
                rect,
                shape,
                stroke,
                ink,
            },
        ),
    ] = shapes.as_slice()
    else {
        panic!("one shape, the highlight: {shapes:?}");
    };
    assert_eq!((*rect, *shape), (row, Shape::Rounded(6)));
    assert_eq!((*stroke, *ink), (None, Ink::LightGrey));
    assert!(*at < title, "behind the words");
}

/// The ring: no fill, and its 3-pixel outline after the words, inside the
/// row, so a row as wide as the panel keeps all of it.
#[test]
fn a_row_in_a_ring_app_is_ringed_over_its_words() {
    let (shapes, title, row) = second_row_selected(SelectionStyle::ring());
    let [
        (
            at,
            DrawOp::Shape {
                rect, stroke, ink, ..
            },
        ),
    ] = shapes.as_slice()
    else {
        panic!("one shape, the ring: {shapes:?}");
    };
    assert_eq!((*stroke, *ink), (Some(3), Ink::Black));
    assert_eq!(*rect, row, "its outer edge on the row's");
    assert!(*at > title, "over the words");
}
