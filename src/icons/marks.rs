//! The marks drawn from straight strokes and rings: a check, a cross, a
//! plus, chevrons and a lens, drawn alike on a backend's surface and with
//! an application's [`Pen`]; and the [`Marker`] every icon draws with.

use xpui::host::{Ink, Shape, Surface};
use xpui::{Pen, Point, Rect};

/// What a mark is drawn with: black blocks and one-pixel black lines,
/// which a surface and a pen draw to the same pixels.
pub(crate) trait Marker {
    /// Fills `rect` in black.
    fn block(&self, rect: Rect);
    /// A one-pixel black line from `from` to `to`.
    fn stroke(&self, from: Point, to: Point);
    /// A one-pixel black circle inside `rect`.
    fn ring(&self, rect: Rect);
    /// Fills `rect` in paper, cutting away what it covers.
    fn clear(&self, rect: Rect);
    /// A one-pixel black rectangle inside `rect`.
    fn outline(&self, rect: Rect);
}

/// A backend's surface, as a [`Marker`].
pub(crate) struct On<'c, C: ?Sized>(pub(crate) &'c C);

impl<C: Surface + ?Sized> Marker for On<'_, C> {
    fn block(&self, rect: Rect) {
        self.0.fill_rect(rect, true);
    }

    fn stroke(&self, from: Point, to: Point) {
        self.0.draw_line(from, to);
    }

    fn ring(&self, rect: Rect) {
        self.0.stroke_shape(rect, Shape::Circle, 1, Ink::Black);
    }

    fn clear(&self, rect: Rect) {
        self.0.fill_rect(rect, false);
    }

    fn outline(&self, rect: Rect) {
        self.0.stroke_rect(rect);
    }
}

impl Marker for Pen {
    fn block(&self, rect: Rect) {
        self.fill(rect, Shape::Rect, Ink::Black);
    }

    fn stroke(&self, from: Point, to: Point) {
        self.line(from, to, 1, Ink::Black);
    }

    fn ring(&self, rect: Rect) {
        Pen::stroke(self, rect, Shape::Circle, 1, Ink::Black);
    }

    fn clear(&self, rect: Rect) {
        self.fill(rect, Shape::Rect, Ink::White);
    }

    fn outline(&self, rect: Rect) {
        Pen::stroke(self, rect, Shape::Rect, 1, Ink::Black);
    }
}

pub(crate) fn centre(bounds: Rect) -> Point {
    Point::new(
        bounds.x() + bounds.width() / 2,
        bounds.y() + bounds.height() / 2,
    )
}

/// Half-width of a circle of `radius` at `row` rows from its centre.
///
/// Integer throughout: `no_std` has no `sqrt` without pulling in `libm`, and
/// the largest `h` with `h² + row² <= r²` is the same answer.
pub(crate) fn half_width(radius: i32, row: i32) -> i32 {
    let limit = radius * radius - row * row;
    if limit <= 0 {
        return 0;
    }
    let mut half = 0;
    while (half + 1) * (half + 1) <= limit {
        half += 1;
    }
    half
}

pub(crate) fn disc<D: Marker + ?Sized>(marker: &D, bounds: Rect, radius: i32, filled: bool) {
    let middle = centre(bounds);
    for row in -radius..=radius {
        let half = half_width(radius, row);
        if half <= 0 {
            continue;
        }
        let whole = Rect::new(middle.x - half, middle.y + row, half * 2, 1);
        // Outline: the two edge pixels of the row — plus the whole row where
        // the circle turns over, or the cap comes out as two loose dots.
        let above = half_width(radius, row - 1).min(half_width(radius, row + 1));
        if filled || half - above > 1 {
            marker.block(whole);
        } else {
            marker.block(Rect::new(middle.x - half, middle.y + row, 1, 1));
            marker.block(Rect::new(middle.x + half - 1, middle.y + row, 1, 1));
        }
    }
}

/// An arrowhead pointing along (`dx`, `dy`).
pub(crate) fn chevron<D: Marker + ?Sized>(marker: &D, bounds: Rect, dx: i32, dy: i32) {
    let middle = centre(bounds);
    let reach = bounds.width() / 3;
    let tip = Point::new(middle.x + dx * reach, middle.y + dy * reach);

    // Perpendicular to the direction of travel.
    let (px, py) = (dy, dx);
    for side in [-1, 1] {
        marker.stroke(
            tip,
            Point::new(
                middle.x - dx * reach + px * side * reach,
                middle.y - dy * reach + py * side * reach,
            ),
        );
    }
}

pub(crate) fn check<D: Marker + ?Sized>(marker: &D, bounds: Rect) {
    let middle = centre(bounds);
    let reach = bounds.width() / 3;
    let corner = Point::new(middle.x - reach / 3, middle.y + reach);
    marker.stroke(Point::new(middle.x - reach, middle.y), corner);
    marker.stroke(corner, Point::new(middle.x + reach, middle.y - reach));
}

pub(crate) fn cross<D: Marker + ?Sized>(marker: &D, bounds: Rect) {
    let middle = centre(bounds);
    let reach = bounds.width() / 3;
    marker.stroke(
        Point::new(middle.x - reach, middle.y - reach),
        Point::new(middle.x + reach, middle.y + reach),
    );
    marker.stroke(
        Point::new(middle.x + reach, middle.y - reach),
        Point::new(middle.x - reach, middle.y + reach),
    );
}

/// A lens up and to the left of the middle, its handle running down and
/// to the right towards the corner.
pub(crate) fn search<D: Marker + ?Sized>(marker: &D, bounds: Rect) {
    let shift = bounds.width() / 8;
    let lens = Rect::new(
        bounds.x() - shift,
        bounds.y() - shift,
        bounds.width(),
        bounds.height(),
    );
    let radius = bounds.width() / 4;
    let middle = centre(lens);
    let diameter = radius * 2 + 1;
    marker.ring(Rect::new(
        middle.x - radius,
        middle.y - radius,
        diameter,
        diameter,
    ));

    let reach = bounds.width() / 3;
    let from = radius * 7 / 10;
    marker.stroke(
        Point::new(middle.x + from, middle.y + from),
        Point::new(middle.x + shift + reach, middle.y + shift + reach),
    );
}

/// A plus, as wide as the cross is.
pub(crate) fn add<D: Marker + ?Sized>(marker: &D, bounds: Rect) {
    let middle = centre(bounds);
    let reach = bounds.width() / 3;
    marker.stroke(
        Point::new(middle.x - reach, middle.y),
        Point::new(middle.x + reach, middle.y),
    );
    marker.stroke(
        Point::new(middle.x, middle.y - reach),
        Point::new(middle.x, middle.y + reach),
    );
}
