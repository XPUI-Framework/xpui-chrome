//! What the components actually put on the panel.
//!
//! These paint through `xpui`'s fake host, which records every primitive, so
//! each assertion is about pixels-as-drawn rather than about intent.

use xpui::host::{Chrome, ControlState, FontId, FontStyle, Hint, IconRef, RowField, Surface};
use xpui::host::{KeyRow, RowKey};
use xpui::testing::{self, DrawOp, RectKind, TestHost};
use xpui::{Font, Point, Rect, Renderer, Size};
use xpui_chrome::{Labels, Metrics};

const METRICS: Metrics = Metrics::DEFAULT;
const LABELS: Labels = Labels::ENGLISH;
const KEYS: KeyRow = KeyRow::READER;

/// Three keys along the bottom, and one of them is Back.
///
/// The arrangement both Pimoroni boards have, which a painter that takes a
/// three-key row to mean "no Back key" cannot express;
/// `a_row_labels_its_keys_by_job_not_by_position` pins that. Confirm
/// **first**, Back second — deliberately not any real board's order.
///
/// A row in canonical order cannot tell a painter that reads `RowKey` from one
/// that just walks its slots, because position and job coincide. This one can:
/// a positional painter puts Back over slot 0 and gets it backwards. The
/// Pimoroni boards use `[Back, Confirm, Unassigned]`, which is why the fixture
/// cannot.
const BADGE_KEYS: KeyRow = KeyRow::new(&[RowKey::Confirm, RowKey::Back, RowKey::Unassigned]);

/// An application that supplies its own words for the mode.
///
/// Not English, so a framework that hard-coded "Edit" anywhere would be visible
/// here rather than hiding behind a default that happens to match.
const TRANSLATED_LABELS: Labels = Labels {
    mode_hints: ["Ajustar", "Pronto", "Cancelar"],
    axis_hints: ["Esquerda", "Direita"],
    ..Labels::ENGLISH
};

/// Makes each test backend a canvas by handing every primitive to `xpui`'s
/// fake host, which records it: `plain_chrome!` paints on the backend itself.
macro_rules! on_the_test_host {
    ($($backend:ty),*) => {$(
        impl Surface for $backend {
            fn screen_size(&self) -> Size {
                TestHost.screen_size()
            }
            fn clear(&self) {
                TestHost.clear();
            }
            fn draw_text(&self, origin: Point, text: &str, font: FontId, style: FontStyle) {
                TestHost.draw_text(origin, text, font, style);
            }
            fn fill_rect(&self, rect: Rect, black: bool) {
                TestHost.fill_rect(rect, black);
            }
            fn stroke_rect(&self, rect: Rect) {
                TestHost.stroke_rect(rect);
            }
            fn draw_line(&self, from: Point, to: Point) {
                TestHost.draw_line(from, to);
            }
            fn fill_rect_dither(&self, rect: Rect, light: bool) {
                TestHost.fill_rect_dither(rect, light);
            }
            fn scrim(&self, rect: Rect) {
                TestHost.scrim(rect);
            }
            fn set_clip(&self, rect: Option<Rect>) {
                TestHost.set_clip(rect);
            }
            fn draw_image(&self, origin: Point, data: &[u8], size: Size) {
                TestHost.draw_image(origin, data, size);
            }
            fn draw_icon(&self, origin: Point, icon: IconRef) {
                TestHost.draw_icon(origin, icon);
            }
            fn icon_size(&self, icon: IconRef) -> i32 {
                TestHost.icon_size(icon)
            }
        }
    )*};
}

on_the_test_host!(Plain, Badge, Translated);

/// A backend that is nothing but the fake host, wearing this crate's `Chrome`.
///
/// It exists to prove the macro produces a real `Chrome` impl, and that the
/// impl paints on the backend it was written for.
struct Plain;

xpui_chrome::plain_chrome! {
    for Plain,
    metrics: |_backend| &METRICS,
    labels: |_backend| &LABELS,
    keys: |_backend| &KEYS,
    request_update: |_backend| {},
}

/// The same, wearing a three-key row that is not in canonical order.
struct Badge;

xpui_chrome::plain_chrome! {
    for Badge,
    metrics: |_backend| &METRICS,
    labels: |_backend| &LABELS,
    keys: |_backend| &BADGE_KEYS,
    request_update: |_backend| {},
}

struct Translated;

xpui_chrome::plain_chrome! {
    for Translated,
    metrics: |_backend| &METRICS,
    labels: |_backend| &TRANSLATED_LABELS,
    keys: |_backend| &KEYS,
    request_update: |_backend| {},
}

fn start() -> Plain {
    testing::install();
    testing::reset();
    Plain
}

/// One row's three fields.
type Cells = (&'static str, Option<&'static str>, Option<&'static str>);

/// Rows the tests draw, so each case says only what it varies.
///
/// `use<>` because the closure copies the cells out: without it, Rust 2024
/// captures the argument's lifetime and a `rows(&[..])` temporary cannot
/// outlive its own statement.
fn rows(cells: &[Cells]) -> impl Fn(usize, RowField) -> Option<&'static str> + use<> {
    let cells = cells.to_vec();
    move |index, field| {
        let (title, subtitle, value) = *cells.get(index)?;
        match field {
            RowField::Title => Some(title),
            RowField::Subtitle => subtitle,
            RowField::Value => value,
        }
    }
}

// -- the invariant that matters most ---------------------------------------

/// A dialog paints its rows and separately reports where they are for
/// hit-testing. If those two derivations drift, tapping row 3 selects row 2 —
/// and nothing about the screen looks wrong, so only a test catches it.
#[test]
fn every_dialog_row_is_painted_where_hit_testing_says_it_is() {
    let backend = start();
    let options = ["Serif", "Sans", "Mono", "Slab"];
    let get = |index: usize| options.get(index).copied();

    for index in 0..options.len() {
        testing::reset();
        backend.draw_option_popup("Font", &get, options.len(), index as i32);

        // A selected row is highlighted over exactly the rect it was painted
        // in, and the highlight is the one grey drawn. So equality, not "the
        // label is somewhere inside" — a row shifted by less than its own
        // height, or by any amount across, passes that.
        let painted = greys(&testing::ops_log()).map(|(_, rect)| rect);

        assert_eq!(
            backend.option_popup_row_rect("Font", &get, options.len(), index),
            painted,
            "row {index} answers taps somewhere other than where it was painted"
        );
    }
}

#[test]
fn a_dialog_reports_no_rect_past_its_last_row() {
    let backend = start();
    let get = |index: usize| ["A", "B"].get(index).copied();

    assert!(backend.option_popup_row_rect("T", &get, 2, 1).is_some());
    assert!(
        backend.option_popup_row_rect("T", &get, 2, 2).is_none(),
        "asking past the end must not invent a row"
    );
}

/// A dialog sits over content, so it has to clear its own background before
/// painting or the screen behind shows through its text.
#[test]
fn a_dialog_clears_its_own_background_first() {
    let backend = start();
    let get = |index: usize| ["A", "B"].get(index).copied();
    backend.draw_option_popup("Pick", &get, 2, 0);

    let first_rect = testing::ops_log().into_iter().find_map(|op| match op {
        DrawOp::Rect { rect, kind, black } => Some((rect, kind, black)),
        _ => None,
    });

    let (_, kind, black) = first_rect.expect("the dialog painted a rectangle");
    assert_eq!(kind, RectKind::Filled);
    assert!(!black, "the first thing a dialog paints is its background");
}

// -- lists -----------------------------------------------------------------

/// Where the grey drawn among `ops` ends, and the rect it covers: the
/// highlight behind a selected row, painted as dithered rows. `None` when
/// nothing is grey.
fn greys(ops: &[DrawOp]) -> Option<(usize, Rect)> {
    let mut found: Option<(usize, Rect)> = None;
    for (at, op) in ops.iter().enumerate() {
        if let DrawOp::Rect {
            rect,
            kind: RectKind::Dither,
            ..
        } = op
        {
            let covered = match found {
                None => *rect,
                Some((_, seen)) => {
                    let (left, top) = (seen.x().min(rect.x()), seen.y().min(rect.y()));
                    let right = seen.right().max(rect.right());
                    let bottom = seen.bottom().max(rect.bottom());
                    Rect::new(left, top, right - left, bottom - top)
                }
            };
            found = Some((at, covered));
        }
    }
    found
}

#[test]
fn a_list_draws_every_row_it_was_given() {
    let backend = start();
    let cells = rows(&[
        ("Wi-Fi", None, Some("Off")),
        ("Storage", Some("3.1 GB free"), None),
        ("About", None, None),
    ]);

    backend.draw_list(Rect::new(0, 0, 400, 400), 3, -1, &cells);

    let drawn: Vec<String> = testing::drawn_text()
        .into_iter()
        .map(|(_, _, text, _, _)| text)
        .collect();

    for expected in ["Wi-Fi", "Off", "Storage", "3.1 GB free", "About"] {
        assert!(
            drawn.contains(&expected.to_string()),
            "missing {expected} in {drawn:?}"
        );
    }
}

/// Selection cannot invert the row — text is always ink, so ink-on-ink would
/// erase the label. It is CrossPoint's Lyra highlight instead: light grey,
/// rounded, over the whole row, behind its words, with no bar and no
/// outline.
#[test]
fn the_selected_row_is_marked_without_hiding_its_label() {
    let backend = start();
    let cells = rows(&[("One", None, None), ("Two", None, None)]);

    backend.draw_list(Rect::new(0, 0, 400, 400), 2, 1, &cells);

    let ops = testing::ops_log();
    let (at, rect) = greys(&ops).expect("one row is marked");
    let stride = METRICS.list_row_height + METRICS.list_row_gap;
    assert_eq!(rect, Rect::new(0, stride, 400, METRICS.list_row_height));
    // Rounded: its first row is cut in at both ends, by a 6-pixel corner.
    let top = ops.iter().find_map(|op| match op {
        DrawOp::Rect {
            rect,
            kind: RectKind::Dither,
            ..
        } => Some(*rect),
        _ => None,
    });
    assert_eq!(top, Some(Rect::new(4, stride, 392, 1)));
    assert!(
        !ops.iter().any(|op| matches!(
            op,
            DrawOp::Rect {
                kind: RectKind::Filled,
                black: true,
                ..
            } | DrawOp::Rect {
                kind: RectKind::Stroked,
                ..
            }
        )),
        "no bar and no outline: {ops:?}"
    );

    let label = ops
        .iter()
        .position(|op| matches!(op, DrawOp::Text { text, .. } if text.as_str() == "Two"));
    assert!(
        label.is_some_and(|label| label > at),
        "and the selected row's own label is drawn over it: {ops:?}"
    );
}

/// A row half off the bottom reads as a rendering fault. The list stops
/// instead, and the scroll indicator is what says there is more.
#[test]
fn a_list_stops_before_a_row_that_would_be_clipped() {
    let backend = start();
    let cells = rows(&[
        ("One", None, None),
        ("Two", None, None),
        ("Three", None, None),
    ]);

    // Room for two rows and most of a third.
    let stride = METRICS.list_row_height + METRICS.list_row_gap;
    backend.draw_list(Rect::new(0, 0, 400, stride * 2 + 10), 3, -1, &cells);

    let drawn: Vec<String> = testing::drawn_text()
        .into_iter()
        .map(|(_, _, text, _, _)| text)
        .collect();
    assert_eq!(
        drawn,
        vec!["One", "Two"],
        "the third row was cut, not clipped"
    );
}

/// A row with a subtitle gets the taller height, or the two lines collide.
#[test]
fn a_subtitle_row_uses_the_taller_row_height() {
    let backend = start();
    let with = rows(&[("A", Some("sub"), None), ("B", Some("sub"), None)]);
    backend.draw_list(Rect::new(0, 0, 400, 400), 2, -1, &with);

    let tall: Vec<i32> = testing::drawn_text()
        .into_iter()
        .filter(|(_, _, text, _, _)| text == "A" || text == "B")
        .map(|(_, y, _, _, _)| y)
        .collect();

    let gap = tall[1] - tall[0];
    assert_eq!(
        gap,
        METRICS.list_row_height_with_subtitle + METRICS.list_row_gap,
        "rows with subtitles are spaced by the taller stride"
    );
}

// -- the rest --------------------------------------------------------------

/// A full-height scrollbar tells the reader there is more to see when there is
/// not, so nothing is drawn when the content already fits.
#[test]
fn a_scroll_indicator_stays_away_when_everything_fits() {
    let backend = start();
    backend.draw_scroll_indicator(Rect::new(0, 0, 480, 700), 300, 700, 0);
    assert!(
        testing::ops_log().is_empty(),
        "content shorter than the window needs no indicator"
    );

    testing::reset();
    backend.draw_scroll_indicator(Rect::new(0, 0, 480, 700), 1400, 700, 0);
    assert!(
        !testing::ops_log().is_empty(),
        "and content taller than it does"
    );
}

/// The thumb tracks the offset, and reaches the bottom at the bottom.
#[test]
fn the_scroll_thumb_travels_with_the_offset() {
    let backend = start();
    let track = Rect::new(0, 0, 480, 700);

    let thumb_y = |offset: i32| {
        testing::reset();
        backend.draw_scroll_indicator(track, 1400, 700, offset);
        testing::ops_log()
            .into_iter()
            .filter_map(|op| match op {
                DrawOp::Rect {
                    rect,
                    kind: RectKind::Filled,
                    ..
                } => Some(rect.y()),
                _ => None,
            })
            .next_back()
            .expect("a thumb was drawn")
    };

    let top = thumb_y(0);
    let middle = thumb_y(350);
    let bottom = thumb_y(700);

    assert_eq!(top, 0, "at the top it sits at the top");
    assert!(
        top < middle && middle < bottom,
        "and it moves monotonically"
    );
    assert_eq!(
        bottom + 350,
        700,
        "at the bottom its lower edge meets the track's"
    );
}

/// `Hint::None` is the only one that blanks a slot. `Hint::Standard` means
/// "your own label", which is a label.
#[test]
fn hint_slots_distinguish_standard_from_blank() {
    let backend = start();
    backend.draw_button_hints(
        &Hint::Standard,
        &Hint::text("Save"),
        &Hint::None,
        &Hint::None,
    );

    let drawn: Vec<String> = testing::drawn_text()
        .into_iter()
        .map(|(_, _, text, _, _)| text)
        .collect();

    assert!(
        drawn.contains(&"Back".to_string()),
        "Standard drew its own label"
    );
    assert!(
        drawn.contains(&"Save".to_string()),
        "Text drew the screen's"
    );
    assert_eq!(drawn.len(), 2, "and the two blanked slots drew nothing");
}

/// Edit, Done and Cancel are the board's words, exactly as Back and Select are.
///
/// The framework says *which* word it wants and never what it is: it does not
/// know what language the reader uses. A board that supplies its own gets its
/// own, and this asserts that with words no default could produce by accident.
#[test]
fn the_mode_words_come_from_the_board() {
    testing::install();
    testing::reset();
    Translated.draw_button_hints(&Hint::Cancel, &Hint::Done, &Hint::Edit, &Hint::None);

    let drawn: Vec<String> = testing::drawn_text()
        .into_iter()
        .map(|(_, _, text, _, _)| text)
        .collect();

    assert!(drawn.contains(&"Cancelar".to_string()), "Cancel: {drawn:?}");
    assert!(drawn.contains(&"Pronto".to_string()), "Done: {drawn:?}");
    assert!(drawn.contains(&"Ajustar".to_string()), "Edit: {drawn:?}");

    // And the default board keeps English, so the three are read from the
    // metrics rather than from one shared constant.
    testing::reset();
    Plain.draw_button_hints(&Hint::Cancel, &Hint::Done, &Hint::Edit, &Hint::None);
    let drawn: Vec<String> = testing::drawn_text()
        .into_iter()
        .map(|(_, _, text, _, _)| text)
        .collect();
    assert!(drawn.contains(&"Cancel".to_string()), "{drawn:?}");
    assert!(drawn.contains(&"Done".to_string()), "{drawn:?}");
    assert!(drawn.contains(&"Edit".to_string()), "{drawn:?}");
}

/// Left and Right are the board's words, each over the key it names: Left
/// over Previous and Right over Next, leftmost first on a reader's row.
///
/// Mutation that must go red: swap `axis_hints[0]` and `axis_hints[1]` in
/// the painter, or draw the slot's standard word for either.
#[test]
fn the_axis_words_come_from_the_board_over_their_keys() {
    let drawn = |labels: fn(&Hint, &Hint)| {
        testing::reset();
        labels(&Hint::Left, &Hint::Right);
        let mut drawn: Vec<(i32, String)> = testing::drawn_text()
            .into_iter()
            .map(|(x, _, text, _, _)| (x, text))
            .collect();
        drawn.sort_by_key(|(x, _)| *x);
        drawn.into_iter().map(|(_, text)| text).collect::<Vec<_>>()
    };
    testing::install();
    let translated =
        drawn(|left, right| Translated.draw_button_hints(&Hint::None, &Hint::None, left, right));
    assert_eq!(translated, ["Esquerda", "Direita"]);
    let plain = drawn(|left, right| Plain.draw_button_hints(&Hint::None, &Hint::None, left, right));
    assert_eq!(plain, ["Left", "Right"], "and English by default");
}

/// Each mode word reaches its own slot, not merely all three somewhere.
///
/// The failure this catches is a resolver that maps every `HintWord` to
/// `mode_hints[0]`, or indexes the array by slot: all three words appear, so an
/// assertion that only asks "is Done on screen" passes while the bar tells a
/// person to press the wrong key.
#[test]
fn each_mode_word_lands_on_the_key_it_names() {
    testing::install();
    testing::reset();
    // Back, Confirm, Previous, Next — so the leftmost drawn is Back's.
    Translated.draw_button_hints(&Hint::Cancel, &Hint::Done, &Hint::None, &Hint::None);

    let mut drawn: Vec<(i32, String)> = testing::drawn_text()
        .into_iter()
        .map(|(x, _, text, _, _)| (x, text))
        .collect();
    drawn.sort_by_key(|(x, _)| *x);

    assert_eq!(
        drawn
            .iter()
            .map(|(_, text)| text.as_str())
            .collect::<Vec<_>>(),
        vec!["Cancelar", "Pronto"],
        "Cancel sits over Back and Done over Confirm, in that order"
    );
}

/// A row labels its keys by what each one does, not by where it sits.
///
/// A painter that takes a row of three to *mean* a badge with no Back key
/// drops Back and starts at Confirm — every label one place left of the key it
/// names.
///
/// The fixture row is deliberately out of canonical order, because that is the
/// only arrangement that can tell the two painters apart. Mutation that must
/// go red: replace the `RowKey` match with `[back, confirm, previous, next]`
/// indexed by slot.
#[test]
fn a_row_labels_its_keys_by_job_not_by_position() {
    testing::install();
    testing::reset();
    Badge.draw_button_hints(
        &Hint::Standard,
        &Hint::Standard,
        &Hint::Standard,
        &Hint::Standard,
    );

    let drawn = testing::drawn_text();
    let slot = Renderer::screen_size().width / 3;
    let font = Font::ui_small();

    assert_eq!(
        drawn.len(),
        2,
        "two keys have a job and the third has none: {drawn:?}"
    );

    // The row is [Confirm, Back, Unassigned], so Select comes first.
    for (index, expected) in [(0, "Select"), (1, "Back")] {
        let (x, _, text, _, _) = &drawn[index];
        assert_eq!(text, expected, "slot {index} names the key's own job");

        // A relationship, not a range: the label's centre sits at its slot's
        // centre. `(0..slot).contains(x)` passes a 72-pixel drift, which puts a
        // label straddling the boundary between two keys.
        let centre = x + font.text_width(text) / 2;
        let want = slot * index as i32 + slot / 2;
        assert!(
            (centre - want).abs() <= 1,
            "slot {index}: {text:?} is centred at {centre}, its key at {want}"
        );
    }

    // Again with a distinct label per slot. The pass above cannot tell which
    // `Hint` reached which key, because `Standard` resolves through the row
    // either way — so routing the screen's own words is checked separately.
    testing::reset();
    Badge.draw_button_hints(
        &Hint::text("MINE-BACK"),
        &Hint::text("MINE-OK"),
        &Hint::text("MINE-PREV"),
        &Hint::text("MINE-NEXT"),
    );
    let drawn: Vec<String> = testing::drawn_text()
        .into_iter()
        .map(|(_, _, text, _, _)| text)
        .collect();
    assert_eq!(
        drawn,
        vec!["MINE-OK".to_string(), "MINE-BACK".to_string()],
        "each key gets the hint for its own job, in the row's order"
    );
}

#[test]
fn a_progress_bar_fills_in_proportion() {
    let backend = start();
    let bar = Rect::new(0, 0, 102, 10);

    let filled_width = |current: u32| {
        testing::reset();
        backend.draw_progress_bar(bar, current, 100);
        testing::ops_log()
            .into_iter()
            .find_map(|op| match op {
                DrawOp::Rect {
                    rect,
                    kind: RectKind::Filled,
                    ..
                } => Some(rect.width()),
                _ => None,
            })
            .unwrap_or(0)
    };

    assert_eq!(filled_width(0), 0, "empty draws no fill at all");
    assert_eq!(filled_width(50), 50);
    assert_eq!(filled_width(100), 100, "full fills the whole interior");
}

/// A bar that overran its total would paint outside its own outline.
#[test]
fn a_progress_bar_cannot_overrun_its_outline() {
    let backend = start();
    let bar = Rect::new(0, 0, 102, 10);
    backend.draw_progress_bar(bar, 500, 100);

    let fill = testing::ops_log()
        .into_iter()
        .find_map(|op| match op {
            DrawOp::Rect {
                rect,
                kind: RectKind::Filled,
                ..
            } => Some(rect),
            _ => None,
        })
        .expect("a fill was drawn");

    assert!(
        fill.x() + fill.width() <= bar.x() + bar.width(),
        "the fill stayed inside: {fill:?} in {bar:?}"
    );
}

/// Both ends of a slider must be reachable, and the knob must never leave the
/// track — that is what makes the value the user sees match the one stored.
#[test]
fn a_slider_knob_stays_on_its_track_at_both_ends() {
    let backend = start();
    let bounds = Rect::new(0, 0, 300, 44);

    let knob = |value: i32| {
        testing::reset();
        backend.draw_slider(bounds, value, 100, ControlState::Idle);
        // The knob is the last stroked rect: track, fill, knob-clear, knob.
        testing::ops_log()
            .into_iter()
            .filter_map(|op| match op {
                DrawOp::Rect {
                    rect,
                    kind: RectKind::Stroked,
                    ..
                } => Some(rect),
                _ => None,
            })
            .next_back()
            .expect("a knob was drawn")
    };

    let low = knob(0);
    let high = knob(100);

    assert!(low.x() >= bounds.x(), "the knob starts inside the widget");
    assert!(
        high.x() + high.width() <= bounds.x() + bounds.width(),
        "and ends inside it: {high:?}"
    );
    assert!(low.x() < high.x(), "and moves right as the value rises");
}

/// The three states are three pictures, painted.
///
/// The recorded state reaching the painter is not the same as the painter doing
/// anything with it — a chrome that ignored it would still record three
/// different calls while showing one frame. This asserts the ink.
///
/// It is the whole point of the mode: on a device with no Left/Right pair,
/// opening a value changes what four keys do, and a repaint that looks
/// identical spends a second of an e-ink panel saying nothing.
#[test]
fn a_slider_paints_its_three_states_differently() {
    let paint = |state| {
        let backend = start();
        backend.draw_slider(Rect::new(0, 0, 300, 44), 50, 100, state);
        testing::render(&testing::ops_log())
    };

    let idle = paint(ControlState::Idle);
    let focused = paint(ControlState::Focused);
    let editing = paint(ControlState::Editing);

    assert_ne!(idle, focused, "a focused control has to show that it is");
    assert_ne!(
        focused, editing,
        "and an open one has to be told apart from a merely focused one"
    );
    assert_ne!(idle, editing, "which makes all three distinct");
}

/// The knob is cleared before it is outlined, or the dithered track shows
/// through it and the two read as one grey smear.
#[test]
fn a_slider_knob_is_opaque_over_its_track() {
    let backend = start();
    backend.draw_slider(Rect::new(0, 0, 300, 44), 50, 100, ControlState::Idle);

    let kinds: Vec<RectKind> = testing::ops_log()
        .into_iter()
        .filter_map(|op| match op {
            DrawOp::Rect { kind, .. } => Some(kind),
            _ => None,
        })
        .collect();

    let last_two = &kinds[kinds.len() - 2..];
    assert_eq!(
        last_two,
        [RectKind::Filled, RectKind::Stroked],
        "the knob clears, then outlines: {kinds:?}"
    );
}

/// The header rule is what separates chrome from content on a panel with no
/// colour to do it with.
#[test]
fn a_header_draws_its_title_and_a_rule() {
    let backend = start();
    backend.draw_header(Some("Settings"), None);

    let drawn: Vec<String> = testing::drawn_text()
        .into_iter()
        .map(|(_, _, text, _, _)| text)
        .collect();
    assert_eq!(drawn, vec!["Settings"]);

    let lines = testing::ops_log()
        .into_iter()
        .filter(|op| matches!(op, DrawOp::Line { .. }))
        .count();
    assert_eq!(lines, 1, "and one rule beneath it");
}

/// Long text must be cut on a character boundary. Cutting on a byte boundary
/// inside a multi-byte character panics.
#[test]
fn truncation_cuts_multibyte_text_safely() {
    let backend = start();
    let long = "Прокрутка страницы очень длинный заголовок настроек";
    let cells = rows(&[(long, None, None)]);

    // Narrow enough to force truncation.
    backend.draw_list(Rect::new(0, 0, 80, 200), 1, -1, &cells);

    // Drawn as the kept prefix and then the ellipsis, butted against it.
    let drawn = testing::drawn_text();
    let [(x, _, prefix, _, _), (ellipsis_x, _, ellipsis, _, _)] = drawn.as_slice() else {
        panic!("a cut label is its prefix and an ellipsis: {drawn:?}");
    };
    assert_eq!(ellipsis, "…", "it was truncated: {drawn:?}");
    assert!(long.starts_with(prefix.as_str()));
    assert!(prefix.chars().count() < long.chars().count());
    assert_eq!(*ellipsis_x, x + Font::ui().text_width(prefix));
}

/// Every metric `xpui` can ask for has to come back, or a layout silently
/// measures against zero.
#[test]
fn every_theme_metric_is_answered() {
    use xpui::host::ThemeMetric::*;
    let backend = start();

    for metric in [
        TopPadding,
        HeaderHeight,
        VerticalSpacing,
        ButtonHintsHeight,
        ContentSidePadding,
        ContentTop,
        ContentBottom,
        ListRowHeight,
        ListRowHeightWithSubtitle,
        ListRowGap,
        ProgressBarHeight,
        MinTouchSize,
        SliderKnobWidth,
        SliderKnobHeight,
        SliderSideInset,
        SubHeaderHeight,
        SpacingSmall,
    ] {
        assert!(
            backend.metric(metric) > 0,
            "{metric:?} answered {}",
            backend.metric(metric)
        );
    }
}

/// The content band has to sit between the header and the hints, whatever the
/// panel height — it is derived from the live screen size, not stored.
#[test]
fn the_content_band_clears_the_chrome_at_both_ends() {
    let backend = start();
    let screen = Renderer::screen_size();

    let top = backend.metric(xpui::host::ThemeMetric::ContentTop);
    let bottom = backend.metric(xpui::host::ThemeMetric::ContentBottom);

    assert!(
        top >= METRICS.top_padding + METRICS.header_height,
        "content starts below the header band"
    );
    assert_eq!(
        bottom,
        screen.height - METRICS.button_hints_height,
        "and ends above the hints"
    );
    assert!(bottom > top);
}

// -- the painter and the framework must agree ------------------------------

/// The framework turns a touch into a value with `value_at`, using
/// `SliderSideInset` and `SliderKnobWidth` from the theme. This crate paints
/// the knob using the same two numbers. If the two derivations drift, the knob
/// lags the finger — a fault that looks like sloppy input handling rather than
/// like arithmetic, so nobody goes looking for it here.
///
/// The round trip is the assertion: paint the knob for a value, read its
/// centre back through `value_at`, and get the value again.
#[test]
fn a_painted_knob_reads_back_as_the_value_it_was_painted_for() {
    let backend = start();
    let track = Rect::new(20, 0, 300, 44);

    // The last stroked rect is the knob: track, fill, knob-clear, knob.
    let knob_for = |value: i32| {
        testing::reset();
        backend.draw_slider(track, value, 100, ControlState::Idle);
        testing::ops_log()
            .into_iter()
            .filter_map(|op| match op {
                DrawOp::Rect {
                    rect,
                    kind: RectKind::Stroked,
                    ..
                } => Some(rect),
                _ => None,
            })
            .next_back()
            .expect("a knob was drawn")
    };

    for value in [0, 1, 25, 50, 73, 99, 100] {
        let knob = knob_for(value);
        let centre = knob.x() + knob.width() / 2;
        let read_back = xpui::testing::value_at(track, centre, 100);

        assert_eq!(
            read_back, value,
            "a knob painted for {value} sits at x={centre}, which reads back as {read_back}"
        );
    }
}

/// Both ends have to be reachable by touch, or the last percent of a setting
/// cannot be chosen with a finger at all.
#[test]
fn both_ends_of_a_slider_are_reachable_by_touch() {
    let backend = start();
    let track = Rect::new(0, 0, 300, 44);
    let _ = backend;

    let left = track.x() + METRICS.slider_side_inset + METRICS.selection_marker_width;
    let right = track.x() + track.width();

    assert_eq!(
        xpui::testing::value_at(track, track.x() - 50, 100),
        0,
        "a touch left of the track reads as the minimum, not a negative"
    );
    assert_eq!(
        xpui::testing::value_at(track, right + 50, 100),
        100,
        "and one past the right end reads as the maximum"
    );
    assert!(xpui::testing::value_at(track, left, 100) < 100);
}

// -- what must stay inside the panel ---------------------------------------

/// A long subtitle placed at `right - its own width` starts left of the panel
/// and leaves the title negative room, so the title is dropped entirely. Both
/// halves are silent: a header showing only a subtitle, painted partly off the
/// left of the panel.
#[test]
fn a_long_subtitle_neither_escapes_the_panel_nor_eats_the_title() {
    let backend = start();
    let long = "x".repeat(120);
    backend.draw_header(Some("Settings"), Some(&long));

    let drawn = testing::drawn_text();
    assert!(
        drawn.iter().any(|(_, _, text, _, _)| text == "Settings"),
        "the title survived a long subtitle: {drawn:?}"
    );
    for (x, _, text, _, _) in &drawn {
        assert!(*x >= 0, "{text:?} was painted at x={x}, off the panel");
    }
}

/// The same fault in the sub-header's right label.
#[test]
fn a_long_right_label_neither_escapes_its_rect_nor_eats_the_heading() {
    let backend = start();
    let rect = Rect::new(16, 200, 100, 17);
    let long = "y".repeat(60);
    backend.draw_sub_header(rect, "Heading", Some(&long));

    let drawn = testing::drawn_text();
    assert!(
        drawn.iter().any(|(_, _, text, _, _)| text == "Heading"),
        "the heading survived: {drawn:?}"
    );
    for (x, _, text, _, _) in &drawn {
        assert!(
            *x >= rect.x(),
            "{text:?} was painted at x={x}, left of its own rect at {}",
            rect.x()
        );
    }
}

/// A dialog drawn at full height with more options than the panel is tall
/// runs its frame past the bottom edge and paints rows nobody can see or
/// touch.
#[test]
fn a_dialog_never_grows_past_the_panel() {
    let backend = start();
    let options: Vec<String> = (0..40).map(|index| format!("Option {index}")).collect();
    let get = |index: usize| options.get(index).map(String::as_str);

    backend.draw_option_popup("Language", &get, options.len(), 0);

    let screen = Renderer::screen_size();
    for op in testing::ops_log() {
        if let DrawOp::Rect { rect, .. } = op {
            assert!(
                rect.y() >= 0 && rect.y() + rect.height() <= screen.height,
                "{rect:?} falls outside a {}x{} panel",
                screen.width,
                screen.height
            );
        }
    }

    // And what was not painted must not be touchable.
    let painted = testing::drawn_text().len();
    assert!(painted < options.len(), "the dialog was clamped");
    assert!(
        backend
            .option_popup_row_rect("Language", &get, options.len(), options.len() - 1)
            .is_none(),
        "a row past the clamp reports no rect, so nothing can tap it"
    );
}

/// The scroll thumb has a minimum height, and without a maximum as well it
/// spills past the bottom of a short track — onto whatever sits below the
/// viewport, because the indicator is drawn after the clip is lifted.
#[test]
fn a_scroll_thumb_never_outgrows_its_track() {
    let backend = start();
    let track = Rect::new(0, 0, 100, 8);
    backend.draw_scroll_indicator(track, 1000, 8, 0);

    for op in testing::ops_log() {
        if let DrawOp::Rect { rect, .. } = op {
            assert!(
                rect.y() + rect.height() <= track.y() + track.height(),
                "{rect:?} spills past a track {track:?}"
            );
        }
    }
}

/// `metric` is a seventeen-arm match, which is exactly the shape a copy-paste
/// swap hides in. Asserting only "non-zero" would pass with every arm swapped.
#[test]
fn every_metric_returns_its_own_field() {
    use xpui::host::ThemeMetric::*;
    let backend = start();

    assert_eq!(backend.metric(TopPadding), METRICS.top_padding);
    assert_eq!(backend.metric(HeaderHeight), METRICS.header_height);
    assert_eq!(backend.metric(VerticalSpacing), METRICS.vertical_spacing);
    assert_eq!(
        backend.metric(ButtonHintsHeight),
        METRICS.button_hints_height
    );
    assert_eq!(
        backend.metric(ContentSidePadding),
        METRICS.content_side_padding
    );
    assert_eq!(backend.metric(ContentTop), METRICS.content_top());
    assert_eq!(backend.metric(ContentBottom), METRICS.content_bottom());
    assert_eq!(backend.metric(ListRowHeight), METRICS.list_row_height);
    assert_eq!(
        backend.metric(ListRowHeightWithSubtitle),
        METRICS.list_row_height_with_subtitle
    );
    assert_eq!(backend.metric(ListRowGap), METRICS.list_row_gap);
    assert_eq!(
        backend.metric(ProgressBarHeight),
        METRICS.progress_bar_height
    );
    assert_eq!(backend.metric(MinTouchSize), METRICS.min_touch_size);
    assert_eq!(backend.metric(SliderKnobWidth), METRICS.slider_knob_width);
    assert_eq!(backend.metric(SliderKnobHeight), METRICS.slider_knob_height);
    assert_eq!(backend.metric(SliderSideInset), METRICS.slider_side_inset);
    assert_eq!(backend.metric(SpacingSmall), METRICS.spacing_small);
    // Not a size: a hairline, 0, unless a backend keeps its own stroke.
    assert_eq!(backend.metric(Stroke), 0);
    // Nor these: the ring, 0 and 0, unless a backend keeps its own style.
    assert_eq!(backend.metric(Selection), 0);
    assert_eq!(backend.metric(SelectionOffset), 0);

    // The one that is not a plain field: a taller font wins over the token,
    // so a swapped face cannot overprint the heading's own rule.
    assert_eq!(
        backend.metric(SubHeaderHeight),
        METRICS
            .sub_header_height
            .max(xpui::Font::ui_small().line_height())
    );
}

/// A list stops before a row that would be clipped; every row it *does* draw
/// has to land inside the rect it was given, in order.
#[test]
fn list_rows_are_painted_in_order_inside_their_rect() {
    let backend = start();
    let cells = rows(&[
        ("One", None, None),
        ("Two", None, None),
        ("Three", None, None),
    ]);
    let bounds = Rect::new(10, 20, 400, 400);
    backend.draw_list(bounds, 3, -1, &cells);

    let ys: Vec<i32> = testing::drawn_text()
        .into_iter()
        .map(|(_, y, _, _, _)| y)
        .collect();

    assert_eq!(ys.len(), 3);
    assert!(
        ys.windows(2).all(|pair| pair[0] < pair[1]),
        "top to bottom: {ys:?}"
    );
    for y in &ys {
        assert!(
            *y >= bounds.y() && *y < bounds.y() + bounds.height(),
            "a row at y={y} left {bounds:?}"
        );
    }
}

/// Truncated text has to fit the width it was given. Cutting on a character
/// boundary is necessary but not sufficient — the point is that it fits.
#[test]
fn truncated_text_fits_the_width_it_was_given() {
    let backend = start();
    let long = "A line far too long for the space it is being given here";

    for width in [40, 60, 120, 200] {
        testing::reset();
        backend.draw_sub_header(Rect::new(0, 0, width, 17), long, None);

        let drawn = testing::drawn_text();
        if let Some((_, _, text, _, _)) = drawn.first() {
            let painted = xpui::Font::ui_small().bold().text_width(text);
            assert!(
                painted <= width,
                "at width {width} it painted {painted}px of {text:?}"
            );
        }
    }
}

/// A slot too narrow for even the ellipsis paints nothing.
///
/// A partial glyph reads as a rendering fault, where an empty slot reads as a
/// slot with no room. Every other truncation test leaves room for the `…`.
#[test]
fn a_slot_narrower_than_the_ellipsis_paints_no_text() {
    let backend = start();
    let too_narrow = Font::ui_small().bold().text_width("…") - 1;
    assert!(too_narrow > 0, "the fixture needs a slot that is not empty");

    backend.draw_sub_header(
        Rect::new(0, 0, too_narrow, 17),
        "A heading far wider than its slot",
        None,
    );

    assert_eq!(
        testing::drawn_text(),
        vec![],
        "no partial label, no ellipsis"
    );
}

// -- panels smaller than a phone -------------------------------------------

/// The default metrics are sized for a 480x800 e-reader. On a Badger 2040's
/// 296x128 strip they leave a 28-pixel content band, and a list refuses to
/// paint a row that does not fit — so the screen comes back **empty**. This
/// is the arithmetic that catches it, and the reason `SMALL` exists.
#[test]
fn the_default_tokens_do_not_fit_a_small_panel() {
    assert_eq!(
        Metrics::DEFAULT.list_rows_for(128),
        0,
        "if this ever becomes non-zero the defaults changed, and `for_panel` \
         should be revisited rather than this test relaxed"
    );
}

/// What each preset is *for*, as a number. A preset that stops fitting its own
/// panel is a preset that has quietly stopped working.
#[test]
fn every_preset_fits_the_panel_it_is_named_for() {
    assert!(
        Metrics::SMALL.list_rows_for(128) >= 3,
        "Badger 2040: {} rows",
        Metrics::SMALL.list_rows_for(128)
    );
    assert!(
        Metrics::COMPACT.list_rows_for(240) >= 4,
        "Tufty 2040: {} rows",
        Metrics::COMPACT.list_rows_for(240)
    );
    assert!(
        Metrics::DEFAULT.list_rows_for(800) >= 12,
        "a 480x800 e-reader: {} rows",
        Metrics::DEFAULT.list_rows_for(800)
    );
}

/// `for_panel` has to pick a preset that actually fits, for every panel any of
/// these boards has — otherwise it is a lookup table that returns the wrong
/// answer confidently.
#[test]
fn for_panel_always_picks_something_that_fits() {
    for (name, width, height) in [
        ("Badger 2040", 296, 128),
        ("Tufty 2040", 320, 240),
        ("a 480x800 e-reader", 480, 800),
        ("a 800x480 e-reader on its side", 800, 480),
    ] {
        let metrics = Metrics::for_panel(width, height);
        let rows = metrics.list_rows_for(height);
        assert!(
            rows >= 3,
            "{name} ({width}x{height}) got a preset with room for {rows} rows"
        );
    }
}

/// Chrome must not eat the whole panel. Half is already generous on a strip
/// 128 pixels tall.
#[test]
fn chrome_never_costs_more_than_half_a_small_panel() {
    let metrics = Metrics::for_panel(296, 128);
    let chrome = metrics.content_top() + metrics.button_hints_height;
    assert!(
        chrome <= 64,
        "chrome takes {chrome} of 128 pixels, leaving {} for content",
        128 - chrome
    );
}

// -- scaling for a board that wants bigger targets --------------------------

/// A board that asks for no change must get none. `scaled(100)` runs over
/// every field, and rounding that is off by one somewhere would move chrome on
/// boards that never opted into anything.
#[test]
fn scaling_by_one_hundred_changes_nothing() {
    for (name, metrics) in [
        ("DEFAULT", Metrics::DEFAULT),
        ("COMPACT", Metrics::COMPACT),
        ("SMALL", Metrics::SMALL),
    ] {
        assert_eq!(metrics.scaled(100), metrics, "{name} moved at 100%");
    }
}

/// What the scale is for: a row, a header, a hint band and a touch target all
/// grow together. One of them left behind is a layout that no longer adds up.
#[test]
fn scaling_grows_every_band_together() {
    let plain = Metrics::DEFAULT;
    let scaled = plain.scaled(120);

    for (name, before, after) in [
        ("row", plain.list_row_height, scaled.list_row_height),
        ("header", plain.header_height, scaled.header_height),
        (
            "hints",
            plain.button_hints_height,
            scaled.button_hints_height,
        ),
        ("touch target", plain.min_touch_size, scaled.min_touch_size),
        (
            "side padding",
            plain.content_side_padding,
            scaled.content_side_padding,
        ),
    ] {
        assert!(
            after > before,
            "the {name} stayed at {before} while the rest of the chrome grew"
        );
    }

    assert_eq!(
        scaled.list_row_height, 48,
        "a 40px row at 120% is 48, which is the number the firmware's board \
         table describes"
    );
}

/// A ratio is not a pixel count. Scaling `dialog_width_percent` would push a
/// dialog past the panel it is measured against — 80% of the width becomes 96%
/// once, and over 100% on any board that ever wants more.
#[test]
fn scaling_leaves_what_is_not_a_pixel_alone() {
    let scaled = Metrics::DEFAULT.scaled(120);

    assert_eq!(
        scaled.dialog_width_percent,
        Metrics::DEFAULT.dialog_width_percent
    );

    // The hint words are not pixels either, but they live in `Labels`, which
    // `scaled` cannot reach: the type system makes that half of the claim, so
    // there is no assertion here for it.
}

/// A hairline is one pixel and cannot become none: a rule scaled to zero stops
/// being drawn, and a row gap of zero is a list whose rows touch.
#[test]
fn a_single_pixel_survives_being_scaled_down() {
    let tiny = Metrics::SMALL.scaled(10);

    assert!(
        tiny.scrollbar_inset >= 1 && tiny.dialog_border >= 1 && tiny.list_row_gap >= 1,
        "something rounded away to nothing: {tiny:?}"
    );
}

/// Every preset has to be internally coherent, whatever its size: the small
/// step smaller than the standard one, a taller row for a subtitle, a knob
/// that fits its own track.
#[test]
fn every_preset_is_internally_consistent() {
    for (name, metrics) in [
        ("DEFAULT", Metrics::DEFAULT),
        ("COMPACT", Metrics::COMPACT),
        ("SMALL", Metrics::SMALL),
        // And each of them as a touch board scales it. A preset that is
        // coherent at 100 and incoherent at 120 breaks on hardware, where
        // rounding decides whether the small step is still smaller than the
        // standard one.
        ("DEFAULT scaled", Metrics::DEFAULT.scaled(120)),
        ("COMPACT scaled", Metrics::COMPACT.scaled(120)),
        ("SMALL scaled", Metrics::SMALL.scaled(120)),
    ] {
        assert!(
            metrics.spacing_small < metrics.vertical_spacing,
            "{name}: a heading spaced as widely within its group as between \
             groups reads as belonging to the wrong one"
        );
        assert!(
            metrics.list_row_height_with_subtitle > metrics.list_row_height,
            "{name}: a two-line row needs more height than a one-line row"
        );
        assert!(
            metrics.slider_knob_width < metrics.min_touch_size,
            "{name}: a knob wider than the minimum touch target has nowhere to travel"
        );
        assert!(
            metrics.dialog_border * 2 < metrics.dialog_padding,
            "{name}: a border thicker than its own padding leaves no room for text"
        );
        assert!(
            metrics.dialog_width_percent > 50 && metrics.dialog_width_percent <= 100,
            "{name}: a dialog narrower than half the panel is unreadable"
        );
    }
}

/// A canvas that only counts what lands on it.
struct Counting(core::cell::Cell<usize>);

impl Counting {
    fn mark(&self) {
        self.0.set(self.0.get() + 1);
    }

    fn take(&self) -> usize {
        self.0.replace(0)
    }
}

impl Surface for Counting {
    fn screen_size(&self) -> Size {
        TestHost.screen_size()
    }
    fn clear(&self) {
        self.mark();
    }
    fn draw_text(&self, _: Point, _: &str, _: FontId, _: FontStyle) {
        self.mark();
    }
    fn fill_rect(&self, _: Rect, _: bool) {
        self.mark();
    }
    fn stroke_rect(&self, _: Rect) {
        self.mark();
    }
    fn draw_line(&self, _: Point, _: Point) {
        self.mark();
    }
    fn fill_rect_dither(&self, _: Rect, _: bool) {
        self.mark();
    }
    fn scrim(&self, _: Rect) {
        self.mark();
    }
    fn set_clip(&self, _: Option<Rect>) {}
    fn draw_image(&self, _: Point, _: &[u8], _: Size) {
        self.mark();
    }
    fn draw_icon(&self, _: Point, _: IconRef) {
        self.mark();
    }
    fn icon_size(&self, _: IconRef) -> i32 {
        0
    }
}

/// Every function paints on the canvas it is handed and on nothing else: a
/// backend that calls one paints itself, installed or not.
#[test]
fn every_function_paints_on_the_canvas_it_is_handed() {
    let _ = start();
    let canvas = Counting(core::cell::Cell::new(0));
    let rect = Rect::new(0, 100, 400, 200);
    let cells = |index: usize, field: RowField| match (index, field) {
        (0, RowField::Title) => Some("Wi-Fi"),
        _ => None,
    };
    let options = |index: usize| ["Never", "Always"].get(index).copied();
    let back = IconRef {
        size: 28,
        ..xpui_chrome::Icon::Back.into()
    };
    let painters: [(&str, &dyn Fn()); 10] = [
        ("draw_header", &|| {
            xpui_chrome::draw_header(&canvas, &METRICS, Some("Settings"), Some("12:04"))
        }),
        ("draw_sub_header", &|| {
            xpui_chrome::draw_sub_header(&canvas, &METRICS, rect, "Display", Some("3"))
        }),
        ("draw_list", &|| {
            xpui_chrome::draw_list(&canvas, &METRICS, rect, 1, 0, &cells)
        }),
        ("draw_option_popup", &|| {
            xpui_chrome::draw_option_popup(&canvas, &METRICS, "Sleep", &options, 2, 0)
        }),
        ("draw_slider", &|| {
            xpui_chrome::draw_slider(&canvas, &METRICS, rect, 50, 100, ControlState::Idle)
        }),
        ("draw_progress_bar", &|| {
            xpui_chrome::draw_progress_bar(&canvas, &METRICS, rect, 50, 100)
        }),
        ("draw_scroll_indicator", &|| {
            xpui_chrome::draw_scroll_indicator(&canvas, &METRICS, rect, 900, 300, 0)
        }),
        ("draw_button_hints", &|| {
            xpui_chrome::draw_button_hints(
                &canvas,
                &METRICS,
                &LABELS,
                &KEYS,
                &Hint::Standard,
                &Hint::Standard,
                &Hint::Standard,
                &Hint::Standard,
            )
        }),
        ("draw_icon", &|| {
            xpui_chrome::draw_icon(
                &canvas,
                Point::new(0, 0),
                IconRef {
                    size: 16,
                    ..xpui_chrome::Icon::Sun.into()
                },
            )
        }),
        ("draw_icon, the back arrow", &|| {
            xpui_chrome::draw_icon(&canvas, Point::new(0, 0), back)
        }),
    ];
    for (name, paint) in painters {
        paint();
        assert!(canvas.take() > 0, "{name} drew nothing on its canvas");
        assert!(
            testing::ops_log().is_empty(),
            "{name} drew on the installed host"
        );
    }
}
