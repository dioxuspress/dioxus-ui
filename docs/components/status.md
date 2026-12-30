# Status

Status is a small colored dot for presence or health, such as online, away,
or an outage.

## Source Copy

```bash
dxui add status
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["status"] }
```

## API Surface

- `Status`
- `StatusVariant`
- `StatusSize`
- `status_class`

```rust
rsx! {
  Status { variant: StatusVariant::Success, label: "Online" }
  span { class: "flex items-center gap-2", Status { variant: StatusVariant::Warning }, "Degraded" }
}
```

`StatusVariant` is `Neutral` (the default), `Primary`, `Success`, `Warning`,
`Info`, or `Destructive`. With the default spacing, `Sm`, `Md` (the default)
and `Lg` measure 0.375, 0.5 and 0.75 rem. They scale with the root font.

## Accessibility Notes

With `label`, Status renders `role="img"` with that `aria-label`. Without a
label it is `aria-hidden`, for a dot beside text that already states the
status. Keep the state visible in text so people can tell the dots apart
without relying on color. If the text repeats an image label exactly,
hide the duplicate from assistive technology (see [RFC 0059](../rfcs/0059-display-components.md)).

Status is static by default. For an optional pulse, pass
`class: "animate-pulse motion-reduce:animate-none in-[[data-dxui-motion=off]]:animate-none"`
so either motion preference stops it.
