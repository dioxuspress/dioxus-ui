# RFC 0140: Swap and Text Rotate

- Baseline `7db7f969`, Dioxus 0.7.10 and published 0.11.0
- Work tracked in [M285](../../TODOs.md#m285-swap-and-text-rotate)

## Component defaults

The [320 px check](../roadmap.md#m285-baseline) shows two problems.
Rounded Swap buttons lose part of their Touch area. Limiting the
width of the rotating headline alone conceals part of each long word.

Keep the 44 px control and try the same square hit area as Toggle.
Verify that perspective still permits clicks in every corner. Restore
keyboard focus in forced colors. Constrain the width of each grid and
let long words wrap. Check the scroll size of the layers themselves,
including hidden phrases. Keep explicit class overrides, the existing
motion preferences, independent features and matching CLI templates.

## Examples

Center the three switches on a wrapping row. Show a filled heart when
liked. Give every toggle a stable name and hide decorative icons.
Use the same foreground, accent, focus and border tokens as the site.
Keep the rotating phrase in a fixed position in the headline. Let
readers inspect all phrases with automatic motion turned off. Preserve
state when switching languages. Avoid announcing every automatic tick.

Check English and Chinese at normal and double text size, both directions,
Touch, keyboard, system and local motion preferences, theme contrast,
both installation modes and strict CSP. Test against published 0.11.0
as well. That version treats an interval of zero as 2,500 ms. Check
pause behavior with an actual timer. Repeat the [width survey](../roadmap.md#recheck-at-double-text-size)
on optimized Pages.

## Component results

Run `cargo test -p dioxus-shadcn --all-features --lib -- swap::tests text_rotate::tests`.
Both new cases failed on the previous implementation. All five passed
after the changes. Repeat the nine taps per control in both directions
in Chrome 159 and WebKit 26.5. All 54 taps per browser reached their
buttons, including the corners of both 44 px icons. Chrome showed a
solid 2 px focus outline in forced colors. At double text, replacing
all phrases with `UninterruptedWordTest` kept the 142 px grid and all
four 126 px layers free of horizontal clipping. With height set to
auto both sound labels fit the 156 px content area.

## Selective delivery

Repeat the [paired release builds](0139-item-and-kbd.md#selective-delivery)
using a Flip button with Sound on and Muted, and a rotating list of
faster, accessible and safer. Both fresh links matched for each case.
Numbers are the sum of gzip level 9 Wasm and bundled JS bytes.

| Rendered | Only required features | Both features enabled |
| --- | ---: | ---: |
| Swap | 211,647 | 211,707 |
| Text Rotate | 222,513 | 222,485 |
| Both | 226,576 | 226,576 |

With both features enabled, adding the rotating phrases to Swap cost
14,869 bytes. When only Swap rendered, wasm-bindgen emitted the unused
Text Rotate snippet on disk but the JS bundles were byte-identical.
Search the esbuild output for `data-dxui-rotate`. It occurs only in
the bundles that render the component.
