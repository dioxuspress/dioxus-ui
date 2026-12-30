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
let mut result = use_signal(|| "Nothing yet");

rsx! {
  p { role: "status", "{result}" }
  Fab {
    fixed: false,
    "aria-label": "Create",
    icon: rsx! { span { aria_hidden: "true", "+" } },
    FabAction {
      label: "Photo",
      onclick: move |_| result.set("Photo created"),
      "P"
    }
    FabAction {
      label: "Note",
      onclick: move |_| result.set("Note created"),
      "N"
    }
  }
}
```

By default the button sits above the home indicator at the bottom
right in LTR and bottom left in RTL. The example sets `fixed: false`
to keep it in the document flow. `icon` is the trigger content.

For a single action, omit the children and set `onclick` on `Fab`.
Adding `FabAction` children makes the trigger toggle the actions
above it. Selecting an action runs its `onclick` and requests a close.

The dial starts closed. Set `default_open` to start it open or
use `open` and `on_open_change` to control it. Both modes report
requests to `on_open_change`. See
[RFC 0077](../rfcs/0077-component-owned-state.md).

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
selecting an action can leave focus on the document body. The live
example explicitly focuses the trigger for compatibility with that
version.
