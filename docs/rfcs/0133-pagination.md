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

## Component results

Run `cargo test -p dioxus-shadcn --no-default-features --features pagination --lib pagination::tests`.
Initially the largest range, Touch SSR and focus utility tests
failed. All nine passed with the inclusive bounds and control changes.
The final group with one sibling now ends in 4,294,967,295 in
debug and optimized builds. For a wider check, extract the enum
and function, then run with `rustc` and `rustc -O`. Use totals
1–112 and the top five `u32` values. For each, concatenate current
pages 0 through min(113, total), the last 101 pages including zero
if needed, and `u32::MAX`. Try 0–24 siblings, plus `u32::MAX`
siblings on the small totals. All 362,764 calls per build passed
length, endpoints, current page, monotonicity and gap checks.

Probe the enabled navigation buttons in both original examples
at 320 px with Touch, then double the root text size. All 270
points per browser hit the intended button in Chrome 159 and WebKit
26.5. Replace the first number with `4294967295` at double text.
It previously needed 222 px. The number now wraps in a 206 px
navigation region. The second button has a ring on Tab and retains
a solid outline in Chromium forced colors. Hover text passed the
33 Chromium preset checks. Both engines removed the color transition
with reduced motion and with `data-dxui-motion="off"`.

In both browsers pressing Enter on page 5 from page 1 moved focus
to page 6 in the original demos. The examples keyed each number
by its slot. Use page numbers as keys and give gaps separate keys
in the installable examples and the component guides.

## Cost of the bare control

Adapt the paired release build in `scripts/delivery-verify.mjs`.
Use a signal initialized to 1, a named navigation region, list,
five numbered buttons with `aria-current` and a click handler for
each. Replace the native elements with `Pagination`, `PaginationContent`,
`PaginationItem` and `PaginationLink`. Keep the same fixed page count.
With Rust 1.101, wasm-bindgen 0.2.129, wasm-opt 134 `-Oz`, LTO,
one codegen unit and esbuild 0.25.9, both links in each pair gave
these whole-app JavaScript and Wasm sums at gzip level 9, excluding CSS.

| Rendered | Styled crate features | Bytes |
| --- | --- | ---: |
| Native | No dependency | 179,044 |
| Native | pagination | 179,044 |
| Pagination | pagination | 214,983 |
| Pagination | All 102 | 214,996 |
| Copied Pagination | No dependency | 214,473 |

The compressed sizes matched for the native builds, although the
Wasm files differed. Only the last three contained the Pagination
name and wrapping class. The 35,939 byte difference includes shared
styling and class merging. The source install copied 128,279 Rust
bytes, including 7,950 for `pagination.rs` and 104,355 for the
shared class merge table.
