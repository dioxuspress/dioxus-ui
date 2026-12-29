# Join

Join groups adjacent controls such as inputs, buttons, and selects into a seamless strip by collapsing inner border radii.

## Source Copy

```bash
dxui add join
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["join"] }
```

## API Surface

- `Join`
- `JoinOrientation` (`Horizontal`, `Vertical`)
- `join_class`
- `join_item_class`

```rust
rsx! {
  Join {
    Input { class: "h-auto min-w-0", "aria-label": "Search crates", placeholder: "Search crates" }
    Button { r#type: "submit", "Search" }
  }
}
```

The example above goes inside a form. Add `button` and `input` alongside
`join` when using those controls. In the live example, search the four
local crates with Enter or Search. Submit an empty query to restore both
pages. In the vertical example, choose Overlays and type `dia` to find
`Dialog`. Clear returns focus to the field.

Each example measures the space available to the field group. Below
15 em the action sits under the input and the pager uses arrows with
spoken labels. The same controls keep their state during reflow.
`Join` itself follows its explicit orientation. When changing the
direction with CSS, change the inner corners and shared border too.

## Accessibility Notes

`Join` handles layout. Give a related set of buttons a named `role="group"`
and label each field. Tab follows DOM order. The focused child sits above
its neighbors so its focus ring stays visible.

The development version keeps the inner border on the preceding item.
Horizontal joins follow the text direction. Vertical joins remove the top
border from each following item. Allow up to one extra pixel per seam
when updating from 0.11.0. For existing source copies, update `join.rs`
and rebuild Tailwind. Use `class: "min-w-0 h-auto"` on a joined Input to
let it shrink and stretch to the height of a Touch button.
