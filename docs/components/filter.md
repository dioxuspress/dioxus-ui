# Filter

Filter renders a pill-based radio group with an automatic reset button (`×`) whenever a non-empty option is selected.

## Source Copy

```bash
dxui add filter
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["filter"] }
```

## API Surface

- `Filter`
- `FilterOption`
- `filter_class`
- `filter_item_class`
- `filter_reset_class`

```rust
let mut selected = use_signal(|| "rust".to_string());

rsx! {
  Filter {
    label: Some("Filter by topic".to_string()),
    reset_aria_label: "Clear filter",
    options: vec![
      FilterOption::new("rust", "Rust"),
      FilterOption::new("wasm", "WASM"),
      FilterOption::new("ssr", "SSR"),
    ],
    value: Some(selected()),
    on_change: move |next| selected.set(next),
  }
}
```

## Accessibility Notes

Give the group a `label` and translate `reset_aria_label`. Use distinct
option values. Clearing sends an empty string to `on_change`. Set
`default_value` for an initial selection or pass `value` to control it.

In the development version, Tab reaches the checked option or the
first one. The clear button has its own Tab stop. Arrows wrap and
select, with Left and Right reversed in RTL. Home and End select
the first and last options. Clearing from the keyboard returns focus
to the first option unless the app moves it elsewhere.

In 0.11.0, Tab visits every option. Press Space to select. Clearing
can leave focus on the page body. When updating a source copy, refresh
`filter.rs` and `roving_group.rs` together, add the script dependencies
from `dxui add filter` and rebuild Tailwind.
