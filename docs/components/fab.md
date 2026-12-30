# Fab

Fab is a floating action button for a screen's main action, and can open a
speed dial of related actions.

## Source Copy

```bash
dxui add fab
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["fab"] }
```

## API Surface

- `Fab`
- `FabAction`
- `fab_class`
- `fab_action_class`

```rust
rsx! {
  // A plain button.
  Fab { "aria-label": "Compose", icon: rsx! { PlusIcon {} }, onclick: move |_| compose() }

  // A speed dial.
  Fab {
    "aria-label": "Create",
    icon: rsx! { PlusIcon {} },
    FabAction { label: "Photo", onclick: move |_| take_photo(), CameraIcon {} }
    FabAction { label: "Note", onclick: move |_| new_note(), NoteIcon {} }
  }
}
```

The button is fixed to the bottom inline-end corner, above the home
indicator; `fixed: false` keeps it in the flow. Without children it is a
plain button and `onclick` runs. With `FabAction` children it is a speed dial
that owns whether it is open (see
[RFC 0077](../rfcs/0077-component-owned-state.md)): a press toggles it, the
actions stack above the button while open, and an action's press runs its
`onclick` and closes the dial. Pass `open` and `on_open_change` to control
it, or `default_open` to start it open; `on_open_change` hears every change.
`icon` is the button's content.

## Accessibility Notes

Name the trigger with `aria-label` and hide decorative icons from
assistive technology. The trigger exposes `aria-expanded` and
`aria-controls`. Press Enter or Space to open the dial, then Tab to
reach the actions in source order. The visible `label` names each
action. Escape closes the dial. Closed actions leave the tab order.

In the development version, closing the dial returns focus to the
trigger if an action still has focus. An action can focus another
control, such as a note editor. A controlled dial that stays open
keeps focus on the action. In 0.11.0 Escape returns focus, but
selecting an action can leave focus on the document body.
