# Empty

Empty provides empty-state layout composition parts for zero results, first-run
states, and filtered-empty states. It does not own actions, icons,
illustrations, or async loading behavior.

## Source Copy

```bash
dxui add empty
```

This generates:

```text
src/components/ui/empty.rs
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["empty"] }
```

## API Surface

- `Empty`
- `EmptyHeader`
- `EmptyTitle`
- `EmptyDescription`
- `EmptyContent`
- `EmptyActions`
- class helpers for every part

## Narrow containers

The development version keeps 2 rem above and below the content.
Each side uses 6% of the container width up to 2 rem. Long words
wrap when necessary. On 0.11.0, pass
`class: "px-[min(6%,2rem)] wrap-anywhere"` to `Empty` for the same
layout. Use `px-4` for fixed horizontal padding or `wrap-normal`
to keep normal word breaks.

For a small action with a long label, use `class: "h-auto py-1.5"`
on `Button`. Use `py-2.5` for medium buttons. The label can then
grow to several lines while Touch keeps its minimum height. Let the
query wrap too, especially when showing the active filters.

## Accessibility Notes

- Empty does not add implicit `alert` or `status` semantics.
- Use clear text in `EmptyTitle` and `EmptyDescription` so the empty reason is
  available without relying on icons.
- Actions remain regular app-owned controls.
- For a reversible action, keep the button mounted and change its label.
  Use a persistent `role="status"` inside `EmptyDescription` to announce
  the result. The examples change local state only.
