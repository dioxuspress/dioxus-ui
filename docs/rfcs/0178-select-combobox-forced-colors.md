# RFC 0178: Select and Combobox in forced colors

- Baseline `b9f07181`, Dioxus 0.7.10
- Work in [M323](../../TODOs.md#m323-select-and-combobox-in-forced-colors)

## Evidence

On the optimized site in Chromium 149, enable forced colors and
press Arrow Down twice on each closed control. Focus stays on the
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
