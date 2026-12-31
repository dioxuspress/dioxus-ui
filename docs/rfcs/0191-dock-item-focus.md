# RFC 0191: Dock item focus

- Baseline `be78bec8`, Dioxus 0.7.10
- Work in [M336](../../TODOs.md#m336-dock-item-focus)

## Evidence

On the English Dock page at 320 × 568, press Enter on Home and
Tab to Search, Inbox and Profile. In Chromium 149 with forced
colors all four buttons lose their ring. The current page bar
is white on white. Color transitions stay enabled with reduced
motion. Both text sizes reproduce these failures.

In a standalone fixed Dock with scoped CSS, substitute 34 px for
`env(safe-area-inset-bottom)`. At 100% text the item height falls
from 63 to 29 px and the icon shrinks from 20 to 9 px. The
[in-flow grid](0152-hero-dock-preview-reflow.md) already has
enough room for the four destinations at both text sizes.

## Decision for this version

Keep a short bar for the current page and draw a separate inset
outline around the focused link or button. Leave space between
the two even when they mark the same item. Respect the focus
token and both motion preferences. Add the safe area to the
default bar height. Keep the existing height override, public
helpers, native activation and routing behavior.

Use the same classes in the crate and CLI. Keep the copyable
phone example usable with published 0.11.0. No new state, runtime
script or dependency is needed for either layout.

## Acceptance

Check Tab, reverse Tab, Enter and Space. Verify the marker,
`aria-current` and status before and after activation and a
language change. Measure focus and marker contrast across the
33 presets and check forced colors. Test both directions and
text sizes, fixed and in-flow layouts, simulated bottom padding,
scoped CSS, both installation modes, hydration, CSP and Pages.

## Implementation

The Rust check failed on the missing outline. Home reported
`outline-style: none` in forced colors. The first scoped test
measured 64 px for the whole bar with a simulated 34 px inset.

The fixed bar now reserves `calc(4rem + env(safe-area-inset-bottom))`.
Keep that much space below page content. With a 34 px inset the
bar is 98 px high at normal text and 162 px at double text. The
targets above the padding are 63 and 127 px high, just as with
zero inset. The one remaining pixel is the top border. The
`h-auto` override still wins in the phone example.

The first outline sat 6 px inside the item. At double text in
a 320 px fixed Dock with four destinations, Search measured
74.44 px in an 80 px item in Chromium and WebKit. The outline
crossed the label. The scoped test uses a 75 px label to keep
the case reproducible with different fonts.

Move the 2 px outline to the inside edge and start the bar
0.25 rem below the top. The bar uses the foreground color and
`CanvasText` in forced colors. The outline takes `--dxui-focus`
when set and defaults to `--foreground`. Both native elements
skip transitions on keyboard focus, with reduced motion and
inside `data-dxui-motion="off"`. The example also clears the
old inset ring for users of 0.11.0.

Screenshots showed that the rounded phone frame clipped the
square outline on the bottom row. The example gives the buttons
the same radius as the frame. The fixed bar keeps square targets.

## Cost

`dxui add dock` still writes six Rust files. Only `dock.rs`
changed, from 3,697 to 3,860 bytes. The total went from 121,219
to 121,382 bytes. In the standalone four-item fixture, scoped
CSS went from 4,168 to 4,161 bytes and the broad scan from
19,291 to 19,307 bytes at gzip level 9.

In the optimized builds, site CSS went from 47,940 to 47,989
bytes. Compressed CSS, JS and Wasm together grew by 359 bytes,
from 1,834,295 to 1,834,654.

## Browser results

Activate Home, then Tab to Search. Sample the center of the
current page bar and the top edge of the focus outline against
the background of each button. Chromium 149 gave the same
results for both indicators in English and Chinese.

| Across 33 themes | Before | After |
| --- | ---: | ---: |
| Lowest contrast | 1.37:1 (Pastel) | 5.45:1 (Valentine) |
| Pastel | 1.37:1 | 18.10:1 |
| Themes below 3:1 | 11 | 0 |

Text contrast and axe checks passed in all presets. In forced
colors the bar was black on white or white on black. The
keyboard outline used the system color in both palettes.

At widths of 320, 375, 768 and 1366 px, test both directions,
languages and text sizes. Tab to each item, check its outline
and nine hit points before scrolling, then use Enter or Space.
Reverse Tab leaves Profile selected. After a pointer language
switch, WebKit 26.5 kept `:focus-visible` false on scripted focus
plus Shift. The test now enters Home with reverse Tab.

| Browser | Ordinary colors | Forced light and dark | Simulated corner taps at 320 px |
| --- | ---: | ---: | ---: |
| Chromium 149 | 32 | 64 | — |
| Chrome 159 | 32 | 64 | 128 |
| WebKit 26.5 | 32 | — | 128 |

With a 192 px inner frame, Chrome and WebKit each passed 264
nine-point checks across the presets and both text sizes. In
the standalone fixed Dock, Chromium and WebKit each passed
528 focus and hit checks across themes, directions and sizes.
Inside a form, Enter and Space activated Home without submission.
Tab and Enter followed the Search link to `#search`. Both engines
passed with both insets, directions and text sizes.

## Verification

The workspace passed 796 tests. All three Dock tests also passed
with only `dock` enabled. Formatting, Clippy, `npm run verify`,
registry, template parity, generated fixtures, class merging,
scoped CSS and fullstack hydration passed. All 62 interaction
fixtures passed with and without strict CSP. Motion checks
passed in Chromium and WebKit.

Run `npm run verify:example-installs -- --run dock_phone` and
repeat with `--copy`. Both local installs passed native, Wasm,
clipboard and strict CSP checks. The documented height override
on published 0.11.0 passed in both install modes with 0 and 34 px
bottom insets. Both links and buttons passed the hit checks.

With the published 0.11.0 crate and CLI, copying both languages
in both install modes produced four applications. Chromium and
WebKit passed all four at 320 × 560 with double text and reduced
motion under strict CSP. Chromium also checked both forced palettes.

The optimized Pages build passed static and mounted checks and
`npm run verify:site` with `--pr --webkit-search`. All 117 routes
fit at 320 and 375 px in both languages.

The build reported dx 0.7.12 with Dioxus 0.7.10 and a future
compatibility warning for `block` 0.1.6. The tests simulated
touch, forced colors and the bottom inset. They did not cover
physical devices, native WebViews or screen readers.
