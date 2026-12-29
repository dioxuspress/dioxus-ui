# RFC 0133: Pagination ranges and narrow layouts

- Baseline `1fa57b1e`, Dioxus 0.7.10 and published 0.11.0
- Work tracked in [M278](../../TODOs.md#m278-pagination)

## Evidence

The [baseline](../roadmap.md#m278-baseline) reproduces a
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

## Site results

The page 5 regression failed on M277. Both demos now keep focus
on the selected number when gaps appear or disappear. On the
optimized site at 320 px and 200% root text, use Enter on odd
numbers and Space on even ones. Move from 1 to 5, step to the last
page, step back to 1 and jump to the last page and back. Check the
focused number, current page and bounds after each activation.
Both languages and directions passed 168 activations per browser.

Wrapping alone left Next on a row of its own. Below 32 em of
available width, use a three-column grid and mirror the action
arrows in RTL. The summary shares its columns with the size
choices. Selecting the current size preserves the page. Switching
from 10 to 25 rows resets to page 1. On page 2 the localized
status shows 26–50 of 128, and on page 6 it shows 126–128.

With Touch selected in the original summary, the 320 px page
grew to 430 px at double text. The preview needed 373 px.
The updated example fits the available 206 px. Test page 5 at
23 widths from 320 to 1440 px, three densities, 100%, 150% and
200% root text, both directions and both languages. Chrome 159
and WebKit 26.5 passed all 828 combinations each. In the full
102-route scan with default density at double text, only Pagination
changed document width, from 374 to 320 px in both languages.

At 320 px, probe each enabled Touch control at nine points, once
at normal size in LTR and again at double text in RTL. Intercept
the clicks to check the target, then allow a corner tap on Next
to advance from page 5 to 6. Across both languages and examples
this gave 616 simulated taps per engine. Chromium passed contrast
and axe checks in light, dark and all 33 presets. Physical devices,
native WebViews, Firefox and screen readers remain untested.

The optimized Pages CSS, JavaScript and Wasm total 1,687,688 bytes
at gzip level 9, up 3,454 from M277.

## Installing the examples

Run `npm run verify:example-installs -- --run pagination_basic pagination_summary`
and repeat with `--copy`. Both passed the EN/ZH clipboard checks
and standalone Chinese Touch interaction tests under strict CSP.
Using the optimized site's clipboard with the published 0.11.0
CLI and registry package also passed in eight standalone Web
apps covering both examples, both languages and both modes.
The recipes use `PaginationLink` for localized actions and include
Touch sizing for 0.11.0. Extracting the range function from the
published CLI copy still reproduced the overflow. The updated
copy returned all seven entries at the same limit.

For the Chinese Touch entries, compare the local CLI's broad,
`--crate --scoped` and `--copy` Tailwind builds. Each scoped
and source project passed `dxui doctor`. The basic recipe needs
only `pagination`. The summary also needs `button`. The table
shows compiled CSS bytes at gzip level 9.

| Example | Broad | Scoped | Copy |
| --- | ---: | ---: | ---: |
| Pages | 18,971 | 4,501 | 4,456 |
| Item range and page size | 18,984 | 5,742 | 5,701 |

At page 5, compare the same markup with each stylesheet in Chromium
in both directions. Use a 206 px container with double text and
700 px with normal text. The 26 and 33 elements respectively had
matching geometry and sampled styles. All enabled target checks
passed. Removing `pagination.rs` from the scoped scan changed the
basic navigation height from 256 to 240 px at the smaller width
and changed the summary's active page border color. Restoring it
returned both examples to the broad build's appearance.
