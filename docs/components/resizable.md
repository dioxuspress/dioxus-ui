# Resizable

Resizable provides controlled panel group, panel, and handle parts. The app
owns the panel sizes in percent; the handle reports keyboard and pointer
resizes as a delta.

## Source Copy

```bash
dxui add resizable
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.12", default-features = false, features = ["resizable"] }
```

## API Surface

- `ResizablePanelGroup`
- `ResizablePanel`
- `ResizableHandle`
- `LayoutOrientation`
- `ResizablePanelState`
- `resizable_clamp`
- `resizable_resize_pair`

## Resizing

`ResizableHandle` takes the size of the panel before it as `value` and its
limits, and reports a delta in percent through `on_resize`. Apply it with
`resizable_resize_pair`:

```rust
let mut panels = use_signal(|| {
  (ResizablePanelState::new(35.0, 20.0, 80.0), ResizablePanelState::new(65.0, 20.0, 80.0))
});

rsx! {
  ResizablePanelGroup {
    class: "h-40 text-sm",
    ResizablePanel { id: "files", class: "@container grid place-items-center", size: panels().0.size,
      span { class: "leading-none @max-[3rem]:[writing-mode:vertical-rl]", "Files" }
    }
    ResizableHandle {
      "aria-controls": "files",
      "aria-label": "Resize the files panel",
      "aria-valuetext": format!("{:.0}%", panels().0.size),
      value: panels().0.size,
      min: 20.0,
      max: 80.0,
      on_resize: move |delta| {
        let (first, second) = panels();
        panels.set(resizable_resize_pair(first, second, delta));
      },
    }
    ResizablePanel { class: "@container grid place-items-center", size: panels().1.size,
      span { class: "leading-none @max-[3rem]:[writing-mode:vertical-rl]", "Editor" }
    }
  }
}
```

Drag the divider or press `Home` and `End`. Each panel has its own
`@container` so only the label in a panel narrower than `3rem` turns
vertical. Give each instance a unique `id` and matching `aria-controls`.

- The handle is a Tab stop unless disabled. In a horizontal group ArrowRight
  and ArrowLeft move it by `step` (default 10); in a vertical group ArrowDown
  and ArrowUp do. Home and End move it to `min` and `max`.
- A primary-button drag captures the pointer and tracks it, measured against
  the handle's parent, so the handle must be a direct child of the group.
  The edge stays under the pointer after a limit stops the resize.
- Pass `on_resize_commit` to hear the clamped final panel size once a pointer
  drag finishes (`pointerup` / `pointercancel`) or a keyboard step changes the
  size, suitable for persisting split layouts or pushing undo entries.
- `aria-valuenow`, `aria-valuemin`, and `aria-valuemax` mirror `value`,
  `min`, and `max`. Pass `aria-controls` with the panel's `id` and an
  `aria-label`.
- A disabled handle reports nothing and leaves the Tab order.
- Touch density reserves 22 CSS pixels on each side of the divider
  for dragging. Leave that space clear of adjacent buttons. In 0.11.0
  the strip scales with text and misses the right half of a vertical
  group's divider. The updated crate and template center the strip
  and keep the line and keyboard outline visible in forced colors.
- Global and element attributes pass through the group, panels, and handle.

## Accessibility Notes

Handles follow the APG window splitter pattern: a focusable separator with
value attributes. `aria-orientation` describes the separator line, so it is
`vertical` between side-by-side panels. Right-to-left groups, keyboard
collapse, and persisted layouts stay with the app.
