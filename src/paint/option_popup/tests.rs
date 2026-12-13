//! Where a dialog and its rows land, and that a tap's rows are the painted ones.

use xpui::Rect;

use super::{option_popup_layout, option_popup_row_rect};
use crate::Metrics;

#[test]
fn three_options_land_centred_on_a_480_by_800_panel() {
    xpui::testing::install();
    let layout = option_popup_layout(&Metrics::DEFAULT, "Typeface", 3);
    assert_eq!(layout.frame, Rect::new(48, 311, 384, 177));
    assert_eq!(layout.first_row, Rect::new(62, 354, 356, 40));
    assert_eq!((layout.stride, layout.visible), (40, 3));
}

/// More options than the panel holds: as tall as it fits, and no taller.
#[test]
fn a_long_dialog_stops_at_the_panel() {
    xpui::testing::install();
    let layout = option_popup_layout(&Metrics::DEFAULT, "Language", 30);
    assert_eq!(layout.visible, 18);
    assert!(layout.frame.height() <= 800);
}

/// The hit-test reads the layout the painter does: row `n` is the first row
/// moved down `stride * n`, and past the last option there is none.
#[test]
fn every_row_answers_taps_where_it_is_painted() {
    xpui::testing::install();
    let layout = option_popup_layout(&Metrics::DEFAULT, "Typeface", 3);
    let options = |_: usize| Some("A face");
    for index in 0..layout.visible {
        let row = layout.first_row;
        let expected = Rect::new(
            row.x(),
            row.y() + layout.stride * index as i32,
            row.width(),
            row.height(),
        );
        let found = option_popup_row_rect(&Metrics::DEFAULT, "Typeface", &options, 3, index);
        assert_eq!(found, Some(expected));
    }
    assert_eq!(
        option_popup_row_rect(&Metrics::DEFAULT, "Typeface", &options, 3, 3),
        None
    );
}
