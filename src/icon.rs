//! The icons as views, one type each, for `xpui::Label::with_icon`: an app
//! links only the ones it names.
//!
//! Each is the [`Icon`](crate::Icon) of the same name in its outline, drawn
//! with the pen of a [`Canvas`] in a square one line of the interface font
//! tall, rounded down to an even edge as [`icon_size`](crate::icon_size)
//! rounds it, and in the same strokes [`draw_icon`](crate::draw_icon) draws:
//! the two share one drawing per icon. The back arrow is not one of them; a
//! pushed screen's bar draws it.
//!
//! ```rust
//! # use xpui::Label;
//! use xpui_chrome::icon;
//!
//! # xpui::testing::install();
//! # let _: Label<()> =
//! Label::with_icon("Library", icon::Book);
//! ```

use xpui::{Canvas, Font, Pen, Rect, Size, View};

use crate::icons::{drawings, drawn_edge, marks};

/// The square an icon view takes: one line of the interface font.
fn square() -> Size {
    let edge = drawn_edge(Font::ui().line_height());
    Size::new(edge, edge)
}

/// A unit struct per icon, each a [`View`] of a canvas that draws it.
macro_rules! icon {
    ($($(#[$doc:meta])* $name:ident => $draw:expr;)*) => {$(
        $(#[$doc])*
        #[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
        pub struct $name;

        impl<M> View<M> for $name {
            fn body(self) -> impl View<M> {
                let square = square();
                Canvas::new($draw).sized(move |_| square)
            }
        }
    )*};
}

icon! {
    /// Brightness, a frontlight, daytime.
    Sun => |pen: &Pen, bounds: Rect| drawings::sun(pen, bounds, false);
    /// Night, sleep, a dark theme.
    Moon => |pen: &Pen, bounds: Rect| drawings::moon(pen, bounds);
    /// Settings.
    Gear => |pen: &Pen, bounds: Rect| drawings::gear(pen, bounds, false);
    /// Previous, or "this goes back a step" inside a control.
    ChevronLeft => |pen: &Pen, bounds: Rect| marks::chevron(pen, bounds, -1, 0);
    /// Forward, or next, or "this row opens something".
    ChevronRight => |pen: &Pen, bounds: Rect| marks::chevron(pen, bounds, 1, 0);
    /// Up, or previous.
    ChevronUp => |pen: &Pen, bounds: Rect| marks::chevron(pen, bounds, 0, -1);
    /// Down, or next, or "this opens below".
    ChevronDown => |pen: &Pen, bounds: Rect| marks::chevron(pen, bounds, 0, 1);
    /// A confirmation, or a setting that is on.
    Check => |pen: &Pen, bounds: Rect| marks::check(pen, bounds);
    /// A dismissal, or a setting that is off.
    Cross => |pen: &Pen, bounds: Rect| marks::cross(pen, bounds);
    /// Charge, its body outlined.
    Battery => |pen: &Pen, bounds: Rect| drawings::battery(pen, bounds, false);
    /// Wireless, in the usual three arcs.
    Wifi => |pen: &Pen, bounds: Rect| drawings::wifi(pen, bounds);
    /// A book, a library, a document.
    Book => |pen: &Pen, bounds: Rect| drawings::book(pen, bounds, false);
}
