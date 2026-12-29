# Pagination

Pagination provides styled navigation parts for paged result sets.

## Source Copy

```bash
dxui add pagination
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["pagination"] }
```

## API Surface

- `Pagination`
- `PaginationContent`
- `PaginationItem`
- `PaginationLink`
- `PaginationPrevious`
- `PaginationNext`
- `PaginationEllipsis`
- `PaginationRangeItem`
- `pagination_range`
- `pagination_link_class`

## Page Changes

`PaginationLink`, `PaginationPrevious`, and `PaginationNext` take an
`onclick` callback. Without an `href` they render a button, so an app can keep
the page in a signal:

```rust
let mut page = use_signal(|| 1);

rsx! {
  Pagination {
    PaginationContent {
      PaginationItem {
        PaginationPrevious { disabled: page() == 1, onclick: move |_| page -= 1 }
      }
      for number in 1..=5 {
        PaginationItem { key: "{number}",
          PaginationLink { active: page() == number, onclick: move |_| page.set(number), "{number}" }
        }
      }
      PaginationItem {
        PaginationNext { disabled: page() == 5, onclick: move |_| page += 1 }
      }
    }
  }
}
```

- An empty `href` renders `button type="button"`; Enter and Space activate
  it. Use this form for in-app pages: Desktop opens anchors in the system
  browser.
- A non-empty `href` renders an anchor for server-rendered or router pages.
- A disabled control does not call `onclick`. A disabled button uses the
  native `disabled`, and a disabled anchor drops its `href`, so neither takes
  focus or follows Enter.
- Global and anchor attributes such as `id`, `title`, and `target` pass
  through. A passed `aria-label` replaces the English default on Previous and
  Next, in the browser and in server-rendered HTML; the visible "Previous" and
  "Next" text stays English.

## Page Ranges

`pagination_range(current, total, siblings)` returns the entries to render
for page `current` of `total` (both start at 1): every page when they fit in
`2 * siblings + 5` entries, otherwise the first and last page, `siblings`
pages on each side of `current`, and `PaginationRangeItem::Ellipsis` for each
gap of two or more pages. Long ranges keep the same number of entries.
The width can change with the number of digits. Zero pages produce an
empty list. The helper clamps the current page and allocates one vector
entry per visible item, so use a small sibling count for large data sets.

The development version includes the last page even at `u32::MAX`.
In 0.11.0, computing the final group at that limit overflows in debug
builds and omits the group in typical release builds. Update the crate
or replace the copied `pagination.rs` if the total can reach that limit.

```rust
{pagination_range(page(), 10, 1).into_iter().enumerate().map(|(index, entry)| match entry {
  PaginationRangeItem::Page(number) => rsx! {
    PaginationItem { key: "page-{number}",
      PaginationLink {
        active: page() == number,
        "aria-label": "Page {number}",
        onclick: move |_| page.set(number),
        "{number}"
      }
    }
  },
  PaginationRangeItem::Ellipsis => rsx! {
    PaginationItem { key: "gap-{index}", PaginationEllipsis {} }
  },
})}
```

Place that expression inside `PaginationContent`. Key each page by its
number and use separate keys for gaps. When you press Enter on page 5
from page 1, the leading gap appears and focus stays on page 5.

## Narrow Containers

`PaginationContent` wraps its items onto centered lines when they do not fit,
so every link stays reachable at phone width. To keep a single line, show
fewer pages with `PaginationEllipsis`. The development controls wrap
long labels and use a minimum height. If you override the previous
`h-10` with a shorter height, also override `min-h-10`. Touch reserves
at least 48 px on each axis. Rebuild Tailwind after updating a copy.

## Accessibility Notes

Pagination renders a navigation region with a default `aria-label="pagination"` (overridable via attributes when rendering multiple pagination bars). Mark the
current page with `active`, which sets `aria-current="page"` on either form.

For localized actions, put the translated text inside `PaginationLink`.
The examples switch to three columns and directional arrows in narrow
containers while retaining the full accessible names. The summary
adds the `button` feature for page sizes. Check `aria-pressed` to find
the selected size. Changing language keeps both choices. Changing the
size resets to the first page.
