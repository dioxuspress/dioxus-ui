# RFC 0170: Stack alignment

- Baseline `0fee0650`, Dioxus 0.7.10 and published 0.11.0
- Work in [M315](../../TODOs.md#m315-stack-alignment)

## Evidence

At 320 by 560 px on `/components/stack?lang=zh`, set the preview
to `dir="rtl"`. In Chrome 159 and WebKit 26.5 the third End layer
moves 16 px right in both directions. With reduced motion the
200 ms transform transition stays enabled. At 400 by 400 px
the third layer ends 4 px inside the front face on both Bottom
and End. Scaling from the exposed edge restores a 16 px reveal.

The labels stay in English. Both guides import only `stack`
but render `Card` and `CardBody`. The preview also needs `card`.
The Stack registry entry itself needs only `utils`.

## Decisions for this version

1. Scale the second and third layers from their exposed edge.
   Keep the existing 0.5 and 1 rem offsets, opacity, stacking
   order, default Bottom alignment and class overrides. Match
   HTML direction on the stack itself so a nested LTR stack
   inside RTL still reveals End on the right. Top and Bottom
   stay vertical. Suppress transitions for reduced motion and
   `data-dxui-motion="off"`. Keep the template in sync.
2. Show all four alignments in English and Chinese. Let readers
   try both reading directions. Leave room for transformed edges
   and keep decorative layers empty, hidden from assistive
   technology and free of focus targets. Use just `stack` in
   the guides and copied example. Document published behavior.

The browser resolves inherited direction and media queries in
CSS. No extra props, script or dependencies are needed. Compare
the published version with the same geometry checks when the
next release becomes available.

## Acceptance

Reproduce the failures and verify the LTR control. Check SSR,
overrides, CLI parity, generated fixtures, workspace tests,
`npm run verify`, CSP and hydration. Measure layer edges, nested
directions and both motion preferences in Chrome and WebKit.
Check narrow layouts, double text, language changes, presets
and optimized Pages. Run `npm run verify:example-installs -- --run stack_cards`
and the `--copy` variant. Compare full, scoped and copied CSS.

## Shared behavior

Run `cargo test -p dioxus-shadcn --no-default-features --features stack --lib stack`.
The three new tests failed on the original code. All four now
pass, including a duration override and SSR with `dir="rtl"`.
The Stack-only Wasm check passed with the existing unused
`dioxus-shadcn-primitives` manifest warning.

The first CSS change used `:dir(rtl)`. That passed in raw Tailwind
CSS. The Web build replaced the pseudo-class with a list of
language selectors. On the Chinese page, the stack matched
`:dir(rtl)` in the DOM but its last card still moved right.
Like [Carousel](0145-carousel-reflow.md#component-results), Stack
now inherits a sign from the nearest explicit `dir="ltr"` or
`dir="rtl"`. This includes the stack itself. The sign controls
both translation and the horizontal origin. CSS-only direction
changes and `dir="auto"` are outside this contract.

With the bundled CSS, Chrome 159 and WebKit 26.5 each checked
four 400 px square decks in LTR, RTL and both nesting orders,
with the opposite direction on the children. The second and
third cards extended 8 and 16 px from the expected edge. The
default transform transition remained enabled. Reduced motion
and the local opt-out on the stack or an ancestor each disabled
it on all three cards. The original site demo passed the same
checks on Bottom and End.

## Postcard example

The new browser check failed on the original page because
there were no direction controls. Building the old guide
with just `stack` failed with E0425 for `Card` and `CardBody`.
Both guides now compile for Wasm with only `stack` in the
workspace and in 0.11.0, using the crate and copied source.

The optimized preview shows four postcard stacks and two
direction buttons. Chrome 159 and WebKit 26.5 each passed 96
taps across 48 layouts with two languages, two outer directions,
normal and double text and six widths from 320 to 1366 px.
The tests measured the exposed edges after each switch.
The site check also removes End's own `dir` to exercise inheritance
without the controls. Contrast and axe checks passed on all 33
presets in both languages. These browser checks did not cover
native WebViews or screen readers.

## Installs and size

Both workspace install commands passed the English and Chinese
clipboard checks and strict CSP. The example needs no component
script, Card source or external artwork. Its 53 elements had
matching computed styles across all three CSS scans at 206 and
700 px in both directions with and without forced colors.
Removing `stack.rs` from the scoped scan broke the layout.

| CSS scan | Bytes at gzip level 9 | With `card` added |
| --- | ---: | ---: |
| Full crate | 19,965 | Same full scan |
| Scoped crate | 4,783 | 5,776 |
| Copied source | 4,603 | 5,529 |

The last column holds the example code fixed and adds only the
former `card` dependency. Omitting it also saves 12,505 bytes of
Rust source under `src/components/ui`, including the module list.
The site itself gained 3,544 bytes of JS, Wasm and CSS combined
at gzip level 9, from 1,811,602 to 1,815,146. CSS grew from
46,700 to 46,994 bytes. The build retained the existing warning
for dx 0.7.12 with Dioxus 0.7.10.

## Published compatibility and verification

The example recognizes the physical End offset in 0.11.0. Only
that version needs the example to swap Start and End in RTL
and add transform origins and motion rules. Remove this fallback
when the published crate and CLI both pass `checkStackExample`
with the fallback disabled. The four clipboard apps from the
published tools (both languages and install modes) passed that
check with the fallback, reduced motion and strict CSP in
Chromium 149 and WebKit 26.5.

In Chromium, forced colors preserved the focus outline and
underlined the selected direction. The accessibility tree
contained two buttons and four named figures in both modes.
`npm run verify:site-pages` passed 117 routes and the 404.
The PR site checks with `--webkit-search` passed both languages
on all 117 routes at 320 and 375 px. The workspace passed 773
tests, Clippy with warnings denied and `npm run verify`.
