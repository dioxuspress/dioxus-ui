# RFC 0108: Combobox

- Baseline `8d358a0b`, Dioxus 0.7.10 and the 0.11.0 Web recipes
- Work tracked in [M253](../../TODOs.md#m253-combobox)

## Reproduction

Center the Touch model button on the optimized site at 320 × 380.
Click and press ArrowUp. Chrome 159 shows the last option at 100%
text. At 200% its bottom reaches y = 649. WebKit 26.5 leaves focus
on the preview tab panel and scrolls the page by 14 px. In both
engines the framework results at 200% extend from y = 8 to 466,
covering the input at y = 146 to 234. Filtering to two rows leaves
the top edge at 8 and the bottom at 202.

Start a fresh search with `y`, highlight Yew, clear the text and press
ArrowDown. Yew and Dioxus share one ID. Sycamore and Leptos share
another. The input now points at Leptos while Sycamore is highlighted.
An Escape during composition dismisses the list. Typing `missing`
puts a message inside the listbox and fails axe `aria-required-children`.

## Plan

1. Keep the single anchor, existing flip rules and initially empty
   highlight. Use the free space beside it for Combobox. Reposition on
   result size changes. Scroll the inner list, wrap long options and
   respect explicit classes. Keep focus on the button after a click.
   Give the button arrow opening, Home, End, Space and prefix search.
   Keep native text editing on the input. Preserve IME keys and stable
   unique option IDs across filtering and reopening. Share the fixes
   with source copies. Check both browsers and the other listbox users.
2. Localize both examples, keeping model names, selection and typed
   text. Use the existing semantic field and popover tokens, left-aligned
   labels, a fluid column and a visible selection summary. Put the
   empty hint beside the list, announce result counts from a persistent
   status region and test recovery. Retain the `combobox,label` feature
   set in both Web entries. Compare with the published 0.11.0 builds.

Run the site check with `--webkit-search`, the interaction, CSP,
hydration and template checks, and both `verify:example-installs --run`
modes. Check enlarged text, Touch and the active optimized assets.
Revisit a separate placement implementation only if the anchored
tests still fail with the measured space and result resize handling.

## Component checks

In Chrome 159 and WebKit 26.5 at 320 × 380 and 200% text, the centered
field spans y = 146 to 234. The new panel spans 238 to 372. The last
model fits at 275 to 363. Both engines passed a tap, ArrowUp, Home,
End and a tap to choose at five sizes. A focus move to the search
field during opening stayed there.

Filtering to `y` and clearing the query initially left Yew highlighted
but outside the scroll area, starting at y = 423. Refreshing the
highlight after changes within the list fixed that case. New rows
receive unused IDs and existing rows keep theirs. After ArrowDown the
only target of the active ID is Sycamore. The input keeps Space,
Home and End. On macOS the latter two can scroll the document.

Reopening with ArrowDown, pressing `q` then Escape before placement
left the panel open in five of ten trials. Listening for Escape before
the first frame and preserving early highlights cleared all ten.
The resize callback schedules placement on the next frame to avoid
resize loop errors in WebKit. On Chrome, Tab could land inside a
scrollable list without a keyboard handler. Keep the list and empty
message out of the tab order so focus can leave the field.

## Language control at enlarged text sizes

The 320 px screenshots revealed a gap in the language check. With
200% root text the English header reaches 547 px in Chrome and 549 px
in WebKit. The toggle is off screen. At 125% it already extends past
the edge. Both browsers fit at 100%. The existing zoom check uses a
640 px viewport and CSS zoom, so it misses this combination.

Extend M253.2 to tap the language toggle at 320 px with enlarged text.
Below 18em use the existing brand icon as the home link, reduce gaps,
leave room for the native theme picker to shrink and keep the toggle in
view. Verify all five controls in both languages and both browsers. Keep
the default 320 px header unchanged.

With only this fix applied, the English density switch still reaches
351 px at 200% text. Allow the density buttons to wrap and check the
full document width when switching languages.
After wrapping the density buttons, the dependencies row still
extended to 321 px in Chrome and 337 px in WebKit. Stack the feature
names under the label in examples narrower than 16em.

## Site results

The framework input opens on click or typing. The empty hint sits
beside the mounted listbox. A persistent `ComboboxStatus` announces
the count while open and clears on selection or dismissal. In the
model example one visible status line shows the full selected name,
even when the button truncates it. Both examples retain their choices
through a language switch.

On the optimized build, Chrome 159 and WebKit 26.5 each passed 112
header and document width checks over eight widths from 320 to 640 px,
seven text sizes from 100% to 200% and both languages. The header
keeps five controls at 320 px. At 200% text the language button ends
at x = 314. Opening either installation recipe keeps the page at
320 px. Each engine passed 84 example layouts, 234 Touch hit probes
and 12 simulated taps. All six models were reachable without scrolling
the document. Chromium passed 144 Touch layouts across 36 theme
settings and 30 axe checks across light, dark and Nord.

The control text survey flags 85 previews out of 182, down from 86.
The framework example left the list. The model example still shows
`Gemini 2.5 Pro` in both languages. This count includes sample data.
The isolated tap test hit a bus error in the bundled Chromium shell.
The site check uses a click for the language toggle. Both system
Chrome and WebKit passed the separate tap check. This covers desktop
engines with touch simulation. Physical devices, native WebViews,
screen readers and Firefox were outside this run.

## Delivery

Run `npm run verify:example-installs -- --run combobox_search combobox_groups`
and repeat with `--copy`. Both modes passed clipboard checks in English
and Chinese and ran both Chinese Touch apps under strict CSP. The
same four Web entries built and passed the normal interactions with
the published 0.11.0 crate and CLI. At 320 × 380 with 200% text on
0.11.0, both modes placed the bottom of the framework panel at 466 px
and the last model at 657 px. Use the development crate or refresh
`combobox.rs`, `listbox.rs` and `anchored_overlay.rs` from `3981a2b3`
and rebuild Tailwind to pick up the interaction fixes.

Both examples use only `combobox,label` with default features disabled.
Compare `dxui init --crate` and `dxui init --crate --scoped` in isolated
projects. Render Chinese Touch markup with SSR and reveal the panels.
The measured styles matched in default and raised surfaces. Minified
CSS sizes use gzip level nine.

| Example | Broad CSS (bytes) | Scoped CSS (bytes) |
| --- | ---: | ---: |
| Framework | 16,499 | 5,483 |
| Models | 16,530 | 5,533 |

The site's active optimized assets grew from 1,583,271 to 1,586,194
bytes at gzip level nine (+0.18%). The latter includes 1,521,926 bytes
of WASM, 40,467 of CSS and 23,801 of JavaScript.
