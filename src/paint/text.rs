//! Placing a line of text inside a band, and cutting one that does not fit.

use xpui::host::{Surface, text_layout};
use xpui::{Font, Ink, Point, Rect};

/// Vertically centres a line of `font` inside `band`.
///
/// Text is drawn from its top-left, so a label centred by eye against a band's
/// midpoint sits half a line too low.
pub(super) fn centred_y(band: Rect, font: Font) -> i32 {
    band.y() + (band.height() - font.line_height()).max(0) / 2
}

/// Draws `text` clipped to `width`, cutting whole characters and appending an
/// ellipsis rather than letting it run into whatever is beside it.
///
/// The core's cut, so a header and a `Text` cut a title the same way.
pub(super) fn draw_truncated<C: Surface + ?Sized>(
    canvas: &C,
    x: i32,
    y: i32,
    text: &str,
    font: Font,
    width: i32,
) {
    text_layout::draw_truncated(canvas, Point::new(x, y), text, font, width, Ink::Black);
}
