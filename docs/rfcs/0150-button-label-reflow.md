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
