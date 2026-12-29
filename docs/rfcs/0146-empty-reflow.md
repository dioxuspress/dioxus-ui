# RFC 0146: Empty reflow

- Baseline: `27238f69`, Dioxus 0.7.10, Web consumers on 0.11.0
- Work: [M291](../../TODOs.md#m291-empty-reflow)

## Reproduction

Repeat the [preview survey](0145-carousel-reflow.md#preview-survey)
on `/components/empty` in Chrome 159 and WebKit 26.5. At 320 × 760
and 100% root text, all three examples fit. At 200%, the preview
is 206 px wide. The two borders and `p-8` leave 76 px for content.
The Chinese query stays on one line and extends the preview by
11 px in Chrome and 9 px in WebKit.

Compare `Range.getClientRects()` for each label with the button
before and after Enter. Restoring the Chinese query puts text up
to 85 and 84 px outside the 64 px button. A standalone copy of
the English restore button in a 206 px flex row still loses 25
and 24 px. Width checks alone pass in this state.

## Component decision

Keep the centered column, dashed border, heading and muted body.
Use the existing type scale and semantic colors across presets.
Scale horizontal padding with the container, capped at the old
2 rem. Allow long identifiers to break inside the box. Test a
long unbroken value, padding and wrapping overrides, isolated
crate and CLI installs. Keep `empty` dependent only on its helpers.

## Action decision

Keep [the app-owned actions](0096-bilingual-data-examples.md#empty-actions-and-additional-findings)
and the fixed heights documented for Button. The existing `h-auto`
override with vertical padding can keep a short label at its usual
size and let a translated label grow. Changing every Button would
also change compact toolbars. Revisit shared sizing if the recipe
fails the rendered action checks in `npm run verify:site -- --artifact <pages-dir> --webkit-search`.

Keep each action mounted. Check the two states of Projects, Search
and Permission in both languages, including a language change in
the second state. Inspect filter badges, status text, focus and
Touch targets. Preserve the same spacing and wrapping when copying
the examples into published 0.11.0 apps, including the query.
Check both installation modes and repeat the preview survey.

## Component results

Run `cargo test -p dioxus-shadcn --no-default-features --features empty --lib -- empty::`.
The previous root failed the horizontal padding test. With
`px-[min(6%,2rem)] py-8`, both tests pass. Explicit horizontal
padding keeps the vertical space, `p-0` clears both and
`wrap-normal` overrides the inherited `wrap-anywhere`.

Clone the Search box into a plain block with the new root class,
replace the title, description, content and actions with 110
unbroken letters each and measure the text ranges. At 206, 320,
720 and 1,200 px in Chrome and WebKit, the ranges fit between
the two gutters at 100% and 200%. At 206 px each gutter takes
12.36 px, leaving 179 px for text. At 1,200 px each takes 2 rem.

Run `npm run verify:example-installs -- --copy empty` for the
isolated native and Wasm copy. The template grew from 3,066 to
3,099 bytes. It still needs only the shared class helpers.
