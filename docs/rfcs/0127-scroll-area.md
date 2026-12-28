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
