# RFC 0103: Bilingual Button Examples

- Baseline: `511c51fe`, Dioxus 0.7.10 and the 0.11.0 Web recipes
- Work: [M248](../../TODOs.md#m248-bilingual-button)

## Findings

At 320 px in Touch, open `/components/button?lang=zh`. Activate Add
item, Download and Save changes. Chrome and WebKit both show “Add item
pressed 1 times.” Neither browser starts a download. Saving continues
until Reset. Switching languages keeps the values but leaves the labels
in English. The eight variants and four text sizes have no handlers.

The nine points of the 44 px hit grid reached each of the 19 enabled
controls in both engines with the default theme. Keep the existing
Button sizing and loading API in this version. Recheck with the new
labels in `npm run verify:site -- --navigation`.

## Design

1. Let readers activate each variant and size to see its Rust enum
   value below the sample. Keep the buttons in a wrapping row with the
   same type and theme tokens as the component. Use monospace for code
   and localized text for the count. Only the three icon actions add
   items. Preserve the disabled example. Keep the values across EN and
   ZH and derive the labels from the current language.
2. Use a single local project with a task count in the icon example.
   New project starts an empty draft. The full-width action adds one
   task. Download exports the current draft as text through a native
   link styled with `button_class`. Save changes demonstrates a finite
   Web delay and records the draft in memory. Lock edits during the
   delay and show when more edits need saving. Limit the Web timer
   dependency to this recipe, as in Countdown. No server or persistent
   storage is involved.

## Acceptance

Exercise keyboard and Touch at 320 px, both languages, live feedback,
disabled and busy states, reduced motion and the downloaded bytes.
Check the optimized site, theme layouts, contrast and gzip size. Run
the clipboard recipes as individual Web apps under strict CSP using
the crate and CLI copies. Repeat against published 0.11.0. Keep the
Button feature and generated template independent of the examples.

At `f22cac61` the first two demos fit at 320, 375 and 640 px with
100%, 125%, 150% and 200% root font sizes in all three densities.
At 320 px and 200%, the unchanged icon grid takes 237 px in a 206 px
preview. At 150%, the full-width label overflows its height. Include
both conditions in the icon layout check.

## Results

The first pass still let the Download link grow to 212.6 px after
client navigation at 200% root font size. With `0.08em` letter spacing
on the preview, a fresh page reproduced the overflow at 222 px.
The two icon actions now have a maximum width of 100% and use a
smaller gap. The regression checks the container and each control.
All nine tested font settings fit within 206 px in Chromium.

Chrome and WebKit each passed 216 layout checks across the three
examples, three widths, three densities, four font sizes and both
languages. Each engine also passed 162 simulated taps on the three
plus buttons. The busy indicator stops spinning for reduced motion or
`data-dxui-motion="off"`. A second save after another edit worked
in both engines. Navigating to Badge during a save and returning
started an empty draft. The next project saved without errors.
File content follows the current language.

The optimized site passed 216 Touch layouts across 36 theme options
and both languages, plus 24 light and dark contrast and accessibility
checks in initial, selected, saved and new project states. The
[roadmap survey](../roadmap.md#bilingual-overlay-examples) went from
101 to 98 previews with unchanged Latin control text. Only the three
Button previews left the list. Sample data and identifiers still count.

Both [installation checks](../quality-gates.md) passed for all three
examples. The [published version check](0095-bilingual-overlay-examples.md#published-version-check)
also ran six Web apps under strict CSP with 0.11.0. The crate manifests
enable only `button`. Only the icon example declares `gloo-timers`
for WASM. Neither the component nor the CLI template changed.
Physical devices and native WebViews were not tested.

At gzip level 9, the optimized WASM, JS and CSS total went from
1,553,763 to 1,561,452 bytes (+7,689 bytes, 0.49%). The difference
is in WASM. The site CSS stayed at 39,977 bytes and the scoped Button
stylesheet stayed at 4,969 bytes.
