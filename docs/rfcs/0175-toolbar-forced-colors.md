# RFC 0175: Toolbar in forced colors

- Baseline `58c479a6`, Dioxus 0.7.10
- Work in [M320](../../TODOs.md#m320-toolbar-in-forced-colors)

## Evidence

In Chromium 149 with forced colors active, press Right on Grid
in the Toolbar demo. Snap receives focus but its computed outline
style and shadow are both `none`. Grid stays pressed. Its white
background blends into the toolbar and neither toggle has a mark.
The same check on [Toggle Group](0173-forced-colors-choice-controls.md)
gives a 2 px outline on Center and a 2 px line on Left.

## Decision for this version

Keep the ordinary ring and let the system show the focus outline
on both kinds of button. Use the existing short `::before` line
for each pressed toggle in forced colors. Keep `::after` available
for the Touch target. The pressed state already reaches the class
helper, so no new prop, script or dependency is needed. Preserve
the single Tab stop, keyboard behavior and class overrides.

## Acceptance

Fail the SSR and keyboard checks on the current button classes.
Move between an action and the toggles, press both, release one
and check where the line and focus remain. Compare both languages
at narrow and wide widths, ordinary and forced colors, all three
densities and larger text. Check the CLI template, strict CSP,
both installation modes, the workspace and the built site.

## Keeping adjacent controls distinct

The first SSR test found zero out of four buttons with an outline
that survives forced colors. The browser test focused Snap but
read `none` for its outline style. Restoring the outline fixed
both checks. A screenshot still showed a gap down its left edge.
The focused button had a 2 px outline and a 2 px offset. Grid
was just 2 px away and its pressed background covered that edge.

Raising Snap above Grid made the outline overlap the neighboring
control. A zero offset fit the outline into the available space.
The additional offset check failed on the first correction.
Apply zero offset only to keyboard focus in forced colors.

## Checks and cost

On optimized Pages, Chromium 149 and Chrome 159 each passed 48
combinations of two languages, 320 and 1366 px widths, three
densities, 100% and 200% text and normal or forced colors.
Each run pressed both toggles, moved to Fit and released Snap
while Grid remained marked. Each browser checked 80 Touch targets
and 12 substitutions of a 16 px icon for a text label. WebKit
26.5 passed the 24 ordinary color cases and 40 Touch checks.
Both languages passed contrast and axe checks on all 33 presets.
These were browser tests. Native high contrast settings, WebViews
and screen readers were not tested.

The English and Chinese clipboard checks and the standalone
workbench passed under strict CSP in both installation modes.
In a separate SSR app using only `toolbar`, compare a Touch
toolbar with two toggles and an action under `dxui init --crate`
and `dxui init --crate --scoped`. Using the [CSS comparison](../../scripts/scoped-css-verify.mjs)
method, minified CSS went from 18,702 to 4,383 bytes at gzip
level 9. Both scans kept the 44 px buttons, pressed mark and
focus outline. `dxui doctor` passed on the scoped app.

Across M319 and M320, the optimized site's JS, Wasm and CSS
went from 1,823,246 to 1,823,329 bytes at gzip level 9. CSS
grew by 14 bytes. The build still reports dx 0.7.12 and
Dioxus 0.7.10.

The workspace passed 775 tests, Clippy, template parity,
`npm run verify`, generated fixtures, controls in both install
modes, hydration and 62 strict CSP fixtures. The Pages build
passed the static checks for all 117 routes and the 404 page.
