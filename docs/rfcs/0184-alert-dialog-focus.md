# RFC 0184: Alert Dialog focus and reachability

- Baseline `fe86f3a7`, Dioxus 0.7.10
- Work in [M329](../../TODOs.md#m329-alert-dialog-focus)

## Evidence

Open Delete project from the keyboard. Cancel gets focus, Tab moves
to Delete, Shift+Tab returns to Cancel and Escape restores the trigger.
Chromium 149 removes both focus shadows in forced colors. Neither
button has an outline. Delete also loses its shape. In ordinary colors
the ring on each button falls below 3:1 against the panel in 11 of the
33 presets. The lowest screenshot sample is 1.37:1 in Pastel.

In Chrome 159 and WebKit 26.5 the Touch footer buttons are 40 px high.
They miss six of nine points in the 44 px target. In the English
transfer example at 320 × 568 with 200% text the locked page leaves
an 822 px panel starting at −127 px. Cancel starts at 566 px.

## Decision for this version

Keep the current initial focus, focus trap, motion preferences,
confirmation rules and public API. Use the Button focus colors and
offset on both actions. Preserve system outlines and button edges
in forced colors. Let oversized content scroll within the viewport.
Keep the focused control and its indicator in view, including after
wrapping past a disabled action. Respect Touch through the existing
density helpers. Include them in the source recipe without requiring
the Button component or a new Cargo feature.

## Acceptance

Test the two keyboard sequences before and after the change. Cover
both languages, text sizes, directions, all densities and both installs.
Measure the rendered indicators across presets. Verify short labels
under scoped CSS, overrides, SSR, hydration, motion, strict CSP and
the optimized site. Record bundle sizes and untested platforms here.

## Checks and cost

Both new Rust tests failed on the baseline. The browser saw no
outline on Cancel and the standalone scoped test missed six target
points. The two actions now share one base style. There is a gap
between the fill and the ring. In forced colors a system outline
surrounds the focused button and both buttons have a border. When
the panel itself takes focus, its outline sits inside the panel.

At 320 × 568 and 200% text, the English transfer panel now runs
from 8 to 560 px. Tabbing to Cancel brings its entire 88 px height
into view, from 423 to 511 px. A first pass used 0.5 rem of scroll
padding. At 320 × 375 in WebKit, Tab from Cancel back to the input
revealed the caret but clipped the top of the field. Matching the
panel padding of 1.5 rem fixed the return path. The browser check
measures all four edges before any manual scroll.

| Asset | Before | After |
| --- | ---: | ---: |
| Scoped CSS for `alert-dialog` alone | 4,760 | 5,024 |
| Broad CSS for the same fixture | 18,887 | 18,909 |
| Optimized site CSS | 47,336 | 47,348 |
| Optimized site CSS, JS and Wasm | 1,827,579 | 1,828,194 |

Sizes above are bytes at gzip level 9. `npm run verify:scoped-css`
compares five SSR elements and checks short Touch labels, panel
focus, the foreground fallback and a custom `--dxui-focus`.

The source template grew from 10,570 to 10,984 uncompressed bytes.
Including helper files and module declarations, the baseline registry
accounts for 157,191 bytes in 14 Rust files. A clean `dxui add alert-dialog`
now writes 159,958 bytes in 15 files. The existing
[class merge table](0088-selective-delivery.md) accounts for 104,355.
The only new file is `density.rs`. Neither Button nor Dialog is copied.
Adding Button afterward reuses the same density module. Older copies
need the updated `alert_dialog.rs`, the density module and a Tailwind
rebuild. Cargo features and the shared modal focus script are unchanged.

## Browser results

| Browser | Ordinary | Forced light and dark | Touch targets checked at nine points |
| --- | ---: | ---: | ---: |
| Chromium 149 | 96 | 192 | 192 |
| Chrome 159 | 96 | 192 | 192 |
| WebKit 26.5 | 96 | — | 64 |

The 672 keyboard cases covered both examples in English and Chinese,
LTR and RTL, 320 and 1366 px widths, 100% and 200% text and all three
densities. Cancel still comes first in the delete example. The transfer
field still gets focus first. An incomplete slug skips the action.
Entering `acme-prod` with surrounding spaces enables it. Enter updates
the result and returns focus to the trigger. Escape preserves the draft.

With 200% text and Touch density, Chrome and WebKit also checked 154
focus positions each across 22 viewport heights from 320 to 844 px.
After scrolling settled, the top and bottom of every focused control
and its outline fit in the panel. Across all presets, both browsers
passed 264 simulated corner taps each across Cancel and Delete.
With the Acid preset and a one-letter label, the target measures
44 × 44 px. Removing the Touch pseudo-element in the browser made
all four corners miss on both buttons in both engines. Setting
`overflow-hidden` on the button also clipped some of these targets.
Keep the default overflow when relying on this hit area.

In Chromium screenshots of the delete example, the ratio between
each focus ring and the surrounding panel now reaches at least 5.45:1
(Valentine). Pastel reaches 18.10:1. We sampled the middle of the top
edge after theme changes settled. All 33 presets passed axe and text
contrast checks with the panel open in both languages. Applications
that override `--dxui-focus` should check their own palettes.

The 786 workspace tests, Clippy, `npm run verify`, registry and
template checks, generated fixtures, class merging and hydration
passed. Both install modes passed the native, Wasm and bilingual
clipboard checks for both examples. The standalone source recipe
also passed `dxui doctor`. The 62 runtime fixtures passed with and
without strict CSP. Motion checks passed in Chromium and WebKit.
The Pages build served 117 routes and the 404 page. The PR run
with WebKit search checked both languages at 320 and 375 px.

The build still reports dx 0.7.12 with Dioxus 0.7.10 and a future
Rust compatibility warning for `block` 0.1.6. Physical touchscreens,
system high contrast settings, screen readers and native WebViews
remain untested.
