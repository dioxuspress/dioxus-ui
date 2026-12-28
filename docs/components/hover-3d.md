# Hover 3d

Hover 3D tilts a surface as the pointer moves across a three-by-three
grid. Move back to the center or leave the card to level it.

## Source Copy

```bash
dxui add hover-3d
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["hover-3d"] }
```

## API Surface

- `Hover3D`
- `Hover3dIntensity` (`Subtle`, `Default`, `Strong`)
- `hover_3d_class`
- `hover_3d_surface_class`
- `hover_3d_transform`

```rust
rsx! {
  div { class: "p-4",
    Hover3D { class: "w-72 max-w-full wrap-anywhere",
      p { class: "bg-card p-4 text-card-foreground", "Move from the center to a corner." }
    }
  }
}
```

The maximum angle on each axis is 5° for `Subtle`, 10° for `Default`
and 15° for `Strong`. Set `shine: false` to hide the highlight.
Leave space around the wrapper for the tilted corners. Keep
`max-w-full wrap-anywhere` on 0.11.0. The development version
includes both classes by default.

## Accessibility Notes

On 0.11.0 a mouse grid covers the child. Use static content and
keep controls outside the wrapper. The development version lets
links and buttons receive pointer and keyboard input directly.
Touch skips tilt. System reduced motion or an ancestor with
`data-dxui-motion="off"` suppresses both tilt and shine in that version.
