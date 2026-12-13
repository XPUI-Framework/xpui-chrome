//! The icons as views: each draws, in the square a label gives it, the
//! pixels `draw_icon` draws for the icon of the same name, because the two
//! share one drawing.
//!
//! The view's pen draws through xpui's test host, which logs the calls; they
//! are drawn again here on a 1-bit panel, with xpui's own `raster` for its
//! shapes, as every backend that leaves them to xpui does. `draw_icon` draws
//! on the same panel directly. The sheet of every view is committed in
//! `tests/snapshots/icon_views.txt`, to be looked at.
//!
//! ```bash
//! UPDATE_SNAPSHOTS=1 cargo test --test icon_views    # then read the diff
//! ```

use std::cell::RefCell;
use std::path::PathBuf;

use xpui::host::{FontId, FontStyle, IconRef, Surface, raster};
use xpui::testing::{self, DrawOp, Node, RectKind};
use xpui::{Font, Label, Point, Rect, Size, View};
use xpui_chrome::{Icon, draw_icon, icon, icon_size};

/// A 1-bit panel to draw on and read back as text: `#` for ink.
struct Panel {
    size: Size,
    ink: RefCell<Vec<bool>>,
}

impl Panel {
    fn new(width: i32, height: i32) -> Self {
        Panel {
            size: Size::new(width, height),
            ink: RefCell::new(vec![false; (width * height) as usize]),
        }
    }

    fn set(&self, x: i32, y: i32, ink: bool) {
        if (0..self.size.width).contains(&x) && (0..self.size.height).contains(&y) {
            self.ink.borrow_mut()[(y * self.size.width + x) as usize] = ink;
        }
    }

    /// The panel, a line of `#` and `.` per row.
    fn rows(&self) -> Vec<String> {
        let ink = self.ink.borrow();
        ink.chunks(self.size.width as usize)
            .map(|row| row.iter().map(|&on| if on { '#' } else { '.' }).collect())
            .collect()
    }

    /// Draws again what a view drew through the test host.
    fn replay(&self, ops: &[DrawOp]) {
        for op in ops {
            match *op {
                DrawOp::Line { from, to } => self.draw_line(from, to),
                DrawOp::Shape {
                    rect,
                    shape,
                    stroke,
                    ink,
                } => match stroke {
                    Some(width) => raster::stroke_shape(self, rect, shape, width, ink),
                    None => raster::fill_shape(self, rect, shape, ink),
                },
                DrawOp::Rect {
                    rect,
                    kind: RectKind::Filled,
                    black,
                } => self.fill_rect(rect, black),
                DrawOp::Clip(_) => {}
                ref other => panic!("an icon view drew {other:?}"),
            }
        }
    }
}

impl Surface for Panel {
    fn screen_size(&self) -> Size {
        self.size
    }
    fn clear(&self) {}
    fn draw_text(&self, _: Point, _: &str, _: FontId, _: FontStyle) {}
    fn fill_rect(&self, rect: Rect, black: bool) {
        for y in rect.y()..rect.bottom() {
            for x in rect.x()..rect.right() {
                self.set(x, y, black);
            }
        }
    }
    /// A one-pixel outline inside `rect`, as the dessen and
    /// embedded-graphics backends draw one.
    fn stroke_rect(&self, rect: Rect) {
        let (right, bottom) = (rect.right() - 1, rect.bottom() - 1);
        for x in rect.x()..=right {
            self.set(x, rect.y(), true);
            self.set(x, bottom, true);
        }
        for y in rect.y()..=bottom {
            self.set(rect.x(), y, true);
            self.set(right, y, true);
        }
    }
    /// Bresenham's line, both ends drawn, as the dessen backend draws one.
    fn draw_line(&self, from: Point, to: Point) {
        let (across, down) = ((to.x - from.x).abs(), -(to.y - from.y).abs());
        let (step_x, step_y) = ((to.x - from.x).signum(), (to.y - from.y).signum());
        let (mut x, mut y, mut error) = (from.x, from.y, across + down);
        loop {
            self.set(x, y, true);
            if x == to.x && y == to.y {
                break;
            }
            let doubled = 2 * error;
            if doubled >= down {
                error += down;
                x += step_x;
            }
            if doubled <= across {
                error += across;
                y += step_y;
            }
        }
    }
    fn fill_rect_dither(&self, _: Rect, _: bool) {}
    fn scrim(&self, _: Rect) {}
    fn set_clip(&self, _: Option<Rect>) {}
    fn draw_image(&self, _: Point, _: &[u8], _: Size) {}
    fn draw_icon(&self, _: Point, _: IconRef) {}
    fn icon_size(&self, _: IconRef) -> i32 {
        0
    }
}

/// Where each icon is drawn on its panel: clear of the edge, so a stroke
/// past the square would show.
const AT: Point = Point { x: 4, y: 4 };

/// What `view` measures, offered a whole screen, and what it draws at [`AT`].
fn drawn(view: impl View<()>) -> (Size, Vec<DrawOp>) {
    testing::install();
    testing::reset();
    let mut node = testing::lower(view);
    node.measure(testing::screen());
    node.render(AT);
    (node.size(), testing::ops_log())
}

/// Every view beside the `Icon` of its name, with what it measured and drew.
fn every_view() -> [(Icon, (Size, Vec<DrawOp>)); 12] {
    [
        (Icon::Sun, drawn(icon::Sun)),
        (Icon::Moon, drawn(icon::Moon)),
        (Icon::Gear, drawn(icon::Gear)),
        (Icon::ChevronLeft, drawn(icon::ChevronLeft)),
        (Icon::ChevronRight, drawn(icon::ChevronRight)),
        (Icon::ChevronUp, drawn(icon::ChevronUp)),
        (Icon::ChevronDown, drawn(icon::ChevronDown)),
        (Icon::Check, drawn(icon::Check)),
        (Icon::Cross, drawn(icon::Cross)),
        (Icon::Battery, drawn(icon::Battery)),
        (Icon::Wifi, drawn(icon::Wifi)),
        (Icon::Book, drawn(icon::Book)),
    ]
}

/// Each view is the square `icon_size` answers for a line of the interface
/// font, 16 for the test host's 17, and inks the pixels `draw_icon` inks
/// there: no icon is drawn twice over, once per route.
#[test]
fn every_icon_view_draws_what_draw_icon_draws_at_a_lines_height() {
    testing::install();
    let line = Font::ui().line_height();
    for (kind, (size, ops)) in every_view() {
        let spec = IconRef {
            size: line,
            ..kind.into()
        };
        let edge = icon_size(spec);
        assert_eq!(size, Size::new(edge, edge), "{kind:?}");

        let (asked, viewed) = (Panel::new(24, 24), Panel::new(24, 24));
        draw_icon(&asked, AT, spec);
        viewed.replay(&ops);
        let rows = viewed.rows();
        assert!(
            rows.iter().any(|row| row.contains('#')),
            "{kind:?} drew nothing"
        );
        assert_eq!(rows, asked.rows(), "{kind:?}");
    }
}

/// The twelve views at the test host's line, side by side, held against
/// `tests/snapshots/icon_views.txt`.
#[test]
fn the_icon_view_sheet() {
    const CELL: i32 = 24;
    let views = every_view();
    let sheet = Panel::new(CELL * views.len() as i32, CELL);
    for (column, (_, (_, ops))) in views.iter().enumerate() {
        let cell = Panel::new(CELL, CELL);
        cell.replay(ops);
        for (y, row) in cell.rows().iter().enumerate() {
            for (x, ink) in row.chars().enumerate() {
                sheet.set(column as i32 * CELL + x as i32, y as i32, ink == '#');
            }
        }
    }
    let picture = sheet.rows().join("\n") + "\n";
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/snapshots/icon_views.txt");
    if std::env::var("UPDATE_SNAPSHOTS").is_ok_and(|value| value != "0") {
        std::fs::write(&path, &picture).expect("the snapshot is written");
    }
    let golden = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(golden == picture, "{} differs:\n{picture}", path.display());
}

/// A label with the book: the square, a third of a line before the title,
/// both on one line. Committed as a draw log in
/// `tests/snapshots/label_with_icon.txt`.
#[test]
fn a_label_with_the_book() {
    testing::install();
    testing::reset();
    let mut label = testing::lower::<()>(Label::with_icon("Library", icon::Book));
    label.measure(testing::screen());
    label.render(AT);
    assert_eq!(label.size(), Size::new(16 + 5 + 42, 17));
    testing::assert_snapshot("label_with_icon");
}
