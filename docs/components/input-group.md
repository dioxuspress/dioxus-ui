# Input Group

Input Group provides grouped layout parts for addons, controls, and actions
around native inputs.

## Source Copy

```bash
dxui add input-group
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["input-group"] }
```

## API Surface

- `InputGroup`
- `InputGroupAddon`
- `InputGroupControl`
- `InputGroupAction`
- `InputGroupAddonPosition`
- `input_group_class`
- `input_group_addon_class`
- `input_group_control_class`
- `input_group_action_class`

## Accessibility Notes

In the upcoming release, the outer outline shows focus inside
the group in forced colors. Press Tab from the search field to
see a second outline inside Clear. Set `--dxui-focus` on an
ancestor to change the default foreground color of both focus
indicators. Invalid groups keep their destructive ring.
Addons and actions stretch to the field height by default.
Touch caps the group radius at 4 px to keep button corners
clickable. An explicit radius still wins. Use `self-center` with
an explicit height for a smaller button. The group and action stop
color transitions with reduced motion or `data-dxui-motion="off"`
on an ancestor. For a 0.11.0 source copy, refresh
`input_group.rs` and rebuild Tailwind.

Input Group preserves native input semantics by leaving the actual input element
app-owned. Pair grouped inputs with `Label`; use text or `aria-hidden` for
decorative addons as appropriate. `InputGroupAction` renders a native button
that takes `onclick` and passes through other attributes; icon-only actions
need an `aria-label` from the app.

In the example, pressing Clear empties the search box and disables
the button. The handler uses `onmounted` and `set_focus(true)` to return
focus to the input so you can type again immediately. The handle field
reserves `taken` locally and removes its error as you edit.
