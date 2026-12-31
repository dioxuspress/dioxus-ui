# RFC 0168: Link contrast and destinations

- Baseline `a4a168e3`, Dioxus 0.7.10 and published 0.11.0
- Work in [M313](../../TODOs.md#m313-link-contrast-and-destinations)

## Evidence

Open `/components/link?lang=en`. On Corporate, Hover underline
uses white text on white. On Pastel, Primary has 1.37 to 1
contrast. With transitions disabled, Chrome 159 and WebKit 26.5
both found failing labels on 29 of 33 presets. Switching the text
to the page foreground cleared every failure. In Chrome forced
colors the focused link has neither an outline nor a shadow.
Switching languages leaves all five names in English. The first
four names describe styles without saying where the links lead.

## Decisions for this version

1. Keep the nine variants and three underline modes. Mix page
   foreground into light accents. Keep a visible color cue even
   without a line. In both engines, mixing 75% foreground into
   Secondary still failed on Retro. With 85% foreground, Accent
   and Success failed on Valentine. A 90% foreground mix passed
   for all five accents. Muted foreground and Destructive already
   passed as solid text. Give keyboard focus its own outline and
   allow long labels to wrap. Keep crate and CLI classes in sync.
2. Use descriptive bilingual destinations, preserve the selected
   language in documentation URLs and identify the new tab before
   activation. Show the underline choices, including a cue for
   the link without a line. Update both guides and exercise the
   example as copied into a separate project.

The shared Link can appear within a sentence. Keep large touch
targets in the example. Keep native navigation, scheme filtering
and the existing `link` feature. No router or script is needed.
Revisit the palette if `npm run verify:site` fails the new Link
preset checks.

## Acceptance

Check regular and hovered text across all presets. Exercise
keyboard focus, forced colors, narrow widths, double text,
RTL, class overrides and external attributes. Run workspace
tests, template parity, generated fixtures and `npm run verify`.
Test the optimized site and both languages. Check both install
modes with `npm run verify:example-installs -- --run link_variants`
and its `--copy` variant. Compare full and scoped styles.

## Shared styles

The first two assertions failed against the old classes. With
`text-[color:color-mix(...)]`, an app's `text-foreground` still
left the original color in the class list. The class merger
recognizes the literal `color-mix` function directly. Omitting
the type hint fixed the override without changing the merger.
The isolated `link` feature builds for `wasm32-unknown-unknown`.

Primary and Secondary mix 80% page foreground into their fill
colors. Accent, Success and Warning use 90%. Neutral sits halfway
between foreground and muted foreground. The underline uses the
text color and thickens on hover. Muted and Destructive keep
their solid colors until hover. Each link draws a 2 px focus
outline with 2 px clearance. The page's motion preference and
`prefers-reduced-motion` both turn off the color transition.

With the generated CSS in Chrome 159 and WebKit 26.5, all nine
variants passed 4.5 to 1 for regular and hovered text on the
33 presets and both default themes. Each engine passed keyboard
focus checks for all 27 combinations of variant and underline
mode. Chrome also checked forced colors. Use a mouse context
for hover checks. In WebKit the touch context leaves the
hover-only thickness at `auto`.

The label `DioxusPressComponents/MessageScroller` previously
occupied 315 px inside a 140 px parent. It now fits. Each engine
passed 48 bounds checks across four widths, both directions, two
text sizes and three labels, including Chinese.

## Destinations

The first browser check failed on the missing navigation label.
The new example shows each Rust variant beside a destination.
The eight guide links include `?lang=en` or `?lang=zh`, even
when copied to another host. The final link announces a new
tab and keeps `noopener noreferrer`. Badge styles adds a line
on focus or hover. Status indicators keeps its arrow without
adding a line.

At desktop width the initial grid had four columns and a single
link on the last row. Its focus outline touched the variant
name. The final grid uses three columns from 35 rem, two from
17 rem and one below that. In two columns the external link
has its own row. A gap separates each label from the outline.

The first double-text checks passed. At 100% in Chinese the
42 px Toast link missed all three rightmost points in the
44 px hit grid. Repeating the test at ordinary size caught the
failure. The example reserves at least 48 by 44 px per link.
The install check waits for the minimum height. A flex parent
changes `inline-flex` to `flex` in the computed display value.

## Installs and size

The published 0.11.0 template sets `outline-none`. Specifying
the width and color alone left the outline style at `none`.
The example now specifies `outline-solid` too. The old Neutral
class failed on Valentine at 4.40 to 1. The example limits its
fallback to the old Primary, Secondary and Neutral classes.
The current variant classes keep their own colors.

Copying the English and Chinese examples with the published
0.11.0 CLI and crate produced four standalone apps. Each passed
keyboard, touch target, strict CSP and 33-preset contrast checks
in Chromium 149 and WebKit 26.5.

The example requires only the `link` feature and no script.
The workspace crate and source copy passed the Web install
commands above under strict CSP. Both guide snippets compiled
to Wasm with both install modes in the workspace and 0.11.0.
The full, scoped and copied styles matched at 206 and 700 px
in both directions with forced colors on and off. Excluding
`link.rs` from the scoped scan lost the colors and flex layout.

| CSS scan | Bytes at gzip level 9 |
| --- | ---: |
| Full crate | 19,723 |
| Scoped crate | 4,127 |
| Copied source | 3,861 |

The optimized site's JS, Wasm and CSS together grew from
1,806,668 to 1,808,730 bytes at gzip level 9. CSS grew from
46,309 to 46,498 bytes. The build succeeded with the existing
version warning for dx 0.7.12 and Dioxus 0.7.10.

## Browser checks

On the optimized build Chrome 159 and WebKit 26.5 each passed
48 layouts and 432 touch activations across six widths, two text
sizes, both directions and both languages. Both passed 297 mouse
hover checks across the 33 presets. Keyboard focus stayed visible
at widths of 320, 568 and 1366 px, including Chrome forced colors.
The browser test served local Pages files at the destination
URLs. Enter and clicks reached all eight routes in both
languages. The external destination was checked by its anchor
attributes without visiting it.

The Link route passed the preset contrast and axe checks in
English and Chinese. `npm run verify:site-pages` checked all 117
static routes and the 404. The workspace run passed 769 tests,
Clippy with warnings denied, `npm run verify` and CLI parity.
The shared fix also passed the generated fixture smoke test,
62 strict CSP fixtures and hydration with 136 IDs on three requests.
Native WebViews and screen readers were not exercised.

The PR checks with `--webkit-search` passed all 117 routes
at 320 and 375 px in both languages. An earlier run reported
two missed points on a Tooltip trigger before reaching Link.
Five isolated repeats and the final PR run did not reproduce
it. The cause remains unconfirmed.
