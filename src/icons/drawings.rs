//! The icons that are more than a stroke or two, drawn with any [`Marker`]:
//! a backend's surface for [`draw_icon`](crate::draw_icon), an application's
//! pen for [`icon`](crate::icon)'s views. One drawing each, for both.

use xpui::{Point, Rect};

use super::marks::{Marker, centre, disc, half_width};

pub(crate) fn sun<D: Marker + ?Sized>(marker: &D, bounds: Rect, solid: bool) {
    let middle = centre(bounds);
    let radius = bounds.width() / 4;
    disc(marker, bounds, radius, solid);

    let reach = bounds.width() / 2 - 1;
    let inner = radius + radius / 2;
    for (dx, dy) in [
        (0, -1),
        (1, 0),
        (0, 1),
        (-1, 0),
        (1, -1),
        (1, 1),
        (-1, 1),
        (-1, -1),
    ] {
        marker.stroke(
            Point::new(middle.x + dx * inner, middle.y + dy * inner),
            Point::new(middle.x + dx * reach, middle.y + dy * reach),
        );
    }
}

/// A crescent: a filled disc with a second disc bitten out of it.
///
/// Always filled, whatever `variant` asked for: an *outlined* crescent is an
/// arc with the bite erasing half of it, which reads as a bracket. Only the
/// crescent is inked, row by row, and the bite is left as it was: on a grey
/// highlight it stays grey rather than a white disc beside the crescent.
pub(crate) fn moon<D: Marker + ?Sized>(marker: &D, bounds: Rect) {
    let radius = bounds.width() / 2 - 1;
    // The bite: offset by half a radius, which is what leaves a crescent
    // rather than a disc with a dent in it.
    let middle = centre(bounds);
    let bite = Point::new(middle.x + radius / 2, middle.y - radius / 6);
    for row in -radius..=radius {
        let half = half_width(radius, row);
        if half <= 0 {
            continue;
        }
        let (left, right, y) = (middle.x - half, middle.x + half, middle.y + row);
        let cut = half_width(radius, y - bite.y);
        let (from, to) = if cut > 0 {
            (bite.x - cut, bite.x + cut)
        } else {
            (right, right)
        };
        for (start, end) in [(left, from.min(right)), (to.max(left), right)] {
            if end > start {
                marker.block(Rect::new(start, y, end - start, 1));
            }
        }
    }
}

pub(crate) fn gear<D: Marker + ?Sized>(marker: &D, bounds: Rect, solid: bool) {
    let middle = centre(bounds);
    let radius = bounds.width() / 3;
    disc(marker, bounds, radius, solid);

    // Four teeth. Eight would be truer to a gear and indistinguishable at
    // sixteen pixels.
    let tooth = (bounds.width() / 8).max(2);
    for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
        let x = middle.x + dx * radius - tooth / 2;
        let y = middle.y + dy * radius - tooth / 2;
        marker.block(Rect::new(x, y, tooth, tooth));
    }
}

pub(crate) fn battery<D: Marker + ?Sized>(marker: &D, bounds: Rect, solid: bool) {
    let width = bounds.width() * 3 / 4;
    let height = bounds.height() / 2;
    let middle = centre(bounds);
    let body = Rect::new(
        middle.x - width / 2,
        middle.y - height / 2,
        width - 2,
        height,
    );
    marker.outline(body);

    // The terminal, on the right.
    let nub = (height / 3).max(1);
    marker.block(Rect::new(
        body.x() + body.width(),
        middle.y - nub / 2,
        2,
        nub,
    ));

    if solid {
        marker.block(Rect::new(
            body.x() + 2,
            body.y() + 2,
            (body.width() - 4).max(1),
            (body.height() - 4).max(1),
        ));
    }
}

/// Three arcs over a dot. The arcs are chevrons pointing up, which at this
/// size is what an arc looks like anyway.
pub(crate) fn wifi<D: Marker + ?Sized>(marker: &D, bounds: Rect) {
    let middle = centre(bounds);
    let base = bounds.y() + bounds.height() * 3 / 4;

    marker.block(Rect::new(middle.x - 1, base, 2, 2));

    for step in 1..=3 {
        let spread = bounds.width() * step / 8;
        let lift = base - bounds.height() * step / 5;
        marker.stroke(
            Point::new(middle.x - spread, lift + spread / 2),
            Point::new(middle.x, lift),
        );
        marker.stroke(
            Point::new(middle.x, lift),
            Point::new(middle.x + spread, lift + spread / 2),
        );
    }
}

pub(crate) fn book<D: Marker + ?Sized>(marker: &D, bounds: Rect, solid: bool) {
    let width = bounds.width() * 3 / 4;
    let height = bounds.height() * 3 / 4;
    let middle = centre(bounds);
    let cover = Rect::new(middle.x - width / 2, middle.y - height / 2, width, height);

    // The spine, a third of the way in — what makes it a book rather than a
    // rectangle.
    let spine = cover.x() + cover.width() / 3;

    if solid {
        // In paper: an ink spine on an ink cover is a black square. Inset
        // so the cover still closes above and below it.
        marker.block(cover);
        marker.clear(Rect::new(
            spine,
            cover.y() + 2,
            1,
            (cover.height() - 4).max(1),
        ));
        return;
    }

    marker.outline(cover);
    marker.stroke(
        Point::new(spine, cover.y()),
        Point::new(spine, cover.y() + cover.height() - 1),
    );
}

#[cfg(test)]
mod tests {
    use core::cell::RefCell;

    use xpui::{Point, Rect};

    use super::super::marks::{Marker, disc, half_width};
    use super::{centre, moon};

    /// A 32 px square of pixels: `None` untouched, `Some(ink)` painted.
    struct Grid(RefCell<[[Option<bool>; 32]; 32]>);

    impl Grid {
        fn paint(&self, rect: Rect, ink: bool) {
            let mut pixels = self.0.borrow_mut();
            for y in rect.y().max(0)..(rect.y() + rect.height()).min(32) {
                for x in rect.x().max(0)..(rect.x() + rect.width()).min(32) {
                    pixels[y as usize][x as usize] = Some(ink);
                }
            }
        }

        fn inked(&self) -> Vec<(i32, i32)> {
            let pixels = self.0.borrow();
            let mut inked = Vec::new();
            for (y, line) in pixels.iter().enumerate() {
                for (x, pixel) in line.iter().enumerate() {
                    if *pixel == Some(true) {
                        inked.push((x as i32, y as i32));
                    }
                }
            }
            inked
        }
    }

    impl Marker for Grid {
        fn block(&self, rect: Rect) {
            self.paint(rect, true);
        }
        fn stroke(&self, _: Point, _: Point) {}
        fn ring(&self, _: Rect) {}
        fn clear(&self, rect: Rect) {
            self.paint(rect, false);
        }
        fn outline(&self, _: Rect) {}
    }

    /// The crescent inks the pixels a disc with a disc cleared out of it
    /// did, and paints nothing else: the bite keeps whatever was under it.
    #[test]
    fn the_moon_inks_its_crescent_and_leaves_the_bite_alone() {
        let bounds = Rect::new(0, 0, 32, 32);
        let drawn = Grid(RefCell::new([[None; 32]; 32]));
        moon(&drawn, bounds);
        let was = Grid(RefCell::new([[None; 32]; 32]));
        let radius = bounds.width() / 2 - 1;
        disc(&was, bounds, radius, true);
        let middle = centre(bounds);
        let bite = Point::new(middle.x + radius / 2, middle.y - radius / 6);
        for row in -radius..=radius {
            let half = half_width(radius, row);
            if half > 0 {
                was.clear(Rect::new(bite.x - half, bite.y + row, half * 2, 1));
            }
        }
        assert_eq!(drawn.inked(), was.inked(), "the same crescent");
        let painted_paper = drawn
            .0
            .borrow()
            .iter()
            .flatten()
            .any(|pixel| *pixel == Some(false));
        assert!(!painted_paper, "no paper painted over the bite");
    }
}
