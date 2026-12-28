# RFC 0127: Scroll Area reflow and keyboard focus

- Baseline `9234c3cf`, Dioxus 0.7.10 and published 0.11.0
- Work tracked in [M272](../../TODOs.md#m272-scroll-area-reflow-and-keyboard-focus)

## Reproduction

Open Scroll Area at 320 px in Chrome 159 and WebKit 26.5. At normal
text size the 192 px list fits in 262 px. At 200% the list needs
384 px in 206 px and pushes the page to 441 px. Setting a maximum
width of 100% on the root restores a 320 px page. End scrolls the
list by 1,880 px while the page stays still.

Tab to the viewport. Its inset ring has square corners inside a
6 px radius. With forced colors emulated in Chromium the shadow
disappears and the outline style is `none`. The viewport has no
accessible name. The Chinese example still says “Tags”. Its 30
versions each expose a separator to assistive technology and the
decorative scrollbar starts below the visible viewport.

## Decisions for this version

1. Constrain the outer width in the crate and CLI copy. Keep
   `max-w-none` available to callers. Give the focus indicator the
   root radius and an inset outline in forced colors. Leave both
   axes under native control. A wide child must still be scrollable.
   Page Down, End and Home already work without a script.
2. Use a named viewport and a native list of sample version tags.
   Keep the heading visible above the scrolling rows. Align the
   digits and separate rows with the theme border. Remove the extra
   `separator` feature and the decorative rail from the recipe.
   Keep the public styling hooks for custom layouts. Support both
   installation paths with the published 0.11.0 API.

## Acceptance

Check isolated SSR, overrides, template parity, generated fixtures,
workspace checks, hydration and CSP. In both browsers verify the
focused viewport, local scrolling, normal and double text, both
languages and switching languages while scrolled. Check forced
colors in Chromium, simulate a swipe and compare a wide child with
a fitting one. Run the standalone examples, check optimized Pages
and repeat the component width survey.

## Component results

`cargo test -p dioxus-shadcn --no-default-features --features scroll-area --lib scroll_area::tests`
failed on the missing width and focus utilities. The other three
tests passed. All five now pass, including `max-w-none` and
`rounded-none` overrides. The CLI template matches the crate.

With the original list in the updated frame at 200%, Tab exposed
a 14 px radius on the viewport and frame in Chrome and WebKit.
Page Down moved 406 px. End reached 1,880 px and Home returned
to zero with no document movement. In Chromium forced colors,
the focus indicator became a 2 px solid outline inset by 2 px.

Render the English and Chinese [reference examples](../components/scroll-area.md#api-surface)
through SSR with just `scroll-area` enabled. Place each in a 206 px
block at 200% with the site CSS. The 204 px viewport scrolled
horizontally in both writing directions with a 100 ms arrow key
press in Chrome 159 and WebKit 26.5. The English steps occupied
582 px. Removing `max-w-full` expanded the frame to 384 px.

Instantaneous synthetic arrow key presses sometimes left WebKit
at zero. Compare a plain `div` with `tabindex="0"` and `overflow:auto`
to the rendered viewport. With 582 px in 204 px, both stayed at
zero for two zero-duration presses and both moved about 50 px per
80 ms press. This also held when changing width or direction after
focus. Keep native keyboard handling.
