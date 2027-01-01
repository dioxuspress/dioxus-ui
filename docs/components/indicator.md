# Indicator

Indicator places a badge, dot, or other small element on a corner of another
element, such as an unread count on a button or a presence dot on an avatar.

## Source Copy

```bash
dxui add indicator
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.13", default-features = false, features = ["indicator"] }
```

## API Surface

- `Indicator`
- `IndicatorItem`
- `IndicatorPlacement`
- `indicator_class`
- `indicator_item_class`

## Unread count

For this snippet run `dxui add indicator badge button` or enable the
`indicator`, `badge` and `button` features. An Indicator wrapping plain
HTML only needs `indicator`.

```rust
rsx! {
  Indicator { class: "me-4",
    Button {
      r#type: "button",
      variant: ButtonVariant::Outline,
      "aria-label": "Inbox, 3 unread",
      "Inbox"
    }
    IndicatorItem { class: "pointer-events-none flex", "aria-hidden": "true",
      Badge { "3" }
    }
  }
}
```

`IndicatorPlacement` is `TopEnd` (the default), `TopStart`, `BottomEnd`, or
`BottomStart`. Placements use logical sides, so `TopEnd` sits on the top left
in a right-to-left layout.

The item sits half outside its anchor. Reserve space for half its width
on that side and half its height above or below the row. Use `flex` on
the item to center the badge itself on the corner. The
[full example](../../site/src/examples/indicator_counts.rs) adds `avatar`
and `status`. It lets the three anchors wrap and keeps the button in
place as the count changes.

## Accessibility Notes

Indicator adds no semantics. When the button name includes the count,
hide the duplicate badge from assistive technology. `pointer-events-none`
lets clicks on the overlapping area reach the button. Omit both settings
for interactive items. Give a standalone presence dot its own label.
See [RFC 0059](../rfcs/0059-display-components.md).
