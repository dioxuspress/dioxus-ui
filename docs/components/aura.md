# Aura

Aura paints a soft glow behind a card, badge or panel. Switch themes
to compare the four tones and three sizes.

## Source Copy

```bash
dxui add aura
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["aura"] }
```

## API Surface

- `Aura`
- `AuraTone` (`Primary`, `Secondary`, `Accent`, `Destructive`)
- `AuraSize` (`Sm`, `Md`, `Lg`)
- `aura_class`

```rust
rsx! {
  div { class: "p-4",
    Aura { tone: AuraTone::Primary, size: AuraSize::Md,
      p { class: "rounded-lg bg-card p-3 text-card-foreground", "Sunrise 06:24" }
    }
  }
}
```

Start with `Primary` and `Md` for the default glow. The sunrise
example sets `--primary` on one Aura to the theme's `--warning`
color. Sunset uses `Accent` and `Lg` for a broader glow. The
open pier uses `Secondary` and `Sm`. The closed pier uses
`Destructive` and `Md`. Both recipes also use `card`.

On 0.11.0 leave `p-2`, `p-4` or `p-8` around Sm, Md or Lg
respectively. The examples reset the backdrop inset for narrow
containers. In the development version the blur paints outside
the wrapper without increasing the scroll area. Refresh the source
copy and rebuild Tailwind to pick up the new colors and spread.

For adjacent cards, use `isolate [&>*]:isolation-auto` on their
grid. The glows then share a layer behind both cards, so the second
glow cannot tint the first card.

## Accessibility Notes

The glow is static, ignores pointer events and uses `aria-hidden`.
Use an opaque surface under text and state the status in words.
Keep focus outlines clear of any clipping ancestor.
