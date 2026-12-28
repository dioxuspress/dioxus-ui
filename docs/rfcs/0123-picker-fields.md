# RFC 0123: Color and number fields

- Baseline `aaea8d39`, Dioxus 0.7.10 and published 0.11.0
- Work tracked in [M268](../../TODOs.md#m268-color-and-number-fields)

## Reproduction

At 320 px in Touch both examples fit with the default font.
Double the root font size in Chrome 159 and WebKit 26.5. The
Color Picker page grows to 524 and 526 px. Limiting the grids
brings the page back to 320 px but the row still needs 241 px
inside 206 px. Only 88 px remain for a 101 or 106 px hex value.

In English, the Number Input reference needs 452 px inside 256 px
because the key names run together. The Chinese page still fits.
In both languages the field hides part of the plus button. Three
88 px controls need 264 px inside 206 px before borders. The
document width check misses this.

Dispatch a composing Enter on `#abc` or a composing ArrowUp on
`2.`. Both browsers consume the key and change the field to
`#AABBCC` or `2.1` before the user accepts the candidate.

## Decisions for this version

1. Keep the native color input, monospaced hex and centered tabular
   numbers on one line. Bound the widths of the trigger and step
   buttons within the row and retain 44 px Touch targets. Let the
   input method own composition keys. Follow the existing explicit
   `lang` convention for the preset group's Chinese name. Keep the
   defaults, callbacks and class overrides in the crate and CLI.
2. Remove redundant side padding in the color example. Pair the
   five existing dots with short local names. Align preview and
   committed values so a short valid edit can be compared before
   Enter. Use the site's existing border, foreground, muted text
   and focus colors. Give each number button its field's name and
   keep the quantity and weight in one readable summary. Separate
   key names in the reference. Keep both examples installable with
   0.11.0 using only their existing features.

Keep the existing commit rules. Changing language by clicking the
toggle blurs a focused input. A valid draft then commits, an invalid
nonempty hex draft survives and an incomplete number reverts to
the current value. No new parser, dependency or JavaScript sizing.

## Acceptance

Check row bounds, complete values, all presets and both steppers
at 320 px with normal and double text in both languages and engines.
Test touch, keyboard bounds, decimal steps, preview versus commit,
invalid edits, composition and language changes. Verify isolated
features, template parity, generated fixtures, SSR, hydration,
strict CSP and the optimized Pages build. Compare clipboard installs
in both modes locally and with 0.11.0. Repeat the width survey.

## Component results

`cargo test -p dioxus-shadcn --no-default-features --features color-picker,number-input --lib -- color_picker::tests number_input::tests`
first failed on the missing Chinese group name. All nine tests
now pass. `npm run verify:controls` first stepped from `2.` to `3`
during composition. The updated test keeps both drafts until
an ordinary key or blur. Both the crate and generated copies pass
in Chromium under strict CSP. Comfortable and Touch now fit all
five field sizes in a 206 px grid at double text size.

Leave the trigger at 44 CSS pixels square in Touch. A trial using
only `aspect-ratio` with automatic height gave a 48 by 65 px native
control in WebKit. Limit each number button to a quarter of the
row with a 44 px Touch floor. Source copies should update both
component files and rebuild Tailwind. The shared density defaults
and feature lists are unchanged.

## Example results

The first site run failed on the Green button outside the preview.
With the grid constrained and its extra padding removed, the native
trigger still missed a corner at 175% in Chrome and 200% in both
engines. The radius was growing to 4 px on a fixed 44 px square.
Keeping it at 2 px preserved all nine test points. Rebuild Tailwind
after refreshing the picker source.

The two labeled samples show the last valid preview and the last
commit. Type `#c36` to preview `#CC3366` alongside `#2563EB`. Enter
or blur applies the color. The readings stack if the available
width falls below 15em. The number example shows the total weight
to one decimal place. It flags an out-of-range quantity or negative
weight before commit. At 200% in Chinese, the first version split
the weight unit across two lines. Both engines kept `（千克）`
together with balanced wrapping.

Use the [site and clipboard checks](../quality-gates.md)
for reproduction. The picker requires only `color-picker` and
the cart requires `number-input` and `label`. The same Chinese
examples copied from optimized Pages ran with the 0.11.0 crate
and published CLI in standalone Web apps under strict CSP.
Published components retain the old widths, composition handling
and English preset group name.

## Measurements

At 320 px, check 16, 20, 24, 28 and 32 px root text with Compact,
Comfortable and Touch. Exercise both pages in English and Chinese
with LTR and RTL. Chrome 159 and WebKit 26.5 each passed 120
combinations, 60 simulated taps and 2,160 target points. Both
pages passed axe and text contrast checks in light and dark themes
in both languages. No physical device, native WebView, Firefox
or screen reader was tested.

In Touch, both pages now fit 320 px at double text size. In the
default density survey, Color Picker fell from 484 px in Chrome
and 486 px in WebKit to 320 px. English Number Input fell from
484 to 320 px. See the [remaining pages](../roadmap.md#recheck-at-double-text-size).
The optimized site's CSS, JS and WASM total 1,653,348 bytes at
gzip level 9, up 3,755 bytes including the examples and reference
text. The figure measures the entire documentation site.
