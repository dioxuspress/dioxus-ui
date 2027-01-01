# Aspect Ratio

Aspect Ratio reserves space for an image or video before it loads.
The frame follows the width of its parent.

## Source Copy

```bash
dxui add aspect-ratio
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.13", default-features = false, features = ["aspect-ratio"] }
```

## API Surface

- `AspectRatio`
- `aspect_ratio_class`
- `aspect_ratio_style`

## Crop a square thumbnail

```rust
rsx! {
  figure {
    AspectRatio { ratio: 1.0, class: "rounded-lg",
      img {
        class: "block size-full object-cover",
        src: "/coast.jpg",
        alt: "Striped lighthouse on a rocky cape",
      }
    }
    figcaption { "North coast, sunrise" }
  }
}
```

Replace `/coast.jpg` and its description with your own. Set `ratio`
to width divided by height, for example `4.0 / 3.0`. Omitting it,
passing zero, a negative value, NaN or infinity gives a 16:9 frame.

`size-full` fills both dimensions. `object-cover` keeps the image
in proportion and crops the edges. In the live example the square
keeps the lighthouse and cuts out the sun. Use `object-contain`
to keep the entire image with space around it.

## Accessibility Notes

Describe what is visible in each crop with `alt`. Put the caption
after `AspectRatio` inside the same `figure` so that text can wrap
outside the clipped frame.
