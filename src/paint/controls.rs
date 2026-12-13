//! The components that show a value: hints, a progress bar, a slider and a
//! scroll indicator.

use xpui::host::{ControlState, Hint, HintWord, Surface};
use xpui::{Font, Rect};

use super::scale::{mul_div, scale};
use super::text::{centred_y, draw_truncated};
use xpui::host::{KeyRow, RowKey};

use crate::labels::Labels;
use crate::metrics::Metrics;

/// The hints along the bottom, one per key the device says it has.
///
/// Three things, because three parties own them: the band's size is the
/// caller's [`Metrics`], the words are its [`Labels`], and which word sits
/// over which key is the device's [`KeyRow`].
#[expect(clippy::too_many_arguments, reason = "the hints of `Chrome`'s call")]
pub fn draw_button_hints<C: Surface + ?Sized>(
    canvas: &C,
    metrics: &Metrics,
    labels: &Labels,
    keys: &KeyRow,
    back: &Hint,
    confirm: &Hint,
    previous: &Hint,
    next: &Hint,
) {
    // A board whose keys are not a row along the bottom reserves no band, and
    // there is nothing to draw in it. Labelling keys that are not there is
    // worse than labelling none: it tells you to press something the device
    // does not have.
    if metrics.button_hints_height <= 0 {
        return;
    }

    let size = canvas.screen_size();
    let band = Rect::new(
        0,
        size.height - metrics.button_hints_height,
        size.width,
        metrics.button_hints_height,
    );
    let font = Font::ui_small();

    // A rule above, matching the one under the header.
    canvas.draw_line(
        xpui::Point::new(0, band.y()),
        xpui::Point::new(size.width - 1, band.y()),
    );

    // The band is divided by the keys the board *has*, which is the length of
    // its row. A board with five keys and four things to say leaves the last
    // slot blank; dividing by four instead would slide every label off the key
    // it names.
    let slot_width = band.width() / keys.len().max(1) as i32;
    let y = centred_y(band, font);

    for (index, key) in keys.iter().enumerate() {
        // What the screen said about *this* key, not about this position: a
        // row that omits Back must not shift Back's hint onto Confirm's key.
        let (hint, standard) = match key {
            RowKey::Back => (back, labels.standard_hints[0]),
            RowKey::Confirm => (confirm, labels.standard_hints[1]),
            RowKey::Previous => (previous, labels.standard_hints[2]),
            RowKey::Next => (next, labels.standard_hints[3]),
            RowKey::Unassigned => continue,
        };

        // `None` from `label()` means "a word of your own", and `word()` says
        // which: the slot's own by default, one of the three a value
        // control's mode needs, or one of the two for walking a row; a word
        // newer than this crate falls back to the slot's own. `Some("")`
        // means the screen asked for blank.
        let label = match hint.label() {
            None => match hint.word() {
                HintWord::Edit => labels.mode_hints[0],
                HintWord::Done => labels.mode_hints[1],
                HintWord::Cancel => labels.mode_hints[2],
                HintWord::Left => labels.axis_hints[0],
                HintWord::Right => labels.axis_hints[1],
                _ => standard,
            },
            Some("") => continue,
            Some(text) => text,
        };
        let area = Rect::new(
            band.x() + slot_width * index as i32,
            band.y(),
            slot_width,
            band.height(),
        );
        let text_width = font.text_width(label).min(area.width());
        draw_truncated(
            canvas,
            area.x() + (area.width() - text_width) / 2,
            y,
            label,
            font,
            area.width() - metrics.spacing_small,
        );
    }
}

/// A determinate bar: an outline, filled up to `current`.
pub fn draw_progress_bar<C: Surface + ?Sized>(
    canvas: &C,
    metrics: &Metrics,
    rect: Rect,
    current: u32,
    total: u32,
) {
    // The bar is drawn to `rect` alone; `metrics` keeps the shape every
    // `draw_*` takes, for a backend that forwards to them all alike.
    let _ = metrics;
    canvas.stroke_rect(rect);
    if total == 0 || rect.width() <= 2 {
        return;
    }

    let inner = rect.width() - 2;
    // At most `inner`, since `current <= total`.
    let filled = mul_div(inner as u32, current.min(total), total) as i32;
    if filled > 0 {
        canvas.fill_rect(
            Rect::new(rect.x() + 1, rect.y() + 1, filled, rect.height() - 2),
            true,
        );
    }
}

/// Where the knob sits for `value`, and the track it slides along.
///
/// Shared by the painter and by `xpui`'s own touch-to-value conversion, which
/// reads [`Metrics::slider_side_inset`] and `slider_knob_width` through
/// `ThemeMetric`. The two agree because they use the same two numbers.
fn slider_knob(metrics: &Metrics, rect: Rect, value: i32, max: i32) -> Rect {
    let inset = metrics.slider_side_inset;
    // `.max(1)`, matching xpui's `value_at`, not `.max(0)`. The two divide by
    // the same number to convert between a position and a value; if one
    // saturates at 0 and the other at 1 they disagree on a track too narrow
    // for its own knob, and the knob sits outside the widget while the value
    // snaps between the extremes.
    let travel = (rect.width() - inset * 2 - metrics.slider_knob_width).max(1);
    let along = scale(travel, value, max);
    // Kept inside the widget even when the widget is narrower than the knob,
    // so it cannot overlap whatever sits beside it.
    let width = metrics.slider_knob_width.min(rect.width());
    Rect::new(
        (rect.x() + inset + along).min(rect.x() + rect.width() - width),
        rect.y() + (rect.height() - metrics.slider_knob_height).max(0) / 2,
        width,
        metrics.slider_knob_height.min(rect.height()),
    )
}

/// Track, fill and knob — and, when the keys are on it, the knob says so.
///
/// Three states on one bit of colour: the knob is the one part still painted
/// paper, so idle leaves it so, focus fills it with a dither, and an open
/// control adds one outline around the whole control. On a device with no
/// Left/Right pair that outline is the only sign that Previous and Next now
/// move the value.
pub fn draw_slider<C: Surface + ?Sized>(
    canvas: &C,
    metrics: &Metrics,
    rect: Rect,
    value: i32,
    max: i32,
    state: ControlState,
) {
    if max <= 0 || rect.width() <= 0 || rect.height() <= 0 {
        // No range means no position to show. `Slider` guards this too, but
        // these functions are public and a backend may call them directly.
        return;
    }
    let inset = metrics.slider_side_inset;
    let track = Rect::new(
        rect.x() + inset,
        rect.y() + (rect.height() - metrics.slider_track_height).max(0) / 2,
        (rect.width() - inset * 2).max(0),
        metrics.slider_track_height.min(rect.height()),
    );

    // Dithered rather than solid: on one bit, a solid track is
    // indistinguishable from the filled part of it.
    canvas.fill_rect_dither(track, true);

    let knob = slider_knob(metrics, rect, value, max);
    let filled = (knob.x() + knob.width() / 2 - track.x()).clamp(0, track.width());
    if filled > 0 {
        canvas.fill_rect(
            Rect::new(track.x(), track.y(), filled, track.height()),
            true,
        );
    }

    // **The knob carries the focus mark**, not the track. Filled before it is
    // outlined either way, so the track does not show through.
    if state == ControlState::Idle {
        canvas.fill_rect(knob, false);
    } else {
        canvas.fill_rect_dither(knob, true);
    }
    canvas.stroke_rect(knob);

    // An open control adds one outline. The knob's shade already says the keys
    // are here; this says they are *moving the value*.
    if state == ControlState::Editing {
        canvas.stroke_rect(rect);
    }
}

/// A thumb down the right edge, proportional to how much is showing.
///
/// Draws nothing when everything already fits — a full-height bar tells the
/// reader there is more to see when there is not.
pub fn draw_scroll_indicator<C: Surface + ?Sized>(
    canvas: &C,
    metrics: &Metrics,
    rect: Rect,
    content: i32,
    visible: i32,
    offset: i32,
) {
    if content <= visible || visible <= 0 || content <= 0 {
        return;
    }

    let x = rect.x() + rect.width() - metrics.scrollbar_width - metrics.scrollbar_inset;
    let track = Rect::new(x, rect.y(), metrics.scrollbar_width, rect.height());
    canvas.fill_rect_dither(track, true);

    // A minimum so a very long page still shows something grabbable, and a
    // maximum so a short track does not get a thumb longer than itself. The
    // indicator is drawn *after* the scroll view lifts its clip, so a spill
    // lands on whatever sits below the viewport rather than being trimmed away.
    let thumb_height = scale(track.height(), visible, content)
        .max(metrics.min_touch_size / 4)
        .min(track.height());
    let travel = (track.height() - thumb_height).max(0);
    let scrollable = (content - visible).max(1);
    let along = scale(travel, offset, scrollable);

    canvas.fill_rect(
        Rect::new(track.x(), track.y() + along, track.width(), thumb_height),
        true,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Metrics;

    const M: Metrics = Metrics::DEFAULT;

    /// The two ends, exactly, because a knob that stops short reads as a
    /// slider that cannot reach its own maximum.
    #[test]
    fn the_knob_reaches_both_ends() {
        let rect = Rect::new(16, 100, 448, 40);
        let left = slider_knob(&M, rect, 0, 100);
        let right = slider_knob(&M, rect, 100, 100);

        assert_eq!(
            left.x(),
            rect.x() + M.slider_side_inset,
            "hard left at zero"
        );
        assert_eq!(
            right.x() + right.width(),
            rect.x() + rect.width() - M.slider_side_inset,
            "hard right at the maximum"
        );
    }

    /// Monotonic: a larger value never moves the knob left. A rounding change
    /// that broke this would look like a slider that jitters backwards.
    #[test]
    fn the_knob_never_moves_backwards() {
        let rect = Rect::new(0, 0, 300, 40);
        let mut previous = i32::MIN;
        for value in 0..=100 {
            let x = slider_knob(&M, rect, value, 100).x();
            assert!(x >= previous, "value {value} moved the knob left");
            previous = x;
        }
    }

    /// A widget smaller than its own knob, in **both** directions.
    ///
    /// `travel` saturates at 1 rather than 0, matching xpui's `value_at`, and
    /// the knob is clamped to the rect on each axis independently: a rect 40
    /// tall against a 22-tall knob never binds the height clamp, so the short
    /// case has to be its own.
    #[test]
    fn a_widget_smaller_than_the_knob_keeps_the_knob_inside_it() {
        for rect in [
            Rect::new(10, 0, 8, 40),  // narrow
            Rect::new(10, 0, 200, 6), // short
            Rect::new(10, 0, 8, 6),   // both
        ] {
            for value in [0, 50, 100] {
                let knob = slider_knob(&M, rect, value, 100);
                assert!(
                    knob.x() >= rect.x(),
                    "left edge escaped, {rect:?} at {value}"
                );
                assert!(
                    knob.x() + knob.width() <= rect.x() + rect.width(),
                    "right edge escaped, {rect:?} at {value}"
                );
                assert!(
                    knob.y() >= rect.y(),
                    "top edge escaped, {rect:?} at {value}"
                );
                assert!(
                    knob.y() + knob.height() <= rect.y() + rect.height(),
                    "bottom edge escaped, {rect:?} at {value}"
                );
            }
        }
    }

    #[test]
    fn a_zero_maximum_does_not_divide_by_it() {
        let knob = slider_knob(&M, Rect::new(0, 0, 200, 40), 5, 0);
        assert_eq!(knob.x(), M.slider_side_inset);
    }
}
