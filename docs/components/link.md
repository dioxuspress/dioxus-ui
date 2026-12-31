# Link

Link renders styled anchor elements with semantic color variants, underline modes, and automatic unsafe URL filtering.

## Source Copy

```bash
dxui add link
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["link"] }
```

## API Surface

- `Link`
- `LinkVariant` (`Default`, `Primary`, `Secondary`, `Accent`, `Neutral`, `Muted`, `Success`, `Warning`, `Destructive`)
- `LinkUnderline` (`Always`, `Hover`, `None`)
- `link_class`

## Choose an underline

Use `Always` in running text. Tab to **Badge styles** in the example.
Its `Hover` underline appears on keyboard focus as well as mouse hover.
**Status indicators** uses `None` and an arrow to identify the link.
The variant names above the links are the Rust enum values.

The eight guide links use absolute URLs so they still work when you
copy the example into your app. They keep the selected language.
Replace them with your own URLs. For a new tab, tell the reader in
the link text.

```rust
rsx! {
  Link {
    href: "https://dioxuspress.dev",
    variant: LinkVariant::Primary,
    external: true,
    "DioxusPress (new tab)"
  }
}
```

## Accessibility Notes

`Link` renders a native `<a>`. A blocked scheme such as `javascript:`
or `data:` leaves the anchor without an `href`. Setting `external: true`
adds `target="_blank"` and `rel="noopener noreferrer"`.

The current source tints text with the page foreground and gives
keyboard focus an outline. The example includes contrast and focus
overrides for 0.11.0. If you override the colors or use a different
background, check both normal and hover contrast on that surface.
