# RFC 0202: Context Menu button clearance

- Baseline `df7fb540`, Dioxus 0.7.10
- Work in [M347](../../TODOs.md#m347-context-menu-button-clearance)

## Evidence

[M346](0201-example-control-focus.md#repeated-taps) reproduced
an existing touch problem. Center the canvas button at 320 × 568
and double text. The 363 px menu moves up to y = 197 to fit the
viewport. A second tap at y = 262 opens Light. At 320 × 380 the
file menu can also cover its own button.

## Decision for this version

The examples already pass a positive `side_offset` equal to half
the button height plus a 12 px gap. This is enough information to
reserve the gap in the shared placement script. Reuse the space
above and below the point, including the 8 px viewport inset,
and expose the larger height to the menu before measuring it.
At y = 284 on a 568 px viewport the limit is 240 px. At y = 142
it is 382 px, so a 363 px panel needs no scrollbar.

Restrict the change to vertically positioned point menus with a
positive offset. Clear the limit when the offset returns to zero.
Preserve the viewport cap, vertical scrolling, CSS overrides and
usable menu space if the requested gap cannot fit. Update the
crate and CLI template together.

### Compatibility

An example-only limit caused a keyboard regression in the published
0.11.0 app. At 320 × 568 with 200% text, set the menu to 240 px
with vertical scrolling and press End. The 150% item ends at
y = 674, below the panel bottom of 560. The old listbox focuses
without scrolling. The development version reveals the focused
item inside the panel. Leave the snippets compatible with 0.11.0
and ship the fix with the component.

### Opening frame

The first height fix still displaced the Chinese file button
when its center was at y = 95 in a 320 × 380 viewport. The first
frame laid out a 227 px panel in the preview. Scroll anchoring
changed the page offset from 1287 to 1261. After fixed placement
the button was 26 px lower. Giving the panel fixed positioning
from the first frame preserved the original position. Check the
scroll offset before activation and after placement.

## Acceptance

Check both buttons in English and Chinese at 200% text. Repeat
the nine-point touch grid, outside presses, Escape, Home and End.
Verify the selected item is visible, opening a submenu still works
and a new context event releases the height limit. Test LTR and
RTL, both development installation modes and strict CSP.

## Browser results

At 320 × 380 with the buttons centered and 200% text, the
baseline failed the gap check on both menus. The new file and
canvas panels leave 12 px. In a 320 × 568 viewport the centered
canvas menu starts at y = 320, has a height of 240 px and ends
at y = 560. Pressing End scrolls to 150% without selecting it.

Chromium 149 and WebKit 26.5 each passed 72 placements. Test
two languages, two directions, two buttons, heights 380, 568
and 740 px and button centers at 25%, 50% and 75% of the viewport.
In each engine 24 panels required scrolling. Home and End kept
the focused item visible. Opening, keyboard movement and submenu
return left the page in place. The submenu resets the inherited
height limit.

At 320 × 568 in Pastel, Chrome 159 and WebKit 26.5 each passed
288 simulated taps across nine points on each button at normal
and double text, in both languages and directions. Every second
tap closed the menu. A separate tap outside also dismissed it.

The 4 rem floor keeps the panel usable if space runs out. At
320 × 168 and double text in Chromium the panel was 128 px high
and covered the button. Home, End and Escape still worked.

## Cost

No feature or dependency changes. At gzip level 9 the combined
JS, Wasm and CSS of the optimized Pages site changed from
1,845,413 to 1,845,580 bytes, including 49 more bytes of CSS.
The scoped panel fixture covers several components. Its compressed
CSS changed from 8,493 to 8,532 bytes. The Button-only fixture
stayed at 5,129 bytes.

## Verification

The placement test used to wait for fixed positioning. With the
new class, a reopened panel reported y = 6484.8125 before the
first placement finished. The runtime check now also waits for
the anchor width written with the coordinates. It still checks
the position and the actual distances from the pointer.

The isolated `context-menu` feature passed 19 tests. All 804
workspace tests, formatting, Clippy, registry, template parity,
class merging, scoped CSS and `npm run verify` passed.
Run `npm run verify:example-installs -- --run context_menu_basic context_menu_submenu`
and repeat with `--copy`. All four development Web apps passed
under strict CSP with the bilingual clipboard checks. Both
examples passed native and Wasm checks in both modes.

The generated fixture, hydration and motion checks passed.
All 62 interaction fixtures passed normally and with strict CSP.
The Pages PR run passed, including 117 routes in both languages
at 320 and 375 px.

The build reported dx 0.7.12 with Dioxus 0.7.10 and the `block`
0.1.6 compatibility warning. Stable rustfmt skipped the nightly
`format_strings` option. Touch was emulated. No physical
devices, native WebViews or screen readers were tested.
