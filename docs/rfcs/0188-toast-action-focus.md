# RFC 0188: Toast action focus

- Baseline `ec13e0d2`, Dioxus 0.7.10
- Work in [M333](../../TODOs.md#m333-toast-action-focus)

## Evidence

On the Toast page, select Touch, press Enter on Archive message
and Tab to Undo. In Chromium 149 forced colors at 320 × 568, the
existing 1 px border changes color. There is no outline or shadow
at either ordinary or double text size. Both Toast buttons suppress
the native outline and use the theme ring. The demos use a ghost
Button for the translated Close label on 0.11.0.

In Acid at 320 × 375, both controls in the archive example pass all
nine Touch points at both text sizes in Chrome and WebKit. Keep the
target geometry from [RFC 0159](0159-toast-targets-and-focus.md).

## Decision for this version

Use a forced-color outline on both native buttons. Respect the
existing focus token and fall back to the foreground of the popover
surface. Honor both motion preferences. Keep the crate and template
in sync without adding a Button dependency. Preserve class overrides,
the public API, live regions, timer and app-owned focus return.

Keep the translated close buttons in both examples and exercise
the default ToastClose separately. Include the focus styles needed
by a user copying the examples onto the published 0.11.0 release.

## Acceptance

Use Tab to reach Undo and Close, then dismiss with the keyboard.
Check pause while focused, the dismissal reason, focus return on
manual dismissal and outside focus on timeout. Cover both languages,
Touch, narrow layouts, double text, forced colors and all presets.
Check scoped CSS, both installation modes, hydration, strict CSP
and the optimized Pages build. Record actual size changes and results.

## Implementation

The Rust test failed on the missing outline. With the ring token set
to white on a white surface, the isolated CSS test found a white shadow.
The example check failed on Undo in forced colors. It now uses the
keyboard from the opener through the intervening controls and presses
Space on the focused button. Calling `press` on the target directly
could hide an unreachable action.

ToastAction and ToastClose share the same focus and transition rules.
The ring uses `--dxui-focus` when supplied and `--popover-foreground`
otherwise. All six variants use the same popover surface. In forced
colors a 2 px outline replaces the shadow. Explicit ring colors, disabled
buttons and Touch targets keep their behavior. Both the root and the
buttons skip transitions under reduced motion or `data-dxui-motion="off"`.

The demos keep the labelled ghost Button for Close. A rule on the
example container restores outlines in forced colors on 0.11.0. The
Undo example also supplies the focus ring color for that version.

## Cost

`dxui add toast` still writes 10 Rust files including the module
declarations. Only `toast.rs` changes, from 13,627 to 13,593 bytes.
The uncompressed total drops from 144,637 to 144,603 bytes. No extra
crate, script or Button module is required.

| Asset | Before | After |
| --- | ---: | ---: |
| Scoped CSS with only `toast` | 4,611 | 4,737 |
| Broad CSS for the same fixture | 19,279 | 19,291 |
| Optimized site CSS | 47,853 | 47,865 |
| Optimized site CSS, JS and Wasm | 1,829,660 | 1,830,096 |

Sizes are bytes at gzip level 9. The scoped fixture renders a Touch
notification with title, description and both buttons. The site numbers
compare one pair of optimized builds.

## Browser results

Sampling the top edge of Undo against the notification background
in Chromium 149 after theme changes settled, 11 of 33 presets were
below 3:1 before the change and none after. Pastel went from 1.37:1
to 18.10:1. The new minimum was 5.45:1 in Valentine. Text contrast
and axe checks passed in both languages with the notification open.

| Browser | Ordinary | Forced light and dark | Touch targets checked at nine points |
| --- | ---: | ---: | ---: |
| Chromium 149 | 96 | 192 | 144 |
| Chrome 159 | 96 | 192 | 144 |
| WebKit 26.5 | 96 | — | 48 |

These 672 keyboard cases cover both examples, languages, writing
directions, three densities, ordinary and double text, and 320 × 375
and 1366 × 568 viewports. Tab reaches each action with space for its
outline. Shift+Tab goes from Close back to Undo. Space dismisses the
notification and returns focus to its opener.

In the archive example Chrome and WebKit each passed 264 simulated
taps on the four corners of the two Touch targets across 33 presets.
Each tap produced the expected dismissal reason and restored focus.
With only the Toast feature and no example styles, Chromium and WebKit
each passed 264 checks of the two native buttons at 320 × 375 across
the same presets, both directions and text sizes.

For the timer check at 320 × 568 with Touch and double text, leave
the Chinese archive notification open for 1.9 seconds, then focus
Undo and Close for 5.25 seconds each. It remained open through both
stops. After focus moved to Success, Chrome and WebKit each showed
the timeout result after about 3.3 seconds with Success still focused.

## Verification

`cargo test --workspace --all-features` passed all 793 tests. Formatting,
Clippy, `npm run verify`, registry and template parity, generated
fixtures, class merging and fullstack hydration passed. The 62 runtime
fixtures passed with and without strict CSP.

`npm run verify:scoped-css` checked the foreground fallback, a custom
focus token, forced colors and both motion opt-outs. For both
`toast_undo` and `toast_variants`, `npm run verify:example-installs`
passed native and Wasm checks with crate and source installs. Repeating
with `--run` covered both languages on the clipboard and ran the apps
under strict CSP.

The same clipboard content produced eight standalone Web apps with
the published 0.11.0 crate and CLI. Both examples in both languages
and both installation modes passed the keyboard checks in Chromium
and WebKit at 320 × 568 in Touch with double text under strict CSP.
Chromium also checked the forced-color outline in each app.

The optimized Pages build passed `npm run verify:site-pages` and the
PR site check with WebKit search. The 117 routes fit at 320 and 375 px
in both languages. Chromium and WebKit also passed `npm run verify:motion`.

The build reported dx 0.7.12 with Dioxus 0.7.10 and a future
compatibility warning for `block` 0.1.6. No physical touchscreen,
system high contrast setting, native WebView or screen reader
was tested for this change.
