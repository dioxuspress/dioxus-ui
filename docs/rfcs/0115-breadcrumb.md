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

    Home / … / Components / Breadcrumb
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
