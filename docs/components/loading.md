# Loading

Loading renders animated status indicators across spinner, dots, ring, ball, bars, and infinity styles without JavaScript evaluation.

## Source Copy

```bash
dxui add loading
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["loading"] }
```

## API Surface

- `Loading`
- `LoadingVariant` (`Spinner`, `Dots`, `Ring`, `Ball`, `Bars`, `Infinity`)
- `LoadingSize` (`Xs`, `Sm`, `Md`, `Lg`, `Xl`)
- `loading_class`

```rust
rsx! {
  Loading { variant: LoadingVariant::Dots, size: LoadingSize::Lg, class: "text-primary" }
}
```

## Accessibility Notes

In the development version all six variants, Spinner, Skeleton and Sonner's
loading dot stop moving under reduced motion or inside
`data-dxui-motion="off"`. Keep a visible message such as “Saving changes”
alongside the indicator. The accessible status remains available at rest.

`Loading` exposes `role="status"` and an `aria-label` (default `"Loading"`), while marking internal decorative animation nodes `aria-hidden="true"`.
