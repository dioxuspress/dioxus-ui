# RFC 0093: Raised Fields and a Local Theme Preview

- Status: Implemented on the development branch in M237
- Created: 2026-12-27
- Baseline: `5150886b`, Dioxus 0.7.10 and published CLI 0.11.0
- Work: [M237](../../TODOs.md#m237-raised-fields-and-theme-preview)

## What breaks today

On the [raised surface](0089-control-behavior-and-visual-design.md), a
Compact Input uses a 32 px height and 10 px corners. The same row still
gives NativeSelect, SelectTrigger and ComboboxTrigger `h-10 rounded-md`.
Textarea still uses the old border and focus colors. A form should not
need a second set of utilities just to line up these controls.

The theme guide lists all 33 palettes. Trying one from the header changes
and persists the entire docs site. A developer comparing presets needs a
way to keep the surrounding page stable, try real controls and take the
same settings into a project.

## Component contract

Extend the existing opt-in tokens in the four styled modules and their
source copies. Preserve invalid colors, transparent variants, user classes,
native selection, listbox behavior and older stylesheets. Reduce color
transitions with system or scoped motion preferences. Use existing height
and inset variables for medium single-line fields, including ComboboxInput.
Leave list items and multiline editing space independent. Keep Touch
floors, explicit sizes, feature boundaries and the cost of a Button-only
scan under test. No new props, JavaScript, dependencies or palette data.

## Try a theme in place

```text
Theming
Preset       Density       Corners       Finish       Reset
[Swatches and name      Editable project form & primary action]
Use in a project
Tokens and palette reference
```

Use the guide's sans typography, left alignment and monospace for code.
Start with Nord, using its paper, ink, primary and muted tokens on the
example. Keep the surrounding guide's palette. A swatch alone cannot
demonstrate control height, focus or typed content. Show one live project
form in a contrasting preview area. Stack at narrow widths. Keep all 33
names and commands discoverable below it.

Select only from the generated preset list. Scope palette, density,
finish and corner changes to the form. Keep the same form mounted during
adjustments and reset appearance without discarding edits. Keep the
preview local to this route. Use the existing bilingual copy controls.
Separate the preset command from the Rust wrapper. State which options
need the matching development components and stylesheet. Use the same
values to render and export. Do not interpolate user text into code.

## Acceptance

1. Measure broad, scoped and legacy CSS against real SSR markup with
   `npm run verify:scoped-css`. Confirm the old controls fail raised
   dimensions while Input passes. Check disabled, focus, invalid, app
   overrides, motion preferences, RTL and narrow layouts as applicable.
2. In `npm run verify:site -- --navigation` check all 33 previews against
   the palette reference and verify draft, reset, local scope, keyboard
   and compact, comfortable and touch layout in English and Chinese.
3. Verify both clipboard payloads, including a non-default configuration.
   Run the copied command and compile the wrapper against actual components.
   Verify the optimized Pages build under strict CSP, narrow layouts,
   contrast and accessibility checks. Record local results and limitations.

Keep motion components on the separate [RFC 0090](0090-motion-and-lifecycle.md)
track. The form requires no new animation lifecycle or runtime.

## Field results

On a 320 px RTL page, the SSR check measured Input, NativeSelect,
SelectTrigger, ComboboxTrigger and ComboboxInput at 32, 40, 40, 40 and
40 px in raised Compact before M237.1. All five now measure 32 px.
Comfortable and Touch stay at 40 and 44 px. The Compact Textarea keeps
96 px. The disabled select with app overrides keeps a square corner,
48 px height and no vertical padding. The keyboard test compares the
focus rings, including the distinct invalid color. An older stylesheet
without the optional block produces the original dimensions.

`npm run verify:scoped-css` measured 5,327 gzip bytes for the field
fixture and 16,202 for the broad scan. The scoped Button fixture stayed
at 4,969 bytes before and after. Keep the field utilities in selected
modules because every scoped project scans `density.rs`.

The field-only build also surfaced an unused `Layer::is_top` method.
Only modal components consult it. Conditional compilation now matches
those four callers. Check the non-modal case with
`cargo clippy -p dioxus-shadcn --no-default-features --features input,textarea,native-select,select,combobox -- -D warnings`.

## Review of the theme preview

In the M236 Chinese guide at 1366 px wide, the swatches started at
y = 1276. M237.2 puts an editable form above the token reference.
Selecting a palette name returns keyboard focus to the preset menu.
Only the preview sets the palette, finish and overrides. The draft lives
in the form until navigation. Local WebKit touch checks at 320, 375,
768 and 1366 px exposed two details to address before exporting.

- The small Textarea measured 64 px at Comfortable but 46 px at Touch.
  The shared 44 px minimum replaces the larger size minimum during class
  merging. Keep its width floor and let all three multiline sizes keep
  their own minimum at every density. Explicit app classes still win.
- WebKit computed a 5 px radius on the native select despite a 14 px
  setting. Disabling native appearance restored the radius but removed
  the picker indicator. Keep platform rendering and disclose the limit.
  Revisit when a native select with `appearance: auto` passes the same
  14 px computed-radius probe as the neighboring Input on WebKit.

After the height fix Chromium and WebKit both computed 64, 96 and
128 px across all three densities and both finishes. An explicit
`min-h-11` measured 44 px. The live WebKit preview stayed at 64 px
when switching to Touch. The scoped field fixture still costs 5,327
gzip bytes. Using extra utilities only in the Rust test had increased
that figure by 13 bytes because Tailwind scans the test module too.

## Export and adoption

In the optimized Chinese guide at 1366 px, the preview begins at
y = 185 and the first input at y = 337. At 375 px they begin at 439
and 583. Both controls and form are in the article. The header keeps
the site theme even when a reference swatch opens a different preset.

The exported `ProjectTheme` uses the provider from the selected install
mode. A 14 px control corner sets a 28 px card radius on raised surfaces.
The standard finish sets `--radius` to 16 px to account for the medium
utility's 2 px subtraction. Auto omits the inline style. An explicit
density overrides an outer provider. The export contains no form data.

For each row below, run both an isolated crate consumer and a source
copy. Use a Web app with Input, NativeSelect and a small Textarea. Save
the clipboard component unchanged to `src/theme.rs`, wrap those controls,
run the copied command and rebuild Tailwind. All four local builds
rendered under strict CSP. At 375 px in Chromium the heights, corners,
background, text and border colors matched the preview. Typing in both
fields and changing the selection worked.

| Components and CLI | Settings | Input and select | Textarea |
| --- | --- | --- | --- |
| 0.11.0 | Dracula, standard, Compact, 14 px | 40 px | 64 px |
| Development branch | Acid, raised, Compact, 14 px | 32 px | 64 px |

The development crate test used `dxui init --crate --scoped` on a
fresh project. First running plain `dxui init` generated an unmarked
directory scan, which scoped mode refused to replace. Follow the
[scoped scan migration](../../crates/README.md#scoped-scanning) for
existing projects. The 0.11.0 tests used plain `dxui init`.

Using the [M236 asset count](0092-site-showcase.md#local-results), the
three active files in the optimized local build total 1,474,833 gzip
bytes, up 14,607 bytes (1.00%). The WASM accounts for 1,411,885 bytes,
JavaScript 23,457 and CSS 39,491. This is the cost of the documentation
site. See [field results](#field-results) for consumer CSS.
