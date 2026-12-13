//! What `icons.rs`'s private geometry has to be true of.

use super::marks::half_width;

/// The integer answer is the real one: the largest `h` with
/// `h² + row² <= r²`. Checked against that definition rather than against
/// a table, so the test says what the function means.
#[test]
fn half_width_is_the_largest_that_stays_inside_the_circle() {
    for radius in 0..24 {
        for row in -radius..=radius {
            let half = half_width(radius, row);
            assert!(
                half * half + row * row <= radius * radius,
                "r={radius} row={row}: {half} is outside the circle"
            );
            let next = half + 1;
            assert!(
                next * next + row * row > radius * radius,
                "r={radius} row={row}: {next} would also fit, so {half} is short"
            );
        }
    }
}

/// Outside the circle entirely — no row, no width, no panic.
#[test]
fn a_row_past_the_radius_has_no_width() {
    assert_eq!(half_width(5, 6), 0);
    assert_eq!(half_width(0, 0), 0);
}

/// A circle's widest row is its middle; an approximation that insets the
/// last rows makes a square disc.
#[test]
fn the_widest_row_is_the_middle_one() {
    let radius = 12;
    let widest = (-radius..=radius)
        .max_by_key(|&row| half_width(radius, row))
        .unwrap();
    assert_eq!(widest, 0);
    assert!(half_width(radius, 0) > half_width(radius, radius - 1));
}

/// A solid book's spine is paper over its ink cover. Drawn in ink, as the
/// outline's is, it vanishes into the fill and the glyph is a black square.
#[test]
fn a_solid_book_keeps_its_spine() {
    use super::{Icon, draw_icon};
    use xpui::Point;
    use xpui::host::IconRef;
    use xpui::testing::{self, DrawOp, RectKind};

    testing::install();
    testing::reset();
    let solid = IconRef {
        variant: 1,
        size: 16,
        ..Icon::Book.into()
    };
    draw_icon(&testing::TestHost, Point::new(0, 0), solid);

    let fills: Vec<_> = testing::ops_log()
        .into_iter()
        .filter_map(|op| match op {
            DrawOp::Rect {
                rect,
                kind: RectKind::Filled,
                black,
            } => Some((rect, black)),
            _ => None,
        })
        .collect();
    let [(cover, true), (spine, false)] = fills[..] else {
        panic!("expected an ink cover, then a paper spine: {fills:?}");
    };
    assert_eq!(spine.width(), 1);
    assert!(spine.x() > cover.x() && spine.x() < cover.x() + cover.width() - 1);
    assert!(spine.y() > cover.y() && spine.y() + spine.height() < cover.y() + cover.height());
}

/// The back icon is the framework's arrow, wide strokes and all, so a
/// pushed screen's bar and a screen drawing the icon show the same glyph.
#[test]
fn the_back_icon_is_the_wide_arrow() {
    use super::{Icon, draw_icon};
    use xpui::Point;
    use xpui::host::IconRef;
    use xpui::testing::{self, DrawOp};

    testing::install();
    testing::reset();
    draw_icon(
        &testing::TestHost,
        Point::new(0, 0),
        IconRef {
            size: 28,
            ..Icon::Back.into()
        },
    );
    let widths: Vec<_> = testing::ops_log()
        .into_iter()
        .filter_map(|op| match op {
            DrawOp::ThickLine { width, .. } => Some(width),
            _ => None,
        })
        .collect();
    assert_eq!(widths, [3, 3, 3]);
}

/// A 1-bit grid to draw an icon into and read back as text: `#` for ink.
struct Grid(core::cell::RefCell<[[bool; GRID]; GRID]>);

const GRID: usize = 32;

impl Grid {
    fn new() -> Self {
        Grid(core::cell::RefCell::new([[false; GRID]; GRID]))
    }

    fn set(&self, x: i32, y: i32, ink: bool) {
        let inside = (0..GRID as i32).contains(&x) && (0..GRID as i32).contains(&y);
        if inside {
            self.0.borrow_mut()[y as usize][x as usize] = ink;
        }
    }

    /// The first `edge` rows and columns, a line of `#` and `.` per row.
    fn rows(&self, edge: usize) -> Vec<String> {
        self.0.borrow()[..edge]
            .iter()
            .map(|row| {
                row[..edge]
                    .iter()
                    .map(|&ink| if ink { '#' } else { '.' })
                    .collect()
            })
            .collect()
    }
}

impl xpui::host::Surface for Grid {
    fn screen_size(&self) -> xpui::Size {
        xpui::Size::new(GRID as i32, GRID as i32)
    }
    fn clear(&self) {}
    fn draw_text(&self, _: xpui::Point, _: &str, _: xpui::host::FontId, _: xpui::host::FontStyle) {}
    fn fill_rect(&self, rect: xpui::Rect, black: bool) {
        for y in rect.y()..rect.bottom() {
            for x in rect.x()..rect.right() {
                self.set(x, y, black);
            }
        }
    }
    fn stroke_rect(&self, _: xpui::Rect) {}
    /// Bresenham's line, both ends drawn, as the dessen backend draws one.
    fn draw_line(&self, from: xpui::Point, to: xpui::Point) {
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
    fn fill_rect_dither(&self, _: xpui::Rect, _: bool) {}
    fn scrim(&self, _: xpui::Rect) {}
    fn set_clip(&self, _: Option<xpui::Rect>) {}
    fn draw_image(&self, _: xpui::Point, _: &[u8], _: xpui::Size) {}
    fn draw_icon(&self, _: xpui::Point, _: xpui::host::IconRef) {}
    fn icon_size(&self, _: xpui::host::IconRef) -> i32 {
        0
    }
}

/// `mark` drawn in a square `edge` on a side, as text.
fn drawn(mark: fn(&super::On<'_, Grid>, xpui::Rect), edge: i32) -> Vec<String> {
    let grid = Grid::new();
    mark(&super::On(&grid), xpui::Rect::new(0, 0, edge, edge));
    grid.rows(edge as usize)
}

/// The marks a toolbar shows that nothing else did, at a bar's 24 pixels,
/// as the dessen backend draws their lines: a lens and its handle, and a
/// plus. Open this before changing a stroke.
#[test]
fn the_toolbar_marks_at_24_pixels() {
    assert_eq!(
        drawn(|marker, bounds| super::marks::search(marker, bounds), 24),
        [
            "........................",
            "........................",
            "........................",
            ".......#####............",
            ".....##.....##..........",
            "....#.........#.........",
            "....#.........#.........",
            "...#...........#........",
            "...#...........#........",
            "...#...........#........",
            "...#...........#........",
            "...#...........#........",
            "....#.........#.........",
            "....#........##.........",
            ".....##.....###.........",
            ".......#####...#........",
            "................#.......",
            ".................#......",
            "..................#.....",
            "...................#....",
            "....................#...",
            "........................",
            "........................",
            "........................",
        ],
        "search"
    );
    assert_eq!(
        drawn(|marker, bounds| super::marks::add(marker, bounds), 24),
        [
            "........................",
            "........................",
            "........................",
            "........................",
            "............#...........",
            "............#...........",
            "............#...........",
            "............#...........",
            "............#...........",
            "............#...........",
            "............#...........",
            "............#...........",
            "....#################...",
            "............#...........",
            "............#...........",
            "............#...........",
            "............#...........",
            "............#...........",
            "............#...........",
            "............#...........",
            "............#...........",
            "........................",
            "........................",
            "........................",
        ],
        "add"
    );
}
