//! The themed list: how tall a row is, how many fit, and how one is drawn.

use xpui::host::{RowField, Surface};
use xpui::{Font, Insets, Rect, SelectionStyle, Shape};

use super::text::{centred_y, draw_truncated};
use crate::metrics::Metrics;

/// How many of `rows` will actually be painted into `rect`.
///
/// `draw_list` stops before a row that does not fit, so the space it leaves
/// can be up to one row's stride. A caller that needs to know where the list
/// really ends has to ask rather than divide.
pub fn rows_that_fit<'a>(
    metrics: &Metrics,
    rect: Rect,
    rows: usize,
    row: &dyn Fn(usize, RowField) -> Option<&'a str>,
) -> usize {
    let height = row_height(metrics, rows, row);
    let stride = height + metrics.list_row_gap;
    (0..rows)
        .take_while(|index| {
            let top = rect.y() + stride * *index as i32;
            top + height <= rect.y() + rect.height()
        })
        .count()
}

/// The height every row in this list gets.
///
/// Uniform across the list, and chosen by whether **any** row carries a
/// subtitle — the same rule `xpui`'s `List` measures with, so the two agree
/// about how tall a list is.
pub fn row_height<'a>(
    metrics: &Metrics,
    rows: usize,
    row: &dyn Fn(usize, RowField) -> Option<&'a str>,
) -> i32 {
    let has_subtitle = (0..rows).any(|index| row(index, RowField::Subtitle).is_some());
    if has_subtitle {
        metrics.list_row_height_with_subtitle
    } else {
        metrics.list_row_height
    }
}

/// The themed list, drawing only the rows that fit entirely inside `rect`.
pub fn draw_list<'a, C: Surface + ?Sized>(
    canvas: &C,
    metrics: &Metrics,
    rect: Rect,
    rows: usize,
    selected: i32,
    row: &dyn Fn(usize, RowField) -> Option<&'a str>,
) {
    let height = row_height(metrics, rows, row);
    let stride = height + metrics.list_row_gap;

    for index in 0..rows {
        let top = rect.y() + stride * index as i32;
        // A partially visible row reads as a rendering fault rather than as
        // "there is more below", which is what the scroll indicator is for.
        if top + height > rect.y() + rect.height() {
            break;
        }
        let bounds = Rect::new(rect.x(), top, rect.width(), height);
        draw_row(
            canvas,
            metrics,
            bounds,
            index as i32 == selected,
            index,
            row,
        );
    }
}

/// What a row's value is given of `room`, beside a title `title` wide and a
/// `gap`, and the gap kept: all it needs while both fit; else what it needs
/// up to half the room past the gap, or all the title leaves when that is
/// more, and a value cut to that keeps twice the gap, so the two never read
/// as one phrase.
fn value_share(room: i32, title: i32, value: i32, gap: i32) -> (i32, i32) {
    let half = (room - gap) / 2;
    if title.saturating_add(gap).saturating_add(value) <= room || value <= half {
        return (value, gap);
    }
    let gap = gap.saturating_mul(2);
    (value.min(half.max(room - title - gap)).max(0), gap)
}

/// The corner of the selected row's highlight: Lyra's `listRowRadius`.
const HIGHLIGHT_RADIUS: i32 = 6;

/// The most a selection mark grows outside what it marks: an outline is
/// drawn round the row this far in, so a ring stays inside a row as wide as
/// the panel.
const MARK_REACH: i32 = 7;

pub(super) fn draw_row<'a, C: Surface + ?Sized>(
    canvas: &C,
    metrics: &Metrics,
    bounds: Rect,
    selected: bool,
    index: usize,
    row: &dyn Fn(usize, RowField) -> Option<&'a str>,
) {
    // The app's selection style: its fill behind the words, which stay
    // black, and its outline over them. The highlight, CrossPoint's Lyra
    // one, unless the app keeps another. Never an inverted fill: text is
    // always ink, so ink-on-ink would erase the label.
    let shape = Shape::Rounded(HIGHLIGHT_RADIUS);
    if selected {
        SelectionStyle::current().draw_background(canvas, bounds, shape);
    }

    let marker = metrics.selection_marker_width;

    let text_x = bounds.x() + marker + metrics.spacing_small * 2;
    let mut room = bounds.width() - (text_x - bounds.x()) - metrics.spacing_small * 2;

    let title_font = Font::ui();
    let subtitle = row(index, RowField::Subtitle);

    if let Some(value) = row(index, RowField::Value) {
        let value_font = Font::ui();
        // The title and the value share the row, CrossPoint's label on the
        // left and value on the right: each keeps its width while both fit;
        // past that the narrower keeps its own, up to half, and the other
        // has the rest.
        let title = row(index, RowField::Title).map_or(0, |title| title_font.text_width(title));
        let words = subtitle.map_or(title, |line| title.max(Font::ui_small().text_width(line)));
        let (width, gap) = value_share(
            room,
            words,
            value_font.text_width(value),
            metrics.spacing_small * 2,
        );
        let width = width.min(room.max(0));
        draw_truncated(
            canvas,
            bounds.x() + bounds.width() - metrics.spacing_small * 2 - width,
            centred_y(bounds, value_font),
            value,
            value_font,
            width,
        );
        room -= width + gap;
    }

    // No early return: the outline goes over whatever the row drew.
    if let Some(title) = row(index, RowField::Title) {
        draw_title(canvas, bounds, text_x, room, title, title_font, subtitle);
    }
    if selected {
        SelectionStyle::current().draw_overlay(
            canvas,
            bounds.inset(Insets::all(MARK_REACH)),
            shape,
        );
    }
}

/// The row's `title`, and its `subtitle` under it as one block, in `room`
/// from `text_x`.
#[inline(always)]
fn draw_title<C: Surface + ?Sized>(
    canvas: &C,
    bounds: Rect,
    text_x: i32,
    room: i32,
    title: &str,
    title_font: Font,
    subtitle: Option<&str>,
) {
    match subtitle {
        // Two lines: the pair is centred as a block, not each line separately.
        Some(subtitle) => {
            let small = Font::ui_small();
            let block = title_font.line_height() + small.line_height();
            let top = bounds.y() + (bounds.height() - block).max(0) / 2;
            draw_truncated(canvas, text_x, top, title, title_font, room);
            draw_truncated(
                canvas,
                text_x,
                top + title_font.line_height(),
                subtitle,
                small,
                room,
            );
        }
        None => draw_truncated(
            canvas,
            text_x,
            centred_y(bounds, title_font),
            title,
            title_font,
            room,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::value_share;

    /// Each keeps its width while both fit; a long one gives way to a short
    /// one, and a cut value keeps twice the gap; two long ones have half
    /// each.
    #[test]
    fn a_row_shares_its_width_between_title_and_value() {
        assert_eq!(value_share(108, 30, 40, 8), (40, 8), "both fit");
        assert_eq!(
            value_share(108, 20, 200, 8),
            (72, 16),
            "a long value takes what a short title leaves, a clear gap away"
        );
        assert_eq!(
            value_share(108, 200, 20, 8),
            (20, 8),
            "a short value keeps its width and the gap"
        );
        assert_eq!(
            value_share(108, 200, 200, 8),
            (50, 16),
            "two long ones: half each"
        );
        assert_eq!(
            value_share(108, 70, 60, 8),
            (50, 16),
            "a value past half yields to the title"
        );
    }
}
