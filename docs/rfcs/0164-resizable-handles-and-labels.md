# RFC 0164: Resizable handles and panel labels

- Baseline commit `f04a9dc5`, Dioxus 0.7.10 and published 0.11.0
- Work in [M309](../../TODOs.md#m309-resizable-handles-and-panel-labels)

## Evidence

At 320 by 560 px on `/components/resizable?lang=en`, press Home and
End. At normal size both labels fit. At 200% text the smaller panel
is 40.6 px wide and Files needs 55.6 px. End clips Editor. Switching
to Chinese leaves both labels and the separator name in English.

In Chrome 159 and WebKit 26.5 the Touch strip grows from 44 to 88 px
at double text and reaches outside the group. With both orientation
attributes set to vertical, a point 20 px above the line hits the
handle at 10% of its length but misses at 90%. The vertical rule
starts the strip at the left edge and still translates it left by
half its width. Chrome in forced colors paints a white divider on
white and removes the keyboard ring.

## Decisions for this version

1. Center the strip on both axes in the crate and CLI template. Keep
   Touch at 44 CSS px across the line and allow caller overrides.
   Use system colors for the divider and preserve the keyboard outline.
   Check actual pointer capture near the far end of a vertical group.
2. Keep the 20% to 80% range. Lay out each label according to its own
   panel width so a narrow panel can show the whole word vertically.
   Make the grip easy to find. Translate the live and copied examples,
   guides and accessible name. Preserve the split on language changes.

Keep the single `resizable` feature, current pointer script and existing
key directions. Reopen the script if the drag checks below miss a
limit or move the wrong panel in LTR. The [RTL key decision](../../TODOs.md#deferred-re-evaluate-when)
is independent. Keep label layout in the example since panels accept
arbitrary content.

## Acceptance

Run Rust tests, CLI parity, generated fixtures, `npm run verify` and
`npm run verify:runtime-interactions -- --csp`. Check keyboard focus,
dragging and hit testing in both orientations. Compare each label's
text bounds to its own panel at both limits. Include both languages,
directions, narrow and wide layouts, forced colors and optimized Pages.
Run `npm run verify:example-installs -- --run resizable_panels` and
repeat with `--copy`. Check scoped CSS and 0.11.0 separately.

## Shared handle

The SSR test failed with the old relative widths. In a 300 by 160 px
vertical group, dragging 16 px down from 20 px above the line at
90% of its length left the value at 50. The horizontal drag passed.

Removing the vertical strip's horizontal inset keeps the center
aligned with the divider. Chrome 159 and WebKit 26.5 now reach 60
on the same drag. Up returns to 50. At 10%, 50% and 90% along the
divider, points 21 px on either side hit the handle and points 24 px
away miss. The results hold at 100% and 200% text. A caller can
still override the strip dimensions. Chrome shows a solid outline
and a CanvasText divider in forced colors.

The pointer script, features and dependencies are unchanged. Three
server requests returned the same 136 generated identifiers. The
workspace passed 765 tests and Clippy with warnings denied.
Registry checks, template parity, generated fixtures, `npm run verify`
and all 62 strict CSP interaction fixtures passed.

## Panel labels

The first preview check failed on Files after Home. At 200% text,
the panel has 40.6 px and the vertical label needs about 33 px.
Each panel uses a container query so only the narrow one changes.
At 320 px and normal text both labels stay horizontal. The example
keeps the same 20% to 80% limits and adds a visible grip and a
percentage for assistive technology. After End and Left, switching
languages preserves the 70% split.

The example supplies a 44 px strip in every density because neither
panel contains adjacent controls. It also supplies a fallback for
0.11.0. Setting only the outline width left the style at `none` in
forced colors. An explicit solid system highlight passed the check.

Chrome 159 and WebKit 26.5 each passed 120 layouts, 360 keyboard
checks, 192 taps and 48 drags. Touch covered eight widths from 320
to 1366 px, both languages and directions, and 100%, 150% and 200%
text. Compact and Default covered 320 px. In 16 additional emulated
touch drags in Chrome, moving beyond the maximum and back to halfway
returned the divider to 50% without scrolling the page. Drags used
LTR. RTL arrow and drag mapping remain outside this change. The page
passed contrast and axe checks in all 33 themes in both languages.

## Delivery

The example uses only `resizable`. Crate and source installs passed
native and Wasm checks, the EN/ZH clipboard check and standalone
strict CSP runs. Both guide snippets compiled for Wasm in both
modes with local and published 0.11.0 packages.

Using published 0.11.0 packages, both languages and both modes
produced four standalone apps. Chromium 149 and WebKit 26.5 passed
the name, percentage, keyboard and label checks under strict CSP.
The horizontal example carries its own style fixes. Vertical groups
need the updated crate or template. Native WebViews and screen
readers were not tested.

Full, scoped and copied styles gave the same dimensions, writing
mode and grip styles at the initial split and both limits. Checks
covered 206 and 700 px, LTR and RTL, with forced colors on and off.
Removing `resizable.rs` from the scoped scan changed the group from
flex to block.

| CSS scan | Bytes at gzip level 9 |
| --- | ---: |
| Full crate | 19,479 |
| Scoped crate | 4,104 |
| Copied source | 4,082 |

The optimized site's JS, Wasm and CSS together grew from 1,796,328
to 1,797,636 bytes at gzip level 9. CSS grew from 45,860 to 45,919
bytes. The build succeeded despite the dx 0.7.12 version warning
for Dioxus 0.7.10.

`npm run verify:site-pages` passed. The optimized Pages build passed
`npm run verify:site -- --artifact <pages> --navigation --webkit-search`.
All 117 routes fit at 320 and 375 px in both languages.
