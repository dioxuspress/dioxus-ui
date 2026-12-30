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
