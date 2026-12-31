# RFC 0171: Direction example

- Baseline `217cbf08`, Dioxus 0.7.10 and published 0.11.0
- Work in [M316](../../TODOs.md#m316-direction-example)

## Evidence

Open `/components/direction?lang=en` at 320 by 560 px with double
text. Switch to Chinese. The toggle and instructions stay in
English. The instructions take 320 px of height and describe
arrow keys, but the preview has no items to navigate.
Neither language guide includes a Rust example.

In Chrome 159 and WebKit 26.5, start on the middle of three
native radios inside a wrapper with `dir="rtl"`. ArrowLeft goes
to the third item in Chrome and the first in WebKit. The same
experiment with a native range also gives different results.
The library's horizontal Radio Group goes to the third item
in both browsers. The account Tabs example follows the inner
direction across RTL, LTR and RTL changes under an RTL parent.
It skips the disabled item, wraps and honors Home and End.

## Decisions for this version

1. Show how to scope direction with `direction` alone. Include
   a nested override, explain the default wrapper and distinguish
   text direction from language. Compile both guides with the
   workspace and 0.11.0 crate and source copy.
2. Replace the preview's `toggle` dependency with `tabs`. Two native
   buttons change the reading direction of a numbered itinerary.
   Keep the controls and help outside that scope. Use stable
   values to retain the selected stop when direction or language
   changes. Show the next key and make focus and selection visible
   with forced colors. Keep the stops on one row with double text.

The [existing keyboard script](0025-right-to-left-arrow-mirroring.md)
already reads computed direction on every key press. Keep the
Direction API and its install independent of Tabs. Revisit the
script if the runtime RTL cases fail under
`npm run verify:runtime-interactions -- --csp`.

## Acceptance

Fail the guide build on the missing examples and the browser check
on the old preview. Check order, focus, selection, wraparound, panel
links, language changes, narrow screens, touch and presets. Run
`npm run verify:example-installs -- --run direction_rtl` and its
`--copy` variant. Compare scoped and copied CSS to the full scan,
check strict CSP, published installs and the optimized Pages build.

## Keyboard focus in forced colors

The first preview build exposed a shared defect during M316.2.
In Chromium 149 with forced colors, press Home on a tab, then
Tab into its panel. Both focused elements have no outline or
box shadow. The standalone account example has the same
failure. In the Underline list, selected and
unselected triggers also share the same border and text colors.

Use the existing Button pattern, `focus-visible:outline-hidden`,
on the tab and panel. It keeps the normal focus ring and restores
a system outline in forced colors. Underline the selected label
in forced colors so focus and selection remain distinct. Apply
both changes to the template. Check all variants, vertical
navigation and custom classes. The copyable example must also
set these styles explicitly for published 0.11.0. Check it in
both install modes before dropping any compatibility classes.

## Checks and cost

The new browser check failed on the original preview's missing
tab list. The first itinerary build failed the forced-color outline
check. Two Tabs tests failed before updating the shared classes.
All 11 Tabs tests now pass with only `tabs` enabled. The runtime
check verifies the outline and the selection after Tab moves
focus into the panel. Chromium 149 also passed that sequence on
all four lists on the Tabs page, including the vertical example.
In normal colors all retained their focus rings.

Chrome 159 and WebKit 26.5 each checked 48 layouts and 240 taps
with two languages, two outer directions, normal and double text
and six widths from 320 to 1366 px. Removing the inner `dir` in
an LTR parent reversed the RTL key result in Chromium. Both
browsers rendered the guides' SSR output at 320 and 1366 px
with the Arabic label on the right and the reference on the
left, regardless of the parent direction.

The guide uses no component script. Keeping its Rust snippet
fixed and varying only the installed features gave these local
measurements. CSS sizes are bytes at gzip level 9. The last
column totals uncompressed bytes under `src/components/ui`.

| Features | Scoped CSS | Copied CSS | Copied Rust bytes |
| --- | ---: | ---: | ---: |
| `direction` | 2,918 | 2,553 | 117,244 |
| `direction` and `tabs` | 4,597 | 4,515 | 148,646 |

The itinerary itself needs both features and uses the existing
Tabs script. Its full, scoped and copied stylesheets measured
19,930, 5,136 and 5,068 bytes respectively at gzip level 9.
All 33 elements matched across scans at 206 and 700 px in both
directions, with forced colors on and off. Removing `direction.rs`
from the scoped scan changed the wrapper from contents to block.

The optimized site's JS, Wasm and CSS grew from 1,815,146 to
1,818,830 bytes combined at gzip level 9. CSS grew from 46,994
to 47,040 bytes. The build still reports dx 0.7.12 alongside
Dioxus 0.7.10. Native WebViews and screen readers were not tested.

Both pages passed contrast and axe checks across all 33 presets
in English and Chinese. The workspace passed 774 tests, Clippy,
CLI template parity, generated fixtures, `npm run verify`, 62
strict CSP fixtures and hydration with 136 IDs on three requests.
Both workspace install modes passed the clipboard and strict CSP
checks. All four published 0.11.0 apps from the two languages
and install modes passed the keyboard check under strict CSP in
Chromium 149 and WebKit 26.5. The Pages checks passed 117 routes
and the 404. The PR site checks passed both languages at 320 and
375 px with `--webkit-search`.
