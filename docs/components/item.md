# Item

Item provides generic list or result composition parts. It is useful for
settings rows, search results, command results, and navigation rows when the
consuming app owns the collection behavior.

## Source Copy

```bash
dxui add item
```

This generates:

```text
src/components/ui/item.rs
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["item"] }
```

## API Surface

- `Item`
- `ItemMedia`
- `ItemContent`
- `ItemTitle`
- `ItemDescription`
- `ItemActions`
- class helpers for every part

## Narrow rows

ItemContent asks for 9 rem and grows into available space. The media,
content and actions can wrap onto their own lines. Actions align to
the logical end. Use `flex-nowrap` on Item and `basis-0` on ItemContent
to keep a single row when you know the slots fit.

Titles truncate and descriptions show up to two lines. For contact
details, pass `class: "whitespace-normal"` to ItemTitle and
`class: "line-clamp-none"` to ItemDescription. With published 0.11.0,
also set `flex-wrap wrap-anywhere` on Item and `basis-36` on ItemContent.

## Accessibility Notes

- `Item` exposes selected and disabled state through data attributes.
- Give interactive children their own accessible name and state. Disable
  the controls themselves to prevent keyboard activation in a disabled row.
- `Item` does not add listbox, menu, table, or link semantics.
- Apps own click handlers, navigation, collection roles, keyboard behavior, and
  `aria-selected` where a specific widget pattern requires it.
