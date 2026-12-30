# RFC 0177: Native fields in forced colors

- Baseline `629f27e0`, Dioxus 0.7.10
- Work in [M322](../../TODOs.md#m322-native-fields-in-forced-colors)

## Evidence

In Chromium 149 emulate forced colors on the optimized site and
focus the first enabled Input, Textarea, Native Select and File Input
in their example previews. Each matches `:focus-visible`. The browser
removes the shadow and each field sets its outline to `none`. Only
the color of the 1 px border changes. Switch keeps a solid outline
in the same browser and palette.

## Decision for this version

Use Switch's `focus-visible:outline-hidden` on Input, Textarea and File Input.
The transparent outline lets the system show keyboard focus when
it suppresses shadows. Keep the normal theme ring, invalid state,
native events, density rules and app classes. Use a visible theme
outline on Native Select as described below. No script is needed.

Input, Textarea and Native Select each maintain two copies of the
same default focus and invalid styles. Use their existing sized
helpers for every size, including the public default helpers. This
changes the order of the default classes. Keep user overrides last.
File Input already has one class path. Update the four independent
copy templates with the crate so installing one field still works.

## Acceptance

Fail the Rust and browser checks on the old classes first. Check
the keyboard outline in light and dark forced colors, including
invalid fields, Soft and Ghost. Compare normal rings, sizes, Touch
targets, large text, user overrides and English and Chinese previews.
Verify isolated installs in both modes, scoped CSS, workspace checks,
hydration, strict CSP and the optimized site.

## WebKit and the native picker

In WebKit 26.5 at 320 px choose Compact, then use Option+Tab from
the preview panel to focus the time zone. Both the baseline and the
first change matched `:focus-visible` and set the Tailwind ring color.
The browser computed `box-shadow: none` on this native select. Its
focused and unfocused screenshots looked identical. File Input in
the same browser retained its shadow. A 2 px solid theme outline
made the picker focus visible while retaining the system arrows.

Use an outline for Native Select in every engine. Keep the same
theme and error colors and add a 2 px gap only in forced colors.
This avoids a browser detection rule or changing native appearance.
For app overrides use `focus-visible:outline-…` instead of the
corresponding ring utility. Test the ordinary outline in WebKit as
well as the forced outline in Chromium.

## Checks and cost

Four Rust assertions and four Tab checks failed on the baseline.
On the optimized build Chromium 149 and Chrome 159 each passed 360
cases across five previews, two languages, 320 and 1366 px widths,
three densities, 100% and 200% text and three palettes (normal,
forced light and forced dark). WebKit 26.5 passed the 120 normal
cases. Together they checked 560 Touch targets. For the transparent
picker in the drop area the visible focus cue belongs to the label.

In Chromium at 320 px, Tab to the default and invalid inputs, message,
time zone and document picker. For each forced palette sample the
midpoint of each side 3 px and 7 px outside the field. All 40 pairs
matched on the baseline. On the final build each pair differed by
204 in at least one RGB channel. In normal colors 48 comparisons
across eight examples kept the same focus colors, borders, padding
and dimensions. The four pages passed text contrast and axe checks
on all 33 themes in English and Chinese. These checks used browser
emulation. Native high contrast settings, WebViews and screen readers
remain untested.

The [scoped CSS check](../../scripts/scoped-css-verify.mjs) previously
compared every normal shadow with Input's. It now checks that Native
Select's solid 2 px outline matches that ring color. Temporary CSS
overrides that made it transparent, magenta, absent or 1 px wide
each failed the check. The 33-element form passed both scans.

With default features off, render three Touch controls per SSR app
including an invalid field and a width override. Compare the output
of `dxui init --crate` and `dxui init --crate --scoped` using the same
minification and gzip level 9. Native Select also sets
`focus-visible:outline-primary` on the third field. All four apps
passed `dxui doctor` and kept the same sizes and focus indicators.
Each feature passed Clippy and a Wasm check on its own with default
features off. `cargo tree --edges normal` showed no dependency on
`dioxus-shadcn-primitives` in any of the four builds.

| Feature | Full scan (bytes) | Scoped (bytes) |
| --- | ---: | ---: |
| `input` | 18,746 | 4,331 |
| `textarea` | 18,746 | 4,299 |
| `native-select` | 18,755 | 4,087 |
| `file-input` | 18,746 | 4,315 |

The four templates shrank from 23,691 to 21,666 bytes combined.
Optimized site JS, Wasm and CSS together went from 1,823,646 to
1,824,643 bytes at gzip level 9. CSS grew by 27 bytes. The build
reported the existing dx 0.7.12 and Dioxus 0.7.10 mismatch.

`cargo test -p dioxus-shadcn --no-default-features --features input,textarea,native-select,file-input`
passed 15 tests. The workspace passed 776 tests, Clippy, template
parity, class merging, `npm run verify` and the generated fixture
on native and Wasm. Fullstack hydration and all 62 strict CSP
fixtures passed. The optimized site passed the 117-route and 404
checks and `verify:site` with `--pr --webkit-search`. Both install
modes built eight isolated examples. The four primary examples ran
with the keyboard checks and bilingual clipboard recipes under
strict CSP.
