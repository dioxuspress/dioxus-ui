# Spinner

Spinner provides a compact loading status indicator.

## Source Copy

```bash
dxui add spinner
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["spinner"] }
```

## API Surface

- `Spinner`
- `SpinnerSize`
- `spinner_class`

With the default spacing, `Sm`, `Md` and `Lg` measure 1, 1.25 and 1.5 rem.

```rust
rsx! {
  span { class: "inline-flex items-center gap-2 motion-reduce:**:animate-none in-[[data-dxui-motion=off]]:**:animate-none",
    Spinner { label: "Saving" }
    span { aria_hidden: "true", "Saving" }
  }
}
```

## Accessibility Notes

Spinner renders with `role="status"` and an accessible label. Keep the default
label for generic loading states, or pass a more specific label when the
surrounding UI has multiple asynchronous regions.

The visible text repeats the status name, so only the duplicate is hidden
from assistive technology. Keep the two motion classes on the wrapper for
0.11.0. The development version includes them on the indicator itself.
