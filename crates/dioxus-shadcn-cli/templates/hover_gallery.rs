//! HoverGallery: switches between multiple images as the pointer moves across horizontal zones.

use dioxus::prelude::*;
use super::utils::{classes, merge_classes};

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
