# Toolbar

Toolbar groups related action and toggle buttons behind a single roving Tab
stop with arrow-key navigation, RTL mirroring, and perpendicular semantic
separators.

## Source Copy

```bash
dxui add toolbar
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.13", default-features = false, features = ["toolbar"] }
```

## API Surface

- `Toolbar`
- `ToolbarGroup`
- `ToolbarButton`
- `ToolbarToggle`
- `ToolbarSeparator`
- `toolbar_class`
- `toolbar_group_class`
- `toolbar_button_class`
- `toolbar_separator_class`
- `NavigationOrientation`

```rust
let mut grid = use_signal(|| true);

rsx! {
  Toolbar { "aria-label": "Canvas controls",
    ToolbarGroup { "aria-label": "History",
      ToolbarButton { "Undo" }
      ToolbarButton { "Redo" }
    }
    ToolbarSeparator {}
    ToolbarGroup { "aria-label": "View",
      ToolbarToggle {
        pressed: grid(),
        onclick: move |_| grid.set(!grid()),
        "Grid"
      }
      ToolbarButton { "Fit" }
    }
  }
}
```

`Toolbar` defaults to `NavigationOrientation::Horizontal`. The row wraps
at the available width. Set `class: "flex-wrap"` on a group that can
exceed that width. `looping` controls whether the arrow keys wrap at
the first and last enabled items (default `true`). Use `ToolbarButton` for one-shot
actions (Undo, Zoom, Fit) and `ToolbarToggle` for stateful toggles (Grid,
Bold). `ToolbarSeparator` automatically adopts the perpendicular axis
(`aria-orientation="vertical"` in a horizontal toolbar, `"horizontal"` in a
vertical toolbar). All parts forward `..attributes`.

## Accessibility Notes

In forced colors the next release outlines the button with keyboard
focus. Each pressed toggle keeps a short line below its label or
icon, even when focus moves to another action. This line uses
`::before` and leaves `::after` for the Touch target.

In Touch density, action and toggle buttons have a 44 px minimum
target. The next release uses a centered `::after` on a relatively
positioned button to include the corners. Keep custom decorations on
a child. On 0.11.0 leave extra width for short labels.

`Toolbar` renders `role="toolbar"` with `aria-orientation`, exposing one Tab
stop across all enabled `ToolbarButton` and `ToolbarToggle` items via the
roving group runtime (`ArrowRight`/`ArrowLeft` in horizontal mode mirrored in
RTL, `ArrowDown`/`ArrowUp` in vertical mode, plus `Home`/`End`). Action buttons
deliberately omit `aria-pressed`, while toggle buttons expose
`aria-pressed="true|false"`. Name the toolbar and any `ToolbarGroup` with
`aria-label` or `aria-labelledby`
([RFC 0040](../rfcs/0040-composite-widget-names.md),
[RFC 0086](../rfcs/0086-color-picker-and-toolbar-workbench-primitives.md)).
