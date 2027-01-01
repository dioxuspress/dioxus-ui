# Hover Gallery

Show several angles of one product in the same space. Move the pointer
across the image to preview each angle. Click, tap or press Tab to select one.

## Source Copy

```bash
dxui add hover-gallery
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.13", default-features = false, features = ["hover-gallery"] }
```

## API Surface

- `HoverGallery`
- `HoverGalleryImage`
- `hover_gallery_class`

```rust
rsx! {
  HoverGallery {
    class: "aspect-4/3 w-full max-w-sm",
    images: vec![
      HoverGalleryImage::new("/camera-front.jpg", "Camera front and lens"),
      HoverGalleryImage::new("/camera-top.jpg", "Camera top and shutter button"),
      HoverGalleryImage::new("/camera-back.jpg", "Camera back and display"),
    ],
  }
}
```

## Select a view

Tab to the second image, then hover over the third zone. When the pointer
leaves the gallery, the second image returns. Zones follow the reading
direction. The live example includes three camera illustrations. Replace
the paths and descriptions above with your own photos and alternative text.

## Accessibility Notes

Each zone is a native button. The current source names it with the image
description and position. Only the displayed image is exposed to assistive
technology. Its button has `aria-pressed="true"`. Use `show_indicators: false`
to hide the bars while keeping the controls. Images switch instantly with
reduced motion or `data-dxui-motion="off"` on an ancestor.

Published 0.11.0 uses English numbered button names and returns to the
first image on pointer exit. The example adds focus, inactive image and
reduced motion styles for that version.
