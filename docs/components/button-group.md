# Button Group

Button Group provides a grouped layout for related command buttons.

## Source Copy

```bash
dxui add button-group
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["button-group"] }
```

## API Surface

- `ButtonGroup`
- `ButtonGroupItem`
- `ButtonGroupOrientation`
- `button_group_class`
- `button_group_item_class`

## Accessibility Notes

Button Group renders a `role="group"` wrapper and native button items. Pass
`aria_label` when the group needs an accessible name. Apps own icon-only
accessible names, command behavior, pressed state, and any toolbar or
roving-focus semantics. `ButtonGroupItem` takes `onclick`, and other button
attributes, such as `aria-pressed` and `aria-label`, pass through. The group
reports its orientation as `data-orientation` only, since `role="group"` does
not support `aria-orientation`.

In the live example, choose Center and Right, then Undo. Redo restores
Right. Choosing Left instead starts a new history branch. Clear history
keeps the current alignment. The example owns these commands, so a
standalone button group needs no history dependency.

Below 14 em of column width, the example shows alignment icons.
The text stays available to assistive technology and the paragraph
reports the selected alignment. The example uses a 48 px minimum
width per icon. Keep enough room for all three buttons or choose
a vertical group.

In the development version, keyboard focus draws a 2 px foreground
ring above adjacent items and an outline in forced colors. Leave
4 px around the group. In 0.11.0 add `focus-visible:z-10 focus-visible:outline-hidden focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background`
to each item's `class` for the same focus treatment.

The development version follows the surrounding text direction for
horizontal attached borders and corners. For existing copies, update
`button_group.rs` and rebuild Tailwind. Vertical groups and groups
with `attached: false` keep their spacing and edges.
