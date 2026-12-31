# RFC 0181: Input Group focus

- Baseline `72519f3c`, Dioxus 0.7.10
- Work in [M326](../../TODOs.md#m326-input-group-focus)

## Evidence

In Chromium 149 on the optimized Input Group page, focus Search
components and press Tab. The group clips three sides of the
Clear button's shadow. With forced colors, both shadows disappear.
Neither the group nor the button has an outline. The caret is
the only indication of focus and disappears on Tab.

At 320 px and 200% text the Website field has 70 px left after
the prefix. Padding consumes 48 px of it. In right-to-left layout
both addon separators move to the outside edge and the browser
displays the slashes before the protocol name.

In a standalone SSR app with only `input-group` enabled, the
default addon and action are just 20 px tall beside a 44 px
input. The site grid hides this because it sizes the row.

## Decision for this version

Keep the group's ring and its invalid state. Give it a visible
outline in forced colors and draw the focused action's outline
inside the button in both palettes. Stretch the addon and button
to the row height by default. Use logical borders for Start and End.
Keep the protocol in reading order and limit padding in the
example so a small field can still display several characters.

The native button already takes focus, clears the value and
returns focus to the input. Keep that event handling in the app.
Use static utilities and the existing density context in the
component and CLI template. No new features, dependencies or
event handlers are needed.

The baseline also keeps 150 ms color transitions on the group
and action when reduced motion or `data-dxui-motion="off"` is set.
The new outline color would take part in this transition. Honor
the same two opt-outs as Input and check them in both installs.

## Focus contrast

The first inset outline used `--ring`, matching the group's
original ring. After settling transitions, 11 of 33 presets fell
below 3:1 against the field, including Pastel at 1.37:1. The
muted button text stayed above 4.5:1. Use Button's `--dxui-focus`
token with the surface foreground as the fallback for both focus
indicators. Keep the destructive ring for invalid fields and
let callers override the ring or outline separately.

## Touch corners

On Acid, the 52 × 44 px Chinese Clear button misses two of
nine points in the central 44 px square in Chromium. A 44 px
icon button still misses a corner with a 6 px group radius.
At 4 px all points hit in both directions. Cap the radius at
4 px in Touch only, following Pagination. Keep a smaller theme
radius and an explicit app radius. No extra padding is needed.

## Acceptance

Reproduce the failures with class and browser tests first. Check
Tab, Enter, focus return, re-enabling Clear and error descriptions
with both languages, directions, enlarged text and all densities.
Compare broad and scoped Tailwind scans and both installation modes.
Check SSR, hydration, strict CSP and the optimized site. Record
cost and platform limits here.

## Checks and cost

The baseline failed the Rust focus and separator checks, the
keyboard outline check and the scoped SSR height test. The
additional motion, color override and Touch tests each failed
before their respective changes. Setting the test theme's
`--radius` to 1 rem reproduced both corner misses. Setting
only `--radius-md` missed the bug because the original utility
calculates its radius directly from `--radius`.

`npm run verify:scoped-css` compares the same SSR markup with
both scans. The 44 px input, addon and action now have equal
heights. Setting `--ring` to white and `--foreground` to navy
leaves both indicators navy. Setting `--dxui-focus` to green
changes both. With only `input-group` enabled, minified CSS at
gzip level 9 is 4,481 bytes scoped and 18,837 bytes broad.
The separate three-row fixture with invalid, custom and Touch
cases went from 4,266 to 4,499 bytes scoped.

When migrating custom classes, use `border-e` on Start and
`border-s` on End. To override the button's keyboard indicator,
use `focus-visible:outline-*` in place of the old ring utilities.
Existing 0.11.0 copies need the updated `input_group.rs` and a
Tailwind rebuild.

| Browser | Ordinary | Forced light and dark | Touch targets checked at nine points |
| --- | ---: | ---: | ---: |
| Chromium 149 | 48 | 96 | 240 |
| Chrome 159 | 48 | 96 | 240 |
| WebKit 26.5 | 48 | — | 80 |

All 336 cases covered both languages, text directions, 320 and
1366 px viewports, 100% and 200% text and the three densities.
They exercised validation, keyboard focus, clearing, focus return
and typing again. At 320 px and 200% text, Chromium's Website
field now has 85 px for editing, up from 22 px. Chrome, with
less space available, had 69 px. In 12 Chromium screenshots the
group outline remained visible at all four edges. Only the
focused button showed the second outline. At 320 px, Chrome and
WebKit also passed 132 taps on the Chinese Clear button across
both directions and all presets, each with a nine-point check.

Chromium passed the contrast and axe checks in both languages
with all 33 presets. We sampled the focused button's outline
against its background, then hovered over it and sampled again.
The lowest ratios were 5.45:1 and 4.94:1 respectively, both on
Valentine. Tests wait for theme transitions to settle before
measuring contrast.

`npm run verify:example-installs -- --run input_group_addons`
and the same command with `--copy` passed the bilingual clipboard,
keyboard and motion checks under strict CSP. The optimized site
grew from 1,825,429 to 1,826,769 bytes across JS, Wasm and CSS
at gzip level 9, including 30 additional CSS bytes. The build
still reports dx 0.7.12 with Dioxus 0.7.10. The browser tests use
emulated forced colors and touch. Native high contrast settings,
screen readers and native WebViews remain untested.

All 780 workspace tests, Clippy, registry and template parity,
`npm run verify`, generated fixtures and hydration passed. All
62 runtime fixtures passed with and without strict CSP. The
optimized Pages build passed 117 static routes and the 404 check.
The PR site run with WebKit search passed, including English
and Chinese layouts at 320 and 375 px.
