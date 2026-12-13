# Icons

Twelve icons drawn from lines and rectangles, for a backend with no asset set.
A backend on a drawing library has no bitmaps to answer `Surface::draw_icon`
with, so an icon leaves a hole, and an `icon_size` of 0 means the layout does
not even reserve space for it. These are drawn, not stored: no bitmaps, no font,
nothing in flash, and at 16 to 32 pixels on a 1-bit panel a drawn glyph and a
stored one look much the same.

![The twelve icons in two rows, outlined above and solid below: sun, moon, gear, four chevrons, check, cross, battery, wifi and book](https://raw.githubusercontent.com/XPUI-Framework/xpui-gallery/main/gallery/tests/screenshots/reference/chrome_icons.png)

They are not one of the eight components: `xpui` asks for an icon by kind,
through the host's `Surface`, and `IconRef::kind` is opaque to the framework: the
host decides what 3 means. `Icon` is this crate's answer. A backend that ships
real assets maps the same names onto those instead. An app draws them itself,
linking only the ones it names, as [views](#icons-as-views) for
`xpui::Label::with_icon`.

## Topics

| | |
|---|---|
| [`Icon`](#icon) | The icons this crate can draw. |
| [`draw_icon`](#draw_icon) | Draws `icon` with its top-left corner at `origin`. |
| [`icon_size`](#icon_size) | The edge length this crate would actually draw, or 0 if it would draw nothing — which is how the framework knows to reserve no space. |

## `Icon`

The icons this crate can draw.

```text
pub enum Icon
```

![The twelve icons in two rows, outlined above and solid below: sun, moon, gear, four chevrons, check, cross, battery, wifi and book](https://raw.githubusercontent.com/XPUI-Framework/xpui-gallery/main/gallery/tests/screenshots/reference/chrome_icons.png)

`#[repr(u16)]`, so a screen can write `Icon::Sun` and the number that crosses to
the backend is this enum's discriminant: the mapping is the enum, rather than a
table somewhere that has to agree with one. `Icon` converts into `IconRef`, in
its first variant at a 32-pixel edge, so it goes wherever `xpui` takes an icon.

| Variant | | Kind | Solid variant |
|---|---|---|---|
| `Icon::Sun` | Brightness, a frontlight, daytime. | 0 | a filled disc |
| `Icon::Moon` | Night, sleep, a dark theme. | 1 | the same: always filled |
| `Icon::Gear` | Settings. | 2 | a filled disc |
| `Icon::ChevronLeft` | Previous, or "this goes back a step" inside a control. | 3 | the same |
| `Icon::ChevronRight` | Forward, or next, or "this row opens something". | 4 | the same |
| `Icon::ChevronUp` | Up, or previous. | 5 | the same |
| `Icon::ChevronDown` | Down, or next, or "this opens below". | 6 | the same |
| `Icon::Check` | A confirmation, or a setting that is on. | 7 | the same |
| `Icon::Cross` | A dismissal, or a setting that is off. | 8 | the same |
| `Icon::Battery` | Charge; every variant past the first fills the body. | 9 | a filled body |
| `Icon::Wifi` | Wireless, in the usual three arcs. | 10 | the same |
| `Icon::Book` | A book, a library, a document. | 11 | a filled cover |
| `Icon::Back` | Back to the screen before: a shaft and a head in wide strokes. | 12 | the same |

Any `IconRef::variant` other than 0 asks for the solid one. The moon is always
filled: an outlined crescent is an arc with the bite erasing half of it, which
reads as a bracket.

**Example — an icon in a screen**

```rust
use xpui::{HStack, Icon as Glyph, IconToggle, hstack};
use xpui_chrome::Icon;

#[derive(Clone, Copy)]
enum Msg {
    Light(bool),
}

# xpui::testing::install();
let row: HStack<Msg> = hstack![8;
    Glyph::new(Icon::Book),
    IconToggle::new(Icon::Sun, true).on_change(Msg::Light),
];
```

**Example — what crosses to the backend**

```rust
use xpui::host::IconRef;
use xpui_chrome::Icon;

let wifi: IconRef = Icon::Wifi.into();
assert_eq!((wifi.kind, wifi.variant, wifi.size), (10, 0, 32));

let solid = IconRef { variant: 1, size: 24, ..Icon::Battery.into() };
assert_eq!(solid.kind, Icon::Battery.kind());
```

### Every icon

#### `Icon::ALL`

Every icon, in the order of their kinds.

```text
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
]
```

A kind is looked up in this array, so a variant missing from it is undrawable:
[`icon_size`](#icon_size) answers 0 and [`draw_icon`](#draw_icon) returns early.

```rust
use xpui_chrome::Icon;

for (index, icon) in Icon::ALL.into_iter().enumerate() {
    assert_eq!(usize::from(icon.kind()), index);
}
```

### The number

#### `Icon::kind`

The number that crosses to a backend.

```text
pub const fn kind(self) -> u16
```

The discriminant, and what `IconRef::kind` holds for this icon.

```rust
use xpui_chrome::Icon;

assert_eq!(Icon::Sun.kind(), 0);
assert_eq!(Icon::Book.kind(), 11);
```

**See also:** [`draw_icon`](#draw_icon), [`icon_size`](#icon_size)

## `draw_icon`

Draws `icon` with its top-left corner at `origin`.

```text
pub fn draw_icon<C: Surface + ?Sized>(canvas: &C, origin: Point, icon: IconRef)
```

![A book and a sun each drawn at 8, 16, 24, 32 and 48 pixels, left to right, sitting on one line](https://raw.githubusercontent.com/XPUI-Framework/xpui-gallery/main/gallery/tests/screenshots/reference/chrome_icon_sizes.png)

| Parameter | Meaning |
|---|---|
| `canvas` | What it paints on: the backend that called it. |
| `origin` | The top-left corner of the icon's square. |
| `icon` | `kind` is one of `Icon`'s kinds; `variant` other than 0 asks for the solid one; `size` is the edge to draw at, as [`icon_size`](#icon_size) rounds it. |

It paints on `canvas` with lines and rectangles alone, so a
backend with no bitmap font still has icons. It draws nothing for a kind that is
not an `Icon`, or for a size [`icon_size`](#icon_size) answers 0 to. A backend
answers `Surface::draw_icon` and `Surface::icon_size` with this function and its
neighbour.

**Example — a check at 16 pixels**

```rust
use xpui::host::IconRef;
use xpui::testing::{self, DrawOp};
use xpui::Point;
use xpui_chrome::{Icon, draw_icon};

# testing::install();
# testing::reset();
draw_icon(&testing::TestHost, Point::new(100, 100), IconRef { size: 16, ..Icon::Check.into() });

let strokes = testing::ops_log()
    .into_iter()
    .filter(|op| matches!(op, DrawOp::Line { .. }))
    .count();
assert_eq!(strokes, 2);
```

**Example — nothing to draw**

```rust
use xpui::host::IconRef;
use xpui::testing;
use xpui::Point;
use xpui_chrome::{Icon, draw_icon};

# testing::install();
# testing::reset();
draw_icon(&testing::TestHost, Point::new(0, 0), IconRef::new(99));
draw_icon(&testing::TestHost, Point::new(0, 0), IconRef { size: 6, ..Icon::Sun.into() });
assert!(testing::ops_log().is_empty());
```

**See also:** [`icon_size`](#icon_size), [`Icon`](#icon)

## `icon_size`

The edge length this crate would actually draw, or 0 if it would draw nothing — which is how the framework knows to reserve no space.

```text
pub fn icon_size(icon: IconRef) -> i32
```

0 for a kind that is not an `Icon`, and 0 below 8 pixels, where the strokes
collide and a gear and a sun are the same smudge. Otherwise the requested size
rounded down to an even number: every glyph here is symmetric about its own
centre, and an odd edge puts that centre half a pixel off, which on a 1-bit panel
is the difference between a straight line and a stepped one. It needs no host.

```rust
use xpui::host::IconRef;
use xpui_chrome::{Icon, icon_size};

let at = |size: i32| icon_size(IconRef { size, ..Icon::Gear.into() });
assert_eq!(at(32), 32);
assert_eq!(at(25), 24, "rounded down to an even edge");
assert_eq!(at(8), 8);
assert_eq!(at(7), 0, "too small to be worth drawing");
assert_eq!(icon_size(IconRef::new(99)), 0, "not an icon this crate has");
```

**See also:** [`draw_icon`](#draw_icon)

## Icons as views

The icons as views, one type each in `xpui_chrome::icon`, for
`xpui::Label::with_icon`: an app links only the ones it names. Each is the
[`Icon`](#icon) of the same name in its outline, drawn with the pen of an
`xpui::Canvas` in a square one line of the interface font tall, rounded down
to an even edge as [`icon_size`](#icon_size) rounds it, and in the same
strokes [`draw_icon`](#draw_icon) draws: the two share one drawing per icon.
The back arrow is not one of them; a pushed screen's bar draws it.

A `Label::new(Icon::Book, …)` asks the host for the icon by kind, and the
host's `draw_icon` matches on the kind, so one icon links them all: in the
OPDS browser one such label costs about 1.9 KB more than the same label with
`icon::Book`.

```rust
use xpui::{Label, LabelStyle};
use xpui_chrome::icon;

# xpui::testing::install();
# let _: Label<()> =
Label::with_icon("Library", icon::Book);
# let _: Label<()> =
Label::with_icon("Settings", icon::Gear).style(LabelStyle::Vertical);
```

| View | |
|---|---|
| `icon::Sun` | Brightness, a frontlight, daytime. |
| `icon::Moon` | Night, sleep, a dark theme. |
| `icon::Gear` | Settings. |
| `icon::ChevronLeft` | Previous, or "this goes back a step" inside a control. |
| `icon::ChevronRight` | Forward, or next, or "this row opens something". |
| `icon::ChevronUp` | Up, or previous. |
| `icon::ChevronDown` | Down, or next, or "this opens below". |
| `icon::Check` | A confirmation, or a setting that is on. |
| `icon::Cross` | A dismissal, or a setting that is off. |
| `icon::Battery` | Charge, its body outlined. |
| `icon::Wifi` | Wireless, in the usual three arcs. |
| `icon::Book` | A book, a library, a document. |

## Glyphs for a bar button

The marks a bar button shows, one function each in `xpui_chrome::glyph`,
drawn with an application's `Pen`: an app links only the ones it names. Each
is a `fn(&Pen, Rect)` for `xpui::BarButton::new`: handed the pen and the
square to draw in, it draws black hairlines inside it, the same strokes as
the icon of the same name, as heavy as the `.stroke` round the bar, else the
theme's `ThemeMetric::Stroke`.

```rust
# use xpui::{BarButton, NavigationScreen, Text};
# #[derive(Clone)]
# enum Msg { Search, Help }
# xpui::testing::install();
# let _: NavigationScreen<Msg> =
NavigationScreen::new(Text::new("Feed")).toolbar([
    BarButton::new(xpui_chrome::glyph::search, "Search", Msg::Search),
    BarButton::help(Msg::Help),
])
# ;
```

### `glyph::search`

A lens up and to the left, its handle running down to the right: search.

```text
pub fn search(pen: &Pen, bounds: Rect)
```

### `glyph::add`

A plus: add, or new.

```text
pub fn add(pen: &Pen, bounds: Rect)
```

### `glyph::chevron_left`

An arrowhead pointing left: previous.

```text
pub fn chevron_left(pen: &Pen, bounds: Rect)
```

### `glyph::chevron_right`

An arrowhead pointing right: next.

```text
pub fn chevron_right(pen: &Pen, bounds: Rect)
```
