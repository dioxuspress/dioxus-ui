# RFC 0135: Switch visibility and narrow layouts

- Baseline `ef33de3d`, Dioxus 0.7.10 and published 0.11.0
- Work tracked in [M280](../../TODOs.md#m280-switch)

## Evidence and decisions

The [baseline](../roadmap.md#next-candidate-for-m280) shows a missing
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
