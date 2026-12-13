//! The marks a bar button shows, one function each, drawn with an
//! application's [`Pen`]: an app links only the ones it names.
//!
//! Each is a [`BarButton`](xpui::BarButton)'s glyph: handed the pen and
//! the square to draw in, it draws black hairlines inside it, as heavy as
//! the `.stroke` round the bar, else the theme's `Stroke`.
//!
//! ```rust
//! # use xpui::{BarButton, NavigationScreen, Text};
//! # #[derive(Clone)]
//! # enum Msg { Search, Help }
//! # xpui::testing::install();
//! # let _: NavigationScreen<Msg> =
//! NavigationScreen::new(Text::new("Feed")).toolbar([
//!     BarButton::new(xpui_chrome::glyph::search, "Search", Msg::Search),
//!     BarButton::help(Msg::Help),
//! ])
//! # ;
//! ```

use crate::icons::marks;
use xpui::{Pen, Rect};

/// A lens up and to the left, its handle running down to the right: search.
pub fn search(pen: &Pen, bounds: Rect) {
    marks::search(pen, bounds);
}

/// A plus: add, or new.
pub fn add(pen: &Pen, bounds: Rect) {
    marks::add(pen, bounds);
}

/// An arrowhead pointing left: previous.
pub fn chevron_left(pen: &Pen, bounds: Rect) {
    marks::chevron(pen, bounds, -1, 0);
}

/// An arrowhead pointing right: next.
pub fn chevron_right(pen: &Pen, bounds: Rect) {
    marks::chevron(pen, bounds, 1, 0);
}
