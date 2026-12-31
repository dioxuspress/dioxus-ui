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

## Site results

Run the [site checks](../quality-gates.md#ci-plan). The previous build
failed the corner probe. With only the component fix applied, it failed
the language check. The first new layout gave Sound a 40 px height
alongside two 48 px Touch icons. Matching the three heights and reducing
the gap from 8 to 6 px keeps the two icons together at double text
inside 206 px. Menu, Like and Sound each retain their pressed state
through a language change. The Sound name stays fixed while the
speaker changes. Decorative icons are hidden from assistive technology.

The headline uses the existing controlled index. Select any platform
to hold a phrase even on published 0.11.0. Auto clears that choice.
The development build resumes at the last automatic position. In both
browsers, system and local motion settings each kept the index at zero
for 2,800 ms. Mobile stayed at two with motion enabled. Auto advanced
from zero to one. When checking reduced motion, inspect the transition
property as well as the duration. Tailwind can set the property to
`none` and leave the declared 300 ms duration intact.

Chrome 159 and WebKit 26.5 each passed 3,312 layouts across both pages.
Repeat the [M284 matrix](0139-item-and-kbd.md#site-results) with all
three densities for both pages. The [width survey](../roadmap.md#recheck-at-double-text-size)
changed only Swap and Text Rotate in both languages. Both pages passed
the 33 preset contrast and axe checks in English and Chinese. Pages
CSS, Wasm and JS grew from 1,707,471 to 1,710,823 bytes at gzip level 9.

## Example CSS

Repeat the [standalone scan comparison](0139-item-and-kbd.md#example-css)
with the Chinese Touch previews. All three scans produced the same
styles and geometry across 24 elements for Swap and 11 for the
headline. Removing each component file from its scoped input changed
the layout. Sizes are gzip level 9 bytes.

| Example | Features | Default scan | Scoped | Copy |
| --- | --- | ---: | ---: | ---: |
| Icons and text | swap | 19,054 | 4,192 | 4,171 |
| Rotating headline | text-rotate, button | 19,122 | 5,424 | 5,356 |

Only the headline example adds Button. Text Rotate itself still works
on its own. The two isolated Cargo checks pass with the [known unused
primitives warning](0117-tree.md#tree-build-cost).

## Compatibility

Pin Mobile, move the pointer across the phrase, leave it and click
Auto. With the original hover behavior on 0.11.0, Chrome and WebKit
both showed index zero three seconds after returning to Auto. Without
hover, Chrome advanced from one to two. The old effect stops the
timer in controlled mode and does not observe the change back to Auto.
The development build observes the mode and period directly.

The example sets `pause_on_hover: false` so the platform buttons
control the visible phrase. The component still pauses on hover by
default. The standalone check waits for another tick after leaving
Mobile. Checking only the first change would count a frozen first
phrase as a working timer. Published 0.11.0 still lacks the visibility
and reduced motion checks. A pinned index holds the displayed text on
that version even if its internal timer continues running.

Use `npm run verify:example-installs -- --run swap_icons text_rotate_headline`
and repeat with `--copy`. The four local apps passed under strict CSP.
Copy the two Web entries from optimized Pages in English and Chinese
and build with the published 0.11.0 CLI in both modes. Check the
registry source and version in Cargo.lock for crate installs. Source
copies need no dependency on the styled crate. All eight apps passed
in Chromium and WebKit. The revised hover sequence passed with the
published crate and copied sources in both languages. Physical touch
devices, native WebViews, Firefox and screen readers remain untested.
