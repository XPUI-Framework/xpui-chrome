# Design decisions

The arguments behind choices the code states in one sentence. Each section
names the item that carries the sentence. What the components are, and what
a backend hands them, is in [the reference](reference.md).

## The knob carries the focus mark

`draw_slider` has to tell three states apart on one bit of colour, and the
knob is the one part of the control still painted paper — so idle leaves it
so, focus fills it with a dither, and an open control adds one outline around
the whole control.

Two other marks were built and rejected by eye. A bar down the leading edge
lands where a stepper draws its `-` and reads as part of the glyph. A box
around a wide, mostly empty control is the heaviest thing on the panel. And a
second *shade* for the track is not available at all: `fill_rect_dither`'s
flag is a parity, not a density, so both of its values are the same 50%
checkerboard on opposite squares. That is what left the knob as the only place
with a change of shade still in it.

## A macro rather than a blanket impl

`impl<T: Surface + TextMetrics> Chrome for T` is what `plain_chrome!` obviously
wants to be, and it is illegal: both the trait and the type parameter are
foreign to this crate, so the orphan rule rejects it (`E0210`). The macro
writes the same impl into the backend's own crate, where it is allowed. Which
of the trait's methods are also plain functions, for a backend that wants
only some, is in [plain chrome](reference/plain-chrome.md#what-it-writes).

## Selection is a highlight, not an inversion

`Surface::draw_text` always paints ink, so filling a row black and drawing the
label over it erases the label. The selected row, in a list or a dialog, gets
CrossPoint's Lyra highlight instead: `Ink::LightGrey`, the backend's light
grey, filled behind the row in a rectangle rounded to 6 pixels, Lyra's
`listRowRadius`, with the words black on top and no outline. It matches the
highlight `xpui` draws behind every other focused control by default. A list
row follows the app's choice: it reads `SelectionStyle::current()`, so an app
that keeps the ring gets a ring round the row, inside its edge, drawn after
the words. The bar
down the leading edge and the outline it replaced are gone;
`Metrics::selection_marker_width` still sets the words in by its width, so
they did not move.

## One layout function serves the dialog and its hit-testing

`draw_option_popup` paints the rows and `option_popup_row_rect` reports where
they are; both go through `option_popup_layout`. Deriving that geometry twice
is how a dialog ends up painting row 3 where row 2 responds to a touch — a
failure that looks completely fine until somebody taps it.
`every_dialog_row_is_painted_where_hit_testing_says_it_is` selects each row
in turn and asserts that the rect `option_popup_row_rect` reports is exactly
the one the row was outlined in, so a pixel of drift in position or size
fails it.

## It depends on `xpui` and nothing else

Not on a backend, not on a board. What a component paints with are the
drawing primitives of the canvas a backend hands it, measured with
`Font` — and
everything it needs to know about a panel arrives as a `Metrics`. A
dependency on a backend would make every other backend depend on one of its
peers; a dependency on a board would put a device name below the seam `xpui`
keeps every device above.
