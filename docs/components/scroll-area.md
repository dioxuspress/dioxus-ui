# Scroll Area

Scroll Area keeps long lists and wide content inside a native scroll
viewport. Give the frame a height for a list or a width for a wide row.

## Source Copy

```bash
dxui add scroll-area
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["scroll-area"] }
```

## API Surface

- `ScrollArea`
- `ScrollAreaViewport`
- `ScrollAreaContent`
- `ScrollAreaScrollbar`
- `ScrollAreaThumb`
- `ScrollAreaCorner`
- `ScrollAreaOrientation`
- `scroll_area_orientation_attribute`

```rust
rsx! {
  ScrollArea { class: "w-48 max-w-full rounded-md border border-border",
    orientation: ScrollAreaOrientation::Horizontal,
    ScrollAreaViewport { role: "region", aria_label: "Build steps",
      ScrollAreaContent { class: "flex w-max gap-6 p-3",
        for step in ["Compile", "Test", "Package", "Publish"] {
          span { "{step}" }
        }
      }
    }
  }
}
```

Keep `max-w-full` on 0.11.0. The development version includes it
by default. Put `w-max` on the content to keep the steps on one
line. The viewport scrolls when its content overflows. `orientation`
sets `data-orientation` for styling. Both axes remain available.

## Accessibility Notes

Tab to the viewport and use the arrow keys to scroll. For long lists
try Page Down, Home and End. Give the region a name with `aria_label`
or `aria_labelledby`. The default is `tabindex="0"`. Set `tabindex: "-1"`
if keyboard users can already reach all the content via its controls.

The browser supplies the scrollbar. `ScrollAreaScrollbar`,
`ScrollAreaThumb` and `ScrollAreaCorner` are optional decorations.
They do not track scroll position or handle dragging.
