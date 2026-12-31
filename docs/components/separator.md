# Separator

Separator draws a one-pixel line between sections or adjacent items.

## Source Copy

```bash
dxui add separator
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["separator"] }
```

## API Surface

- `Separator`
- `SeparatorOrientation`
- `separator_class`

## Accessibility Notes

By default a horizontal line spans its container and exposes
`role="separator"`. Choose `SeparatorOrientation::Vertical` between
items and give the parent a definite height, or set the line's height
with `class: "h-[1em]"`. Use `decorative: true` for spacing cues that
people can skip when listening to the page.

The development version uses `CanvasText` in forced colors and omits
`aria-orientation` on decorative lines. After updating a source copy,
rebuild Tailwind. With 0.11.0, add
`forced-colors:[background-color:CanvasText]` to the line's class.
