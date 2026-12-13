//! Icons drawn from lines and rectangles.
//!
//! A backend sitting on a drawing library has no asset set, and
//! `Surface::draw_icon` quietly does nothing — an `Icon` leaves a hole where a
//! screen expected a glyph, and `icon_size` reporting 0 means the layout does
//! not even reserve space for it. These are drawn, not stored: no bitmaps, no
//! font, nothing in flash, and at 16 to 32 pixels on a 1-bit panel a drawn
//! glyph and a stored one look much the same.
//!
//! `IconRef::kind` is opaque to the framework: the host decides what 3 means.
//! [`Icon`] is this crate's answer; a backend that ships real assets maps the
//! same names onto those instead.

use xpui::host::{IconRef, Surface};
use xpui::{Point, Rect};

pub(crate) mod drawings;
pub(crate) mod marks;
use drawings::{battery, book, gear, moon, sun, wifi};
use marks::{On, check, chevron, cross};

/// The icons this crate can draw.
///
/// `#[repr(u16)]` so a screen can write `Icon::Sun` and the number that crosses
/// to the backend is this enum's discriminant — the mapping is the enum, rather
/// than a table somewhere that has to agree with one.
#[repr(u16)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Icon {
    /// Brightness, a frontlight, daytime.
    Sun = 0,
    /// Night, sleep, a dark theme.
    Moon = 1,
    /// Settings.
    Gear = 2,
    /// Previous, or "this goes back a step" inside a control.
    ChevronLeft = 3,
    /// Forward, or next, or "this row opens something".
    ChevronRight = 4,
    /// Up, or previous.
    ChevronUp = 5,
    /// Down, or next, or "this opens below".
    ChevronDown = 6,
    /// A confirmation, or a setting that is on.
    Check = 7,
    /// A dismissal, or a setting that is off.
    Cross = 8,
    /// Charge; every variant past the first fills the body.
    Battery = 9,
    /// Wireless, in the usual three arcs.
    Wifi = 10,
    /// A book, a library, a document.
    Book = 11,
    /// Back to the screen before: a shaft and a head in wide strokes.
    Back = 12,
}

impl Icon {
    /// Every icon, in the order of their kinds.
    ///
    /// `from_kind` looks a kind up here, so a variant missing from this array
    /// is undrawable: `icon_size` answers 0 and `draw_icon` returns early.
    pub const ALL: [Icon; 13] = [
        Icon::Sun,
        Icon::Moon,
        Icon::Gear,
        Icon::ChevronLeft,
        Icon::ChevronRight,
        Icon::ChevronUp,
        Icon::ChevronDown,
        Icon::Check,
        Icon::Cross,
        Icon::Battery,
        Icon::Wifi,
        Icon::Book,
        Icon::Back,
    ];

    /// The number that crosses to a backend.
    pub const fn kind(self) -> u16 {
        self as u16
    }

    fn from_kind(kind: u16) -> Option<Icon> {
        Icon::ALL.into_iter().find(|icon| icon.kind() == kind)
    }
}

impl From<Icon> for IconRef {
    fn from(icon: Icon) -> IconRef {
        IconRef::new(icon.kind())
    }
}

/// The smallest icon worth drawing. Below this the strokes collide and a gear
/// and a sun are the same smudge, so a backend is better off drawing nothing.
const MINIMUM: i32 = 8;

/// The edge length this crate would actually draw, or 0 if it would draw
/// nothing — which is how the framework knows to reserve no space.
///
/// Rounded down to an even number: every glyph here is symmetric about its own
/// centre, and an odd edge puts that centre half a pixel off, which on a 1-bit
/// panel is the difference between a straight line and a stepped one.
pub fn icon_size(icon: IconRef) -> i32 {
    match Icon::from_kind(icon.kind) {
        Some(_) => drawn_edge(icon.size),
        None => 0,
    }
}

/// The edge an icon asked for at `size` is drawn at, of any kind: what
/// [`icon_size`] answers for one this crate has, and the square one of
/// [`icon`](crate::icon)'s views takes.
pub(crate) const fn drawn_edge(size: i32) -> i32 {
    if size < MINIMUM {
        return 0;
    }
    size - (size % 2)
}

/// Draws `icon` with its top-left corner at `origin`.
pub fn draw_icon<C: Surface + ?Sized>(canvas: &C, origin: Point, icon: IconRef) {
    let size = icon_size(icon);
    let Some(kind) = Icon::from_kind(icon.kind) else {
        return;
    };
    if size == 0 {
        return;
    }

    let bounds = Rect::new(origin.x, origin.y, size, size);
    // `variant` is "solid rather than outline" where a glyph has both.
    let solid = icon.variant != 0;

    let marker = On(canvas);
    match kind {
        Icon::Sun => sun(&marker, bounds, solid),
        Icon::Moon => moon(&marker, bounds),
        Icon::Gear => gear(&marker, bounds, solid),
        Icon::ChevronLeft => chevron(&marker, bounds, -1, 0),
        Icon::ChevronRight => chevron(&marker, bounds, 1, 0),
        Icon::ChevronUp => chevron(&marker, bounds, 0, -1),
        Icon::ChevronDown => chevron(&marker, bounds, 0, 1),
        Icon::Check => check(&marker, bounds),
        Icon::Cross => cross(&marker, bounds),
        Icon::Battery => battery(&marker, bounds, solid),
        Icon::Wifi => wifi(&marker, bounds),
        Icon::Book => book(&marker, bounds, solid),
        Icon::Back => xpui::BackArrow::draw(canvas, bounds),
    }
}

/// The unit tests, in a file of their own: they test private functions, so
/// they cannot move to `tests/`, and a sibling keeps them beside the code
/// without sharing this file's line budget.
#[cfg(test)]
#[path = "icons_tests.rs"]
mod tests;
