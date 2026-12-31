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

Inactive phrases use `aria-hidden="true"`. Select a platform in the
example to hold that phrase with `index: Some(...)`. Auto clears the
selection. The example disables hover pause to keep Auto working
on 0.11.0 after hovering over a pinned phrase. Manual selection
also works with reduced motion.

In the development version, set `interval_ms` to `0` to pause without
losing the current position. Published 0.11.0 treats zero as 2500 ms
and lacks the automatic motion and visibility checks below.

Autoplay pauses on hover by default, while the document is hidden, when the
system requests reduced motion or inside `data-dxui-motion="off"`. It waits a
full interval on resume. The two motion preferences also suppress transitions
on controlled changes. Refresh the `element-id` helper along with an existing
source copy and rebuild your Tailwind CSS.
