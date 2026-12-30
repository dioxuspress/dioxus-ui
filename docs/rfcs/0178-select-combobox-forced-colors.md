# RFC 0178: Select and Combobox in forced colors

- Baseline `b9f07181`, Dioxus 0.7.10
- Work in [M323](../../TODOs.md#m323-select-and-combobox-in-forced-colors)

## Evidence

On the optimized site in Chromium 149, enable forced colors and
press Arrow Down on each closed control. Once the panel is in
place, press Arrow Down again. Focus stays on the
control and `aria-activedescendant` points at the right option.
All four controls lose their shadows and have no outline. The
highlight and the selected check are both white on a white panel.

| Example | Selected | Highlighted |
| --- | --- | --- |
| Fruit | Banana | Grape, skipping disabled Cherry |
| Languages | Rust | Go |
| Search | None | Dioxus |
| Models | Gemini 2.5 Pro | DeepSeek R1 |

In normal colors the search example specifies `focus-visible:ring-ring`.
In a separate app with only `combobox` enabled, Tab to an unstyled
`ComboboxInput`. Both full and scoped scans produce a transparent
2 px shadow and no outline. The raised surface supplies a focus
color, which masked this gap in the existing scoped CSS test.

## Decision for this version

Keep the existing focus owner, highlight attribute and selection
state. Use the native fields' keyboard outline on the triggers and
input. Fall back to the theme ring on the plain input. In forced
colors draw the highlight inside the row so the scroll area cannot
clip it. Paint the check mask with a system text color. Both cues
must coexist when the highlighted option is also selected.

Keep these utilities in the two component modules and their source
templates. The shared choice and listbox code also ships with
unrelated components. Moving the styles there would pull them into
other scoped scans. No new runtime code or dependencies are needed.

## Acceptance

First fail the class, scoped CSS and keyboard checks on the baseline.
Verify the four pairs above, Escape without committing, filtering,
multi-selection, custom classes and invalid triggers. Test ordinary
themes and both forced palettes, including Touch, large text and
English and Chinese examples. Check isolated installs in each mode,
workspace tests, strict CSP, hydration and the optimized site.

## Checks and cost

Five Rust checks failed on the baseline, as did the four keyboard
paths and the plain input comparison in `verify:scoped-css`. The
updated controls passed all 31 focused Rust tests. The site and
isolated example checks now verify the outline on the focus owner,
the outlined option's ID and value, the check mask and color on the
selected option and dismissal without changing the value.

Chromium 149 and Chrome 159 each passed 288 cases across the four
examples, English and Chinese, 320 and 1366 px, all three densities,
100% and 200% text and normal, forced light and forced dark palettes.
WebKit 26.5 passed the 96 normal cases. All 448 Touch targets passed
nine hit tests each. On both pages in both languages the open fruit
and framework lists passed contrast and axe checks for all 33 themes.
After pressing Enter, 16 additional checks across both languages
and forced palettes confirmed the outline and check can occupy the
same row, including a second selection in the language picker.

In Chromium, sample the focus outline 3 px outside the control,
the active outline 1 px inside the row and the 16 px check mask.
Across 96 captures in both forced palettes, including 88 switches
from normal colors, the two outlines differed from adjacent pixels
by 204 and 255 in at least one RGB channel. Each selected check
had 35 pixels differing by over 100 from its background. These
checks use emulation. Native high contrast settings, WebViews and
screen readers remain untested.

With default features off, render an open list and two additional
controls per SSR app, including an invalid trigger and a custom
width and ring color. Both scans passed `dxui doctor` and showed
the same focus colors, row outlines and checks. The sizes below
use minified CSS at gzip level 9.

| Feature | Full scan (bytes) | Scoped (bytes) | Previous scoped (bytes) |
| --- | ---: | ---: | ---: |
| `select` | 18,779 | 5,266 | 5,161 |
| `combobox` | 18,779 | 5,360 | 5,254 |

The optimized site's JS, Wasm and CSS together went from 1,824,643
to 1,825,034 bytes at gzip level 9. CSS grew by 47 bytes. The
build reported the existing dx 0.7.12 and Dioxus 0.7.10 mismatch.
All 776 workspace tests, Clippy, template parity, class merging,
`npm run verify`, generated fixtures, hydration and 62 strict CSP
fixtures passed.
Select and Combobox each passed Clippy and Wasm checks on their
own. Both install modes built all four isolated examples and ran
their bilingual clipboard recipes under strict CSP. The optimized
site passed the 117 static route and 404 checks.

The first site run sent the second arrow before Select had marked
the initial value. The style test now checks both states in order.
The [M324 reproduction](../roadmap.md#next-candidate-for-m324)
covers actual keys between opening and the first placement.
