# Hover 3d

Hover 3D wraps card or showcase content in a 3D perspective container that tilts smoothly toward whichever of the 9 pointer zones is hovered.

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
  Hover3D { intensity: Hover3dIntensity::Default, class: "w-72",
    Card {
      CardBody {
        CardTitle { "3D Tilt Card" }
        p { "Move your pointer across the surface." }
      }
    }
  }
}
```

## Accessibility Notes

In the development version pointer movement over the wrapper selects one of
nine zones. Links and buttons inside the card receive pointer and keyboard
input directly. Touch skips tilt. System reduced motion or an ancestor with
`data-dxui-motion="off"` suppresses both tilt and shine.
