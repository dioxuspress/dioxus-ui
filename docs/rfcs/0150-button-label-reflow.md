# RFC 0150: Button label reflow

- Baseline: `5737652f`, Dioxus 0.7.10 and published 0.11.0
- Work: [M295](../../TODOs.md#m295-button-label-reflow)

## Button height

Repeat the [button survey](0149-preview-reflow.md#density-and-icon-control).
In each browser 35 of 1,296 buttons let text extend outside their
edges. Keeping a fixed height and setting `min-height: min-content`
with 0.25 rem vertical padding removed all 35 in Chrome 159 and
none in WebKit 26.5.

Using the current height as the minimum fixes wrapping, but changes
explicit overrides. On a Comfortable medium button in both browsers,
`height: auto` grew from 20 to 40 px and `height: 24px` grew from
24 to 40 px. The Compact equivalents both grew from 32 to 40 px.
The 56 px override and the Touch minimum survived.

Keep the current Button defaults. Use the [documented automatic
height](../components/button.md#api-surface) on long actions and
triggers, allowing for border thickness. Keep the native density
minimum. Check the two icon rows, disabled actions and the File
Input control. Revisit shared sizing if `npm run verify:visual`
and both browser surveys pass with the candidate defaults, including
the overrides above and unchanged desktop dimensions at normal text.

## Open panels

At 320 by 560 px, double text and Touch density, open each
example with Enter. Choose Simulate failure in Sonner.
Both engines give the following English measurements.

| Surface | Available | Observed |
| --- | ---: | --- |
| Release terms | 560 px high | 890 px high, top at −165 px |
| Drawer actions | 476 px high | 1,224 px of content without scrolling |
| Failure notification | 254 px inside the border | 499 px of content clipped |

Let Sonner content and actions wrap within the available space,
including when the icon is absent. Scroll long stacks in the
viewport. Keep the pause, retry and dismissal behavior, allow
caller styles and mirror the defaults in the CLI template.

For the two overlays, bound the examples to the viewport and keep
all actions in the reading order. Use the original type scale and
semantic colors. Give long labels room to wrap and keep the title
clear of the close button. Localize both Sonner examples, keep
the current state on language changes and include layout utilities
needed by apps using the published release.

## Verification

Measure text ranges and scroll dimensions at 320 and 1366 px
in both languages. Check keyboard access, focus return, short
viewports, RTL and Touch. Verify local and 0.11.0 crate and
source-copy installs, optimized Pages, theme contrast and CSP.
Include a failing baseline for the browser checks.

## Sonner results

Run `cargo test -p dioxus-shadcn --no-default-features --features sonner --lib sonner::tests`.
Two new tests failed on the original classes. A third check
caught a 32 px minimum blocking `h-6 py-0`. Use 0.375 rem
minus the border on each side instead. All six tests and both
CLI template checks pass.

Keep the original English example. Run the loading, failure,
retry and success sequence at two widths, two text sizes, three
densities and both directions. Each browser checked 96 states.
The original 499 px failure row now fits within 286 px and
the retry action remains in view. A 72-character token makes
the stack 447 px tall on a 320 px square screen. Focusing Close
scrolls it into view without horizontal scrolling. Repeat with
the final action classes and regenerated CSS. The short action
measures 32 px at normal density and 44 px at Touch.

The runtime check also exercises a 206 by 120 px stack without
an icon, a long identifier and keyboard dismissal. Run
`npm run verify:csp` to include this case.

## Additional label survey

At 320 px and 200% text, walk the text nodes of every visible
preview button. Compare each text range to its button. Ignore
SVG and visually hidden names, including the alignment controls
in Button Group that switch to icons via a container query.
Use computed clipping to identify those hidden labels.

Besides the five vertical failures, both browsers found the
Inspector label 20.4 px outside each horizontal edge in the
right Sidebar example. Its frame shows 204 px of 492 px and
the sidebar itself begins 276 px from the preview start.
Changing the label alone would leave the panel inaccessible.
Handle the two Sidebar layouts together in a separate pass.

## Class overrides

The first flex shorthand left seven avoidable conflicts in
`npm run verify:class-merge`. The focused `flex-1` test reproduced
the conflict. Separate `grow` and `basis-[min(9rem,70%)]` utilities
let the existing merge table remove both. The check now reports
zero false removals and zero avoidable losses. The same 96 states
per browser pass with the final content and action utilities.
All 59 interaction fixtures passed under strict CSP.
