# Changelog

## 0.2.0 (unreleased)

Breaking, to match xpui 0.2.0. Each entry says what changes against 0.1.0.

### Migrating from 0.1.0

- A backend passes the surface it draws on first to every drawing function: `draw_header(&metrics, title, subtitle)` → `draw_header(self, &metrics, title, subtitle)`.
- A backend that matches every `ThemeMetric` before asking `Metrics` adds `ThemeMetric::Stroke`, `Selection` and `SelectionOffset` arms.
- `popup_layout(…)` and `PopupLayout` are chrome's own: `option_popup_row_rect` answers where an option's row is, for a tap, and `draw_option_popup` paints there.
- A `Labels` written out in full adds `axis_hints: ["Left", "Right"]`, in its reader's words; one written `..Labels::ENGLISH` gets the English pair.

### Changed

- **Built against xpui 0.2.0.** Chrome draws through `xpui::host::Surface`, the host trait's new name.
- **The nine drawing functions take the surface to draw on, first:** `draw_button_hints`, `draw_header`, `draw_icon`, `draw_list`, `draw_option_popup`, `draw_progress_bar`, `draw_scroll_indicator`, `draw_slider` and `draw_sub_header` take `canvas: &C`, any `C: Surface + ?Sized`, before their other arguments. They drew through xpui's installed host; xpui 0.2.0 opens that only under its `engine` feature.
- **The selected row of a list or an option popup is highlighted**, as xpui marks a focused control: light grey (`Ink::LightGrey`) filled over the row, rounded 6 px as CrossPoint's Lyra `listRowRadius`, its words black on top, where a bar and an outline marked it. Its words start where they did: `Metrics::selection_marker_width` still keeps the room the bar took. No caller changes.
- **A list row is marked in the app's selection style.** `draw_list` reads `xpui::SelectionStyle::current()` and draws its fill behind the selected row and its outline over the words, on the canvas it is handed: an app that keeps the highlight gets the grey as before, and one that sets `App::selection_style(SelectionStyle::ring())` gets the ring, inside the row's edge.
- **`Metrics::metric` answers `ThemeMetric::Selection` and `SelectionOffset` with 0**, xpui's highlight: `Metrics` keeps no selection style, so a backend that keeps one answers both with `SelectionStyle::metric` before asking `Metrics`.
- **`draw_progress_bar(canvas, metrics, rect, current, total)`** names its `metrics` parameter, which it does not read. No caller changes.
- **`Metrics::metric` answers `ThemeMetric::Stroke` with 0**, a hairline: `Metrics` keeps no stroke, so a backend that keeps one answers it before asking `Metrics`. The glyphs draw as wide as the `.line_width` round the bar, else that.
- **A list row shares its line between title and value as an e-reader's rows do**: each keeps its width while both fit; past that the value keeps what it needs up to half the row past the gap, or all a short title leaves, and a value that is cut keeps twice the gap from the title (`2 * spacing_small` becomes `4 * spacing_small`), so the two never read as one phrase. Rows with a long value draw differently: bless their pictures after a look.
- **The moon icon inks only its crescent**: the bite is no longer painted white, so a highlighted row with the moon shows no white disc. The crescent's pixels are the same on white.

### Added

- **`Labels::axis_hints`, the words for keys that walk a row**: `["Left", "Right"]` on every preset, the full words even on the smallest. `draw_button_hints` draws them for xpui's `Hint::Left` and `Hint::Right`, which xpui asks for over Previous and Next while the focus walks a row, such as a tab bar's cells. A `HintWord` newer than this crate draws the slot's standard word.
- **Glyphs for a bar button: `xpui_chrome::glyph::{search, add, chevron_left, chevron_right}`.** Each is a `fn(&Pen, Rect)` for `xpui::BarButton::new`, so an app links only the glyphs it names. `Icon` is unchanged.
- **The icons as views: `xpui_chrome::icon::{Sun, Moon, Gear, ChevronLeft, ChevronRight, ChevronUp, ChevronDown, Check, Cross, Battery, Wifi, Book}`**, for `xpui::Label::with_icon("Library", icon::Book)`. Each is its `Icon`'s outline in a square one line tall, drawn with the app's pen, so an app links only the icons it names, where `Label::new(Icon::Book, …)` links them all through the host's `draw_icon`: about 1.9 KB in the OPDS browser. `draw_icon` and the views share one drawing per icon, so the two draw the same pixels; nothing a backend draws changes.

### Removed

- `popup_layout` and `PopupLayout` from the public API: the two functions that read the layout, `draw_option_popup` and `option_popup_row_rect`, stay.
