//! HoverGallery: switches between multiple images as the pointer moves across horizontal zones.

use dioxus::prelude::*;
use dioxus_shadcn_core::{classes, merge_classes};

/// Single image entry in a `HoverGallery`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HoverGalleryImage {
  /// Image URL.
  pub src: String,
  /// Accessible alternative text for the image.
  pub alt: String,
}

impl HoverGalleryImage {
  /// Creates a new gallery image entry.
  pub fn new(src: impl Into<String>, alt: impl Into<String>) -> Self {
    Self { src: src.into(), alt: alt.into() }
  }
}

const HOVER_GALLERY_BASE_CLASS: &str =
  "group relative grid overflow-hidden rounded-lg bg-muted select-none";

/// Classes for the `HoverGallery` container.
pub fn hover_gallery_class(class: &str) -> String {
  merge_classes(classes([Some(HOVER_GALLERY_BASE_CLASS)]), class)
}

/// Focus or activate a zone to select an image. Hovering previews another
/// image until the pointer leaves the gallery.
#[component]
pub fn HoverGallery(
  images: Vec<HoverGalleryImage>,
  #[props(default = true)] show_indicators: bool,
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
  let mut selected = use_signal(|| 0usize);
  let mut preview = use_signal(|| None);
  let mut select = move |idx| {
    selected.set(idx);
    preview.set(None);
  };
  let total = images.len();
  let current = preview().unwrap_or(selected()).min(total.saturating_sub(1));
  let class = hover_gallery_class(&class);

  rsx! {
    div {
      class,
      "data-active-index": "{current}",
      onmouseleave: move |_| preview.set(None),
      ..attributes,
      for (idx, image) in images.iter().enumerate() {
        img {
          key: "{idx}",
          src: "{image.src}",
          alt: "{image.alt}",
          "aria-hidden": (idx != current).to_string(),
          class: "col-start-1 row-start-1 size-full object-cover aria-hidden:opacity-0 transition-opacity duration-200 motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none",
        }
      }
      if total > 1 {
        div {
          class: "absolute inset-0 z-10 flex",
          for (idx, image) in images.iter().enumerate() {
            button {
              key: "zone-{idx}",
              r#type: "button",
              class: "h-full flex-1 cursor-pointer bg-transparent focus-visible:outline-2 focus-visible:-outline-offset-3 focus-visible:outline-background focus-visible:inset-ring-4 focus-visible:inset-ring-foreground forced-colors:focus-visible:outline-[Highlight]",
              "aria-label": match image.alt.trim() {
                "" => format!("Show image {} of {total}", idx + 1),
                alt => format!("{alt} ({}/{total})", idx + 1),
              },
              "aria-pressed": (idx == current).to_string(),
              onmouseenter: move |_| preview.set(Some(idx)),
              onfocus: move |_| select(idx),
              onclick: move |_| select(idx),
            }
          }
        }
      }
      if show_indicators && total > 1 {
        div {
          class: "pointer-events-none absolute inset-x-2 bottom-2 z-20 flex items-center gap-1",
          "aria-hidden": "true",
          for idx in 0..total {
            span {
              key: "ind-{idx}",
              class: if idx == current {
                "h-[6px] flex-1 rounded-full border border-foreground bg-background forced-colors:[background-color:ButtonText]"
              } else {
                "h-[3px] flex-1 rounded-full bg-foreground/60 ring-1 ring-background/60 forced-colors:border"
              },
            }
          }
        }
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use dioxus_ssr::render_element;

  #[test]
  fn hover_gallery_renders_images_and_zones() {
    let images = vec![
      HoverGalleryImage::new("/a.jpg", "Front"),
      HoverGalleryImage::new("/b.jpg", "Side"),
      HoverGalleryImage::new("/c.jpg", "Back"),
    ];
    let html = render_element(rsx! {
      HoverGallery { images, class: "aspect-square w-64" }
    });
    assert!(html.contains("data-active-index=\"0\""));
    assert!(html.contains("aria-label=\"Side (2/3)\""));
    assert_eq!(html.matches("aria-pressed=\"true\"").count(), 1);
    assert_eq!(html.matches("aria-hidden=\"false\"").count(), 1);
    assert_eq!(html.matches("<img ").count(), 3);
    assert_eq!(html.matches("aria-hidden=\"true\"").count(), 3);
    assert_eq!(html.matches("focus-visible:outline-2").count(), 3);
    assert_eq!(html.matches("motion-reduce:transition-none").count(), 3);
    assert_eq!(html.matches("in-[[data-dxui-motion=off]]:transition-none").count(), 3);
  }

  #[test]
  fn zones_distinguish_repeated_and_blank_alternatives_without_indicators() {
    let images = vec![
      HoverGalleryImage::new("/a.jpg", "正面"),
      HoverGalleryImage::new("/a.jpg", "正面"),
      HoverGalleryImage::new("/b.jpg", "  "),
    ];
    let html = render_element(rsx! {
      HoverGallery { images, show_indicators: false, class: "rounded-none", id: "product" }
    });
    assert!(html.contains("id=\"product\""));
    assert!(html.contains("rounded-none"));
    assert!(!html.contains("rounded-lg"));
    assert!(!html.contains("<span"));
    assert_eq!(html.matches("aria-hidden=\"true\"").count(), 2);
    assert!(html.contains("aria-label=\"正面 (1/3)\""));
    assert!(html.contains("aria-label=\"正面 (2/3)\""));
    assert!(html.contains("aria-label=\"Show image 3 of 3\""));
  }

  #[test]
  fn empty_and_single_image_galleries_have_no_controls() {
    for images in [vec![], vec![HoverGalleryImage::new("/a.jpg", "Front")]] {
      let total = images.len();
      let html = render_element(rsx! { HoverGallery { images } });
      assert!(html.contains("data-active-index=\"0\""));
      assert_eq!(html.matches("<img ").count(), total);
      assert!(!html.contains("aria-hidden=\"true\""));
      assert!(!html.contains("<button"));
      assert!(!html.contains("<span"));
    }
  }
}
