# RFC 0194: Menu focus

- Baseline `f29f4a95`, Dioxus 0.7.10
- Work in [M339](../../TODOs.md#m339-menu-focus)

## Evidence

At 320 × 568, turn on forced colors in Chromium 149. Start on Setup
and press Tab twice. Themes and UI kit receive focus, but the browser
drops the ring shadow and the outline is disabled. The current page
background and the masked chevron both take the canvas color in light
and dark palettes. The chevron still transitions for 150 ms with
reduced motion enabled.

Across 33 presets, the focus ring fell below 3:1 in 11, reaching
1.37:1 in Pastel. The accent background alone never exceeded 1.37:1
against the surrounding menu. Chrome 159 and WebKit 26.5 passed the
nine Touch points on each button at 100% and 200% text.

## Decision for this version

Use an inset outline so the two-pixel gap between items stays clear.
Follow the text color on plain and accent backgrounds unless the app
supplies `--dxui-focus`. Mark the current page at the inline start,
independently of focus. Use system colors on the marker and chevron
in forced palettes. Respect reduced motion and `data-dxui-motion="off"`
on both item and chevron. Keep the existing Tab order, links, buttons,
disabled behavior, group state, sizes and feature dependencies. These
states already exist in the markup and need no new prop or script.

## Acceptance

Check the isolated feature, template and scoped CSS with a link,
button, disabled link and group. Verify focus overrides, marker side,
toggle direction and both motion preferences. Check 3:1 across the
33 presets, both forced palettes, RTL, double text and Touch. Exercise
the bilingual [M252 example](0107-select-and-menu.md) in both install
modes including 0.11.0, strict CSP, hydration and optimized Pages.
Record the size impact.

## Implementation

The old classes failed the isolated Rust assertion and the browser
focus check. With motion turned off, both transitions still ran in
the scoped stylesheet. The corrected item uses a two-pixel inset
outline and a short leading bar on the current page. The bar uses
logical positioning and occupies the existing padding. Its color
and the outline follow the text, including on accent backgrounds.
In forced colors the bar uses `CanvasText` and the chevron uses
`ButtonText`. The browser can still adjust the outline.

The scoped CSS check tabs through a link, button and group, skipping
the disabled link. Maroon and navy text supply the default outline.
A green override wins independently of the bar. Removing the two
forced color rules from a temporary component copy reproduced a
white marker on white even with the example unchanged.

The copyable example includes the missing styles for published
0.11.0. Once both published install paths carry the defaults, remove
the extra example classes and rerun the two standalone Web checks.

## Browser results

At 320 × 568 in Chromium 149, Tab from Setup to Themes. Sample
the bar against Setup, the outline against Themes and the chevron
against UI kit in the rendered screenshot. The English and Chinese
previews had the same minima across the 33 presets.

| Indicator | Lowest contrast before | Lowest contrast after |
| --- | ---: | ---: |
| Focus on Themes | 1.37:1 | 5.45:1 |
| Bar on Setup | Absent | 4.94:1 |
| UI kit chevron | 5.45:1 | 5.45:1 |

All three remained visible in light and dark forced colors. The
33 preset checks found no low-contrast text or axe violations.
Chromium 149 and WebKit 26.5 each passed 396 focus checks with
isolated CSS across the link, button and group, both directions,
two text sizes and all presets.

The optimized site passed 360 combinations in Chrome 159 and
120 in WebKit 26.5. These covered English and Chinese, five
widths from 320 to 1366 px, three densities, both directions and
100% and 200% text. Chrome also ran both forced palettes. Both
engines passed 224 taps each at the four corners of the central
44 px target. Each toggle fired one rotation transition by default,
none under either motion preference and one after restoring motion.

## Cost

The SSR sample is the five-row Menu in `scripts/scoped-css-verify.mjs`.
`dxui add menu` kept the same nine Rust files including `mod.rs`.
Only `menu.rs` changed. Compressed sizes use gzip level 9.

| Bytes | Before | After |
| --- | ---: | ---: |
| Menu source | 6,597 | 7,046 |
| Sample HTML | 2,816 | 3,850 |
| Sample HTML, gzip | 699 | 838 |
| Scoped Menu CSS, gzip | 4,530 | 4,615 |
| Site CSS, gzip | 48,943 | 49,036 |
| Site JS, Wasm and CSS, gzip | 1,837,712 | 1,838,905 |

## Installation and verification

`npm run verify:example-installs -- --run menu_docs` and the
`--copy` variant passed native, Wasm, bilingual clipboard and strict
CSP checks. The optimized clipboard output also produced four
standalone apps using the published 0.11.0 crate and CLI. Chromium
and WebKit verified both languages in each mode, including double
text, disclosure, active item changes and focus.

The four isolated Menu tests and all 800 workspace tests passed,
along with formatting, Clippy, `npm run verify`, registry, template
parity, generated fixtures, scoped CSS, class merging and hydration.
All 62 interaction fixtures passed with and without strict CSP.
Chromium and WebKit passed the motion suite.

The optimized Pages build passed static and mounted route checks
and `npm run verify:site` with `--pr --webkit-search`. All 117 routes
fit at 320 and 375 px in both languages. The broader two-theme audit
in PR mode samples Home, Dialog, Data Table and Dashboard.

The build reported the existing dx 0.7.12 and Dioxus 0.7.10 version
mismatch and Rust's future compatibility warning for `block` 0.1.6.
Forced colors and touch were emulated. Physical devices, native
WebViews and screen readers were outside these checks.
