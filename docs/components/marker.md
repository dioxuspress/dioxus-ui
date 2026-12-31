# Marker

Marker provides inline status, bordered row, and labeled separator layouts for
message or activity interfaces.

## Source Copy

```bash
dxui add marker
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.12", default-features = false, features = ["marker"] }
```

## API Surface

- `Marker`
- `MarkerIcon`
- `MarkerContent`
- `MarkerVariant`
- `marker_class`
- `marker_icon_class`
- `marker_content_class`

## Wrapping messages

`MarkerContent` truncates a single line by default. When the whole message
matters, allow wrapping and give long names a place to break.

```rust
rsx! {
  Marker {
    MarkerContent { class: "whitespace-normal wrap-anywhere", "Ada joined the conversation" }
  }
}
```

The [live example](../../site/src/examples/marker_variants.rs) also moves
the icon above the message in containers narrower than 10 em.

## Accessibility Notes

`MarkerIcon` is decorative by default. Pass `decorative: false` only when the
icon has app-provided accessible meaning.

For streaming, progress, or async status, apps should explicitly set status or
live-region semantics where needed. Marker does not announce updates by itself.

## Ownership Boundaries

Marker owns inline status, bordered row, and separator styling. Search indexing,
citation resolution, tool execution state, transcript compaction, and popover
details remain app-owned.
