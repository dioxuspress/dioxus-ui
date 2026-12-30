# RFC 0180: Command in forced colors

- Baseline `a6209c17`, Dioxus 0.7.10
- Work in [M325](../../TODOs.md#m325-command-in-forced-colors)

## Evidence

On the optimized Command page in Chromium 149, enable forced
colors, focus each input and press Arrow Down. The active ID
changes to Search, Dialog or Button Group. All three rows have a
white background on a white panel. Only the inline example has
a return symbol. Its wrapper loses its shadow. All three inputs
and highlighted rows have no outline.

In ordinary colors the inline palette already draws a focus ring
around the group. The dialog changes the color of its separator.
Site search and a default input have no equivalent focus style.

## Decision for this version

Draw a 2 px focus outline inside the default input in the theme's
focus color. Keep the inline example's outer ring in ordinary
colors without drawing a second visible ring. In forced colors
outline the highlighted row inside its bounds as well. Both the
palette and the scroll area clip content at their edges.

Use the existing `data-highlighted` attribute and keep focus on
the input. The browser already exposes the correct option through
`aria-activedescendant`. Limit the change to Command utilities,
the matching CLI template and example styling. No additional
runtime code, features or dependencies are needed.

## Header hit area

The extended keyboard and touch checks exposed an overlapping
close button at 320 px and 200% text. The example's input spans
x = 33 to 287. The button starts at 159 because the default
`right-4` wins over `end-0`. Tapping the input center closes the
dialog. Site search has the same conflict with `end-1`.

Place the input and a static close button next to each other in
both headers. Keep the button outside the label and listbox,
with its own inset focus indicator. Check both rectangles and
touch the center of each control on the optimized site.

At the same size the English search list measures 307 px inside
254 px. Fifteen of 113 options clip their content. Allowing words
to break clears the overflow but splits even short categories
such as Actions. Place the category below the title on narrow
lists and keep two columns where the container has room.

## Acceptance

Fail the class and browser checks on the baseline. Check first,
middle and last options, filtering to zero results, composition
events, Escape and focus return. Exercise English and Chinese,
small screens, large text, ordinary and forced palettes, both
installation modes and a Command-only Tailwind scan. Run the
workspace, strict CSP, hydration and optimized site checks.

## Checks and cost

Two Rust tests and all three [keyboard paths](../../scripts/browser-check-support.mjs)
failed on the baseline. With only `command` enabled, a separate
SSR app also reproduced the missing input outline. After the
change the default and custom focus colors, forced outlines and
Touch sizes matched in the broad and scoped scans. With gzip
level 9 the broad scan stayed at 18,799 bytes and the scoped scan
went from 4,120 to 4,109 bytes. Both scans used the same fixture,
including an input with a custom width and outline color.

The [site test](../../scripts/site-verify.mjs) caught both the
accidental dismissal and the clipped results. At 320 px with
200% text, both header fields now end at x = 191 where their
close buttons begin. Chrome and WebKit passed 16 more checks at
320 × 480 in both directions and languages. Tapping the field
kept it focused, Home and End showed the full active row, no
result overflowed and tapping close returned focus to the trigger.

| Browser | Ordinary | Forced light and dark | Targets checked at nine points |
| --- | ---: | ---: | ---: |
| Chromium 149 | 56 | 112 | 192 |
| Chrome 159 | 56 | 112 | 192 |
| WebKit 26.5 | 56 | — | 64 |

The 392 cases covered both languages at 320 and 1366 px, 100%
and 200% text, all three example densities and the site's search.
They included composition key events, empty results, Home, End,
Tab and dismissal. In 18 Chromium captures of first, second and
last results across the three surfaces and both forced palettes,
we sampled all four edges 1 px inside each outline. The focus outline
differed from its surroundings by 204 in at least one RGB channel
and the row outline by 255. The inline example and filtered site
search passed contrast and axe checks in both languages across
all 33 themes. Native high contrast settings, real
input methods, screen readers and native WebViews remain untested.

The optimized site grew from 1,825,110 to 1,825,429 bytes across
JS, Wasm and CSS at gzip level 9, including 8 extra CSS bytes.
The build still reports dx 0.7.12 with Dioxus 0.7.10.
All 777 workspace tests, Clippy, registry and template parity,
`npm run verify`, generated fixtures and hydration passed. The
62 runtime fixtures passed with and without strict CSP. Both
install modes compiled both examples and ran the keyboard and
bilingual clipboard checks under strict CSP.
The Pages build passed 117 static routes and the 404 check.
The PR site run with WebKit search passed, including English and
Chinese layouts at 320 and 375 px.
