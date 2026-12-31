# Stack

Stack shows the first child in front and up to two more layers behind it.

## Source Copy

```bash
dxui add stack
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.12", default-features = false, features = ["stack"] }
```

## API Surface

- `Stack`
- `StackAlign` (`Bottom`, `Top`, `Start`, `End`)
- `stack_class`

```rust
rsx! {
  div { class: "p-4",
    Stack { align: StackAlign::Bottom, class: "w-full max-w-64",
      div { class: "rounded-xl border border-border bg-card p-4 text-card-foreground",
        "Mountain postcards"
      }
      div { "aria-hidden": "true", class: "rounded-xl bg-primary" }
      div { "aria-hidden": "true", class: "rounded-xl bg-foreground" }
    }
  }
}
```

## Choose an edge

Only `stack` is required. Each direct child occupies one layer.
The default `Bottom` reveals cards below the first one. `Top` reveals
them above it. Try switching the reading direction in the preview.
`Start` follows the beginning of the line and `End` follows its end.
The current source uses `dir="ltr"` or `dir="rtl"` on the stack or
its nearest ancestor with an explicit direction.

With default spacing the second and third cards extend 0.5rem and
1rem past the front. Transforms take no extra layout space. The
wrapper uses `p-4` to leave room for the exposed edges. Changes are
instant with reduced motion or `data-dxui-motion="off"` on the
stack or a parent.

## Accessibility Notes

All children remain in the DOM in source order. The fourth and later
layers are fully transparent. Hide decorative layers with
`aria-hidden="true"` and keep buttons and links on the front. Use
a list or Carousel if users need to read or operate each card.

Published 0.11.0 uses fixed left and right offsets, scales from the
center and keeps transitions enabled. The copyable example handles
direction, scale origins and motion preferences for that version.
