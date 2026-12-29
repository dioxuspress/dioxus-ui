# Text Rotate

Text Rotate cycles vertically through a list of phrases with slide-and-fade transitions, pausing on hover by default.

## Source Copy

```bash
dxui add text-rotate
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["text-rotate"] }
```

## API Surface

- `TextRotate`
- `text_rotate_class`

```rust
rsx! {
  h2 { class: "text-2xl font-bold",
    "Build "
    TextRotate {
      class: "text-primary",
      items: vec!["faster".to_string(), "safer".to_string(), "accessible".to_string()],
    }
    " apps"
  }
}
```

## Accessibility Notes

In the development version all phrases wrap within the available
width and share the height of the tallest phrase. Allow the heading
to grow when readers enlarge text.

Inactive phrases use `aria-hidden="true"`. Set `index: Some(...)` to control
the active phrase. Use a button to set `interval_ms` to `0` to pause without
losing the current position. Previously zero fell back to 2500 ms.

Autoplay pauses on hover by default, while the document is hidden, when the
system requests reduced motion or inside `data-dxui-motion="off"`. It waits a
full interval on resume. The two motion preferences also suppress transitions
on controlled changes. Refresh the `element-id` helper along with an existing
source copy and rebuild your Tailwind CSS.
