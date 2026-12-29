# RFC 0133: Pagination ranges and narrow layouts

- Baseline `1fa57b1e`, Dioxus 0.7.10 and published 0.11.0
- Work tracked in [M278](../../TODOs.md#m278-pagination)

## Evidence

The [baseline](../roadmap.md#next-candidate-for-m278) reproduces a
debug overflow and a missing last page in optimized builds. The
range calculation is identical in 0.11.0 and the development tree.
With Touch selected on the first demo at 320 px, probe the six
number buttons at offsets −21, 0 and +21 on both axes. Chrome 159
misses 18 of 54 points and WebKit 26.5 misses 21. Reserving 48 px
and limiting the corner radius to 4 px passes both. In Chromium
forced colors the focused second page has no shadow or outline.

## Decisions for this version

1. Use inclusive ranges. Check zero, clamping, no siblings, both
   edges and the transition to two gaps at the largest page count.
   Preserve the public vector and keep sibling counts small in the
   examples. A request for all pages still allocates all entries.
   Keep the same implementation in the crate and the CLI template.
2. Let the existing link accept localized children for both actions.
   Keep the English shortcuts and native button and anchor behavior.
   Give the active page a stronger border and retain the outline
   in forced colors. Verify caller overrides and the Touch targets.
3. Keep the page and page size when switching languages. Announce
   page and result changes, mark the selected size and reset to
   the first page when the size changes. Verify focus when a page
   moves between slots. Keep state and labels local to each recipe.

## Layout and checks

Use the site's sans serif with tabular digits, foreground on
background for the page numbers, accent with accent foreground on
hover and muted foreground for the count. Center the basic example.
Align the summary with the start of the list. Keep the three size
choices together when space permits and wrap them at large text.

```text
              Previous  1  [2]  3  4  5  …  10  Next
                             Page 2 of 10

11–20 of 128 results                     Rows per page  [10] 25 50
Previous  1  [2]  3  4  5  …  13  Next
```

Exercise both directions, languages and densities through 200%
text at 320 px. Check the strict CSP preview, template parity,
clipboard installs, published 0.11.0 compatibility and optimized
Pages. Keep the bare feature limited to `pagination`. Only the
page size example adds `button`. Recheck the 102 component routes
and record any remaining overflows.
