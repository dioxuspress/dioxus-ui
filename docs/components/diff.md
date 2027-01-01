# Diff

Diff compares two versions of an image or element side by side, split by a
divider the user drags.

## Source Copy

```bash
dxui add diff
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.13", default-features = false, features = ["diff"] }
```

## API Surface

- `Diff`
- `DiffBefore`
- `DiffAfter`
- `diff_class`
- `diff_layer_class`

```rust
let mut position = use_signal(|| 50.0);

rsx! {
  Diff {
    class: "aspect-video",
    label: "Compare the original and retouched photo",
    position: position(),
    on_position_change: move |value| position.set(value),
    DiffBefore { img { src: "/before.jpg", alt: "Original photo of a lighthouse in fog" } }
    DiffAfter { img { src: "/after.jpg", alt: "Lighthouse with the fog removed" } }
  }
}
```

`DiffBefore` shows left of the divider and `DiffAfter` right of it, at
`position` percent (default 50, clamped to 0 through 100). The component is
controlled: a move calls `on_position_change` and the app passes the value
back. Images inside the layers fill the frame; give the frame a size, such as
an aspect ratio.

Home shows the entire after layer. End shows the entire before layer.
The split is measured from the left even in a right-to-left layout.
Near each edge the grip moves inward to keep its focus ring visible.
The line and the image crop still follow the exact percentage.

Keep captions outside the layers so they remain readable at any split.
The live example puts the sketch label on the left, the percentage
in the middle and the color label on the right. In a narrow container
the percentage gets its own row. The labels stay on their respective
sides in both text directions.

## Accessibility Notes

A native range input, transparent and covering the frame, moves the divider,
so dragging, clicking, and the arrow, Home, and End keys work, and assistive
technology announces it as a slider. `label` names it, "Comparison position"
by default. The handle shows the focus ring. Give images `alt` text that says
which version each is (see [RFC 0059](../rfcs/0059-display-components.md)).
