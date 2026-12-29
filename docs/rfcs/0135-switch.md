# RFC 0135: Switch visibility and narrow layouts

- Baseline `ef33de3d`, Dioxus 0.7.10 and published 0.11.0
- Work tracked in [M280](../../TODOs.md#m280-switch)

## Evidence and decisions

The [baseline](../roadmap.md#m280-baseline) shows a missing
thumb and keyboard outline in forced colors. At 320 px with double
text, both languages overflow the settings preview. Wrapping alone
breaks two words in the first Touch label. A single column leaves
enough room for both words.

Use the system button text color for the thumb in forced colors.
Keep the browser's color adjustments and the keyboard outline used by
Button. Use one set of track and thumb rules for all three sizes in
the crate and the source template. Preserve the four public helpers,
caller overrides, raised appearance and motion options.
Check the generated CSS with checked, unchecked and disabled controls
in light and dark palettes. Test the three sizes in both directions
and measure the delivery cost of using one live Switch.

## Additional findings

Run the existing `lowContrastText` Switch check on the plain example.
In light, dark and all 33 presets the off thumb falls below 3 to 1.
Eleven presets also miss that threshold when on. The raised settings
already pass. Substituting `muted-foreground` for the default off
track and `primary-foreground` for the on thumb clears all 35 cases.
Use these as fallbacks and include the plain controls in the same gate.

At double text Chrome and WebKit measure a 2 px inset when off and
6 px when on. The vertical inset is 4 px. Scale the transparent border
with the track and check both edges at default and double text.

## Examples and verification

Choose the row layout from the example width and text size. Stack each
switch with its own label where space is tight. Reserve room for the
44 px Touch target and keep the settings descriptions, required badge
and optional count. Keep all text readable at double size without
hiding overflow. Check word breaks, focus, Space, Enter, label clicks
and state across language changes. Compare the installed crate and
copy examples, including 0.11.0, scoped CSS and strict CSP. Repeat
the 102-page survey and optimized Pages checks.

## Component results

Run `cargo test -p dioxus-shadcn --no-default-features --features switch --lib switch::tests`.
Three tests failed on the baseline. The initial border with a
`length:` hint also stayed in the output with a `border-0` override.
The literal `border-[0.125rem]` merges correctly. All five tests
pass, and both default helpers now give the same strings as the
medium size. The checked state selects the thumb fill directly so
the system fill works without a specificity override.

`npm run verify:visual` first failed on the double text inset. Both
directions now pass for all sizes and densities. Both settings panels
pass the 35 palette checks and show a distinct thumb in Chromium
forced colors. The negative control sets the thumb to the track
color and reports a ratio of 1 to 1. `npm run verify:motion` passed
in Chromium and WebKit with reduced, interrupted and disabled motion.

In the visual inspector, compare all nine switches with both surfaces,
two directions and two text sizes. Chrome 159 and WebKit 26.5 each
measured equal horizontal and vertical insets in all 72 cases. At
double text both insets are 4 px. In Chrome with forced colors the
13 switches on the page showed distinct fills on light and dark
canvases, including a disabled first switch. Re-enable it before
testing Tab in the next palette.

## Delivery measurements

Use the [M279 toolchain](0134-separator.md#first-use-and-incremental-cost)
with a signal for Wi-Fi. Compare a button and span using the same
role, attributes, click behavior and utility classes with a controlled
`Switch`. Sum JavaScript and Wasm at gzip level 9. Link each app twice.

| Rendered | Styled crate features | Bytes |
| --- | --- | ---: |
| Native control | No dependency | 179,333 |
| Native control | switch | 179,332 |
| Switch | switch | 212,433 |
| Switch | All 102 | 212,329 |
| Copied Switch | No dependency | 211,604 |
| Button and native control | button | 213,450 |
| Button and Switch | button, switch | 215,082 |

Each pair agreed. The first two builds have identical JavaScript
and equal raw Wasm sizes, with different bytes. Only the four builds
rendering Switch contained `switch.rs` and the large RTL translation.
Enabling the other features gave no size increase in this fixture.
The first rendered Switch added 33,100 bytes including shared code.
With Button present the increment was 1,632 bytes. The CLI copied
123,269 bytes of Rust including 4,838 for the switch and 104,355 for
the shared class table. These measurements exclude CSS.

## Touch behavior

On WebKit 26.5 choose Touch and set the viewport to 320 by 760.
Scroll the disabled Airplane mode button to the center. Tap 21 px
above its center. Both pointer events went to Airplane mode, as did
`elementFromPoint`. WebKit then dispatched a click 4 px up and to
the left, turning on Focus mode. The same test failed on the previous
layout at 320 by 568. Chromium left Focus mode off.

With 32 px rows, try gaps of 12, 16, 20, 24, 28 and 32 px. The
first three gaps redirected two of the nine taps. None of the last
three did. The example keeps the 12 px grid gap and gives the managed
row 12 px of top padding and a one pixel divider at default text size.
The extra space separates that setting from the three editable ones.
The site check now taps the upper edge in WebKit with `--webkit-search`.

## Example layout

Use identical tracks and label alignment across densities. Center
each track in a 3.25 rem column. Below 12 em the label spans the
full row. Below 14 em the settings list places the switch between
its title and supporting text. Check `aria-describedby` on the
required item and press Space and Enter after changing languages.
The count excludes the required channel.

At 320 px, the first pass left the last character and punctuation
of 通知 and 汇总 on separate lines. Shorter text keeps all four
Chinese descriptions on one line at normal size. Balance the lines
when they need to wrap. The badge now scales with the text. At
double size the Chinese settings preview is 1,097 px tall, down
from 1,962 px in the original Touch layout.

## Browser checks

Test 23 widths from 320 to 1,440 px, five root font sizes from
100% to 200%, all three densities, both directions and both
languages. Chrome 159 and WebKit 26.5 passed 1,380 layouts each.
The English words Compact and notifications stayed intact, labels
did not overlap tracks and each Touch area fit in its preview.
At double text, add 0.12 em letter spacing, 0.16 em word spacing
and 1.5 line height. Both previews still fit in 206 px.

At 320 px in Touch, tap nine points per switch including the two
disabled switches. Compare all eight states after each tap. Both
browsers passed 576 taps each across two text sizes, two directions
and two languages. In Chromium both languages passed axe and contrast
checks in 33 presets and at double text in light and dark. Touch
and forced colors were simulated. Physical devices, native WebViews,
Firefox and screen readers remain untested.

The optimized CSS, JavaScript and Wasm total 1,690,052 bytes at
gzip level 9, up 1,431 bytes from M279. In the 102-page survey the
English Switch page went from 388 to 320 px. All other document
widths stayed the same. The Chinese settings preview went from
240–241 to 206 px.

## Install checks

Run `npm run verify:example-installs -- --run switch_basic switch_settings`
and repeat with `--copy`. The two modes compare the clipboard entries
in both languages and run the Chinese apps under strict CSP.

Repeat in eight standalone Web apps using the published 0.11.0 CLI
and crate, both install modes and both languages. In Chromium, check
the keyboard outline and thumb in forced colors before activating
Wi-Fi or clicking Release notes. In WebKit, tap nine points on all
four switches per app at 320 px and both text sizes. All eight apps
passed under strict CSP, including 576 WebKit taps. The examples
supply the outline and forced thumb color for 0.11.0. Existing
installs need the updated component and CSS for the new default
colors, scalable inset, motion settings and RTL travel.

Compare CSS generated by the local CLI from the Chinese Touch recipes.
The sizes example uses Switch and Label. Settings also uses Badge.
The table gives bytes at gzip level 9.

| Example | Broad crate scan | Scoped crate scan | Copy |
| --- | ---: | ---: | ---: |
| Sizes | 18,934 | 4,716 | 4,643 |
| Settings | 18,954 | 5,435 | 5,356 |

In Chromium the geometry and sampled styles of 17 and 25 elements
matched at 700 px with normal text and 206 px with double text,
in both directions with forced colors on and off. Removing
`switch.rs` from the scoped scan reduced the first track's width
to zero in both examples. The two scoped and two copied projects
passed `dxui doctor` with the normal scan restored.
