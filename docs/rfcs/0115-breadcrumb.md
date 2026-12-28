# RFC 0115: Breadcrumb

- Baseline `11248ca1`, Dioxus 0.7.10, published Web recipes 0.11.0
- Work tracked in [M260](../../TODOs.md#m260-breadcrumb)

## Reproduction

At 320 px, open Breadcrumb in Chinese in Chrome 159 or WebKit 26.5.
The six links are 20 px high. None of their fragments identifies an
element on the page. All three navigation names stay in English.
The crate badge reads v0.7, which can be mistaken for a crate release.

At normal text size the first list fits its 262 px container. Replace
Home with 80 consecutive x characters. The list needs 575 px and the
document grows to 604 px. At 125 px list width the second middle dot
in the last trail gets an entire line to itself.

## Plan

1. Allow a long word to break inside `BreadcrumbItem`. The single
   `wrap-anywhere` utility brought the first list back to 262 px in
   both engines. Adding `min-w-0 max-w-full` made no further change.
   Verify the override, SSR, source parity, isolated feature build
   and browser widths with a long link and a long current page.
2. Translate both examples and name each navigation region. Keep
   native links to the public guides, repository and Files block so
   the copied source works without a router. Keep the app in charge
   of URLs and language. Check 44 px hit areas, keyboard and touch,
   both directions, doubled text, both installs and optimized Pages.

## Example design

Use the site's sans face, muted ancestors and separators, foreground
current page and focus ring. Give the repository a small icon and a
soft Rust badge. Align the two custom paths at the inline start.

    Home / … / Catalog / Breadcrumb
    Repository > Crates > dioxus-shadcn [Rust]
    Blocks · Files · Design

Keep each decorative prefix in the item it introduces. This lets
the entire item wrap to the next line. Keep `BreadcrumbSeparator`
as a sibling list item for existing callers. Nesting that element
inside another list item would produce invalid HTML. Use hidden
inline marks in these examples. Keep the ellipsis decorative and
expose exactly one current page per list. Retain the existing
feature sets. Revisit the structure if `checkBreadcrumbLanguage`
or the isolated Web installs fail at narrow widths.

## Component results

`cargo test -p dioxus-shadcn --all-features breadcrumb` initially
passed four tests and failed the new SSR case. All five pass with
the utility on the item. The second item in the same list opts out
with `wrap-normal`. The isolated build passes with
`--no-default-features --features breadcrumb`.

`checkBreadcrumbWrapping` failed on the long link in the previous
Pages build. The link and current page both fit after the change.
On the development build, replace each of the nine labels in turn
with the same 80 characters. Check 320, 375, 768 and 1366 px in
both directions and languages, with normal and doubled root font
size. Chrome and WebKit each passed all 32 combinations. The
browser check targets Web layout. The SSR check covers markup
and class overrides.

## Example results

`checkBreadcrumbLanguage` first failed to find the navigation
named Component path. Each example now switches language, including
its navigation names and the site links' language parameters.
The repository links use the public project and its crates directory
on main. The badge identifies Rust and scales with the user's text.

In Chrome 159 and WebKit 26.5, repeat the 32 layouts above.
Each engine checked 1,728 hit points across the six links. At
320 px, intercept the trusted click at the window before leaving
the page. Compare the destination of each tap and Enter with the
link address in both directions and languages. All 48 activations
per engine matched. Load the four site targets from the optimized
build, including focus on `#catalog`. The two GitHub paths were
checked against the remote tracking branch. No external requests
are required for these tests.

Chromium checked 144 example layouts across 36 theme settings and
both languages, plus 24 axe scans in light, dark and Nord. Among
182 previews, the count with matching English body text dropped
from 97 to 95. The count with unchanged control strings fell from
76 to 74. Both counts include names and sample data.

Run `npm run verify:example-installs -- --run breadcrumb_basic breadcrumb_custom`
and repeat with `--copy`. Both commands checked English and Chinese
clipboard content, then ran the Chinese Web apps under strict CSP.
The same four installs also passed using the published crate and
CLI 0.11.0. For arbitrary long labels on 0.11.0, use the item
class documented in the [component guide](../components/breadcrumb.md).

In isolated SSR apps with default features off, compare `dxui init --crate`
with `dxui init --crate --scoped`. Compare computed styles in
the default and raised surfaces. Minify the CSS and measure it at
gzip level nine. These sizes exclude JavaScript and WebAssembly.

| Example | Features | Full CSS (bytes) | Scoped CSS (bytes) | Elements matched |
| --- | --- | ---: | ---: | ---: |
| Collapsed path | `breadcrumb` | 16,663 | 3,876 | 12 |
| Custom separators | `breadcrumb,badge` | 16,680 | 4,536 | 27 |

## Follow-up on component headings

The previews fit at double text size while the document still
needs 348 px at a 320 px viewport. The Breadcrumb title occupies
316 px in a 256 px column. Check all 102 components in each language
at 320 px with `document.documentElement.style.fontSize = "200%"`.
In Chrome and WebKit 13 headings overflow their columns per language.
38 English pages and 33 Chinese pages scroll horizontally.

Allowing a word break alone splits Breadcrumb after the u.
At 1.5rem the name fits on one line. Use that title size below
12em of site width and let longer names wrap. Keep the existing
sizes for wider containers. Verify title bounds, the entire
Breadcrumb page and a short name as a control. Recount document
overflow separately. Avoid clipping interactive examples.

### Heading results

Extending `checkBreadcrumbLanguage` to assert the document width
failed before the title change. The same test now passes. Both
engines show the English name on one line at 320 px. The title
uses 30 px at normal text size and 48 px at doubled root size.
The 1366 px control still uses 36 and 72 px respectively. Button
also stays on one line. The navigation test now checks the width
of every component heading in both languages at 200% text.

For a separate count of full documents, open each catalog route
in English, set the root font size to 200% and compare
`document.documentElement.scrollWidth` with `innerWidth`. Reset
the size, switch to Chinese and repeat. Chrome and WebKit agreed.

| Overflow at 320 px, 102 components | English before | English after | Chinese before | Chinese after |
| --- | ---: | ---: | ---: | ---: |
| Title wider than its container | 13 | 0 | 13 | 0 |
| Document wider than the viewport | 38 | 33 | 33 | 28 |

The remaining pages need separate review of examples and reference
content. [The roadmap](../roadmap.md#next-candidate-for-m261)
starts with the widest example. The optimized site's CSS, JavaScript
and WebAssembly total 1,628,801 bytes at gzip level nine, up from
1,626,140 before M260. These checks exclude physical devices,
native WebViews, Firefox and screen readers.
