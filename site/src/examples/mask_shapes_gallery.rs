use dioxus::prelude::*;
use dioxus_shadcn::{Mask, MaskHalf, MaskShape};

#[component]
pub fn MaskShapesGalleryDemo(#[props(default)] zh: bool) -> Element {
  let shapes = [
    (MaskShape::Circle, "Circle", "圆形"),
    (MaskShape::Square, "Square", "方形"),
    (MaskShape::Diamond, "Diamond", "菱形"),
    (MaskShape::Pentagon, "Pentagon", "五边形"),
    (MaskShape::Hexagon2, "Flat hex", "平顶六边形"),
    (MaskShape::Decagon, "Decagon", "十边形"),
    (MaskShape::Triangle, "Up", "向上"),
    (MaskShape::Triangle2, "Down", "向下"),
    (MaskShape::Triangle3, "Left", "向左"),
    (MaskShape::Triangle4, "Right", "向右"),
  ];
  rsx! {
    div { class: "mx-auto grid w-full max-w-lg grid-cols-[repeat(auto-fit,minmax(min(100%,4.5rem),1fr))] gap-x-2 gap-y-5 text-center text-xs wrap-anywhere [&_figure]:grid [&_figure]:content-start [&_figure]:justify-items-center [&_figure]:gap-2",
      lang: if zh { "zh" } else { "en" },
      for (shape, en, chinese) in shapes {
        figure { key: "{en}",
          Mask { shape, class: "size-12 bg-primary forced-colors:forced-color-adjust-none forced-colors:[background:CanvasText]", "aria-hidden": "true", "" }
          figcaption { if zh { "{chinese}" } else { "{en}" } }
        }
      }
      for (half, label) in [
        (MaskHalf::First, if zh { "前半" } else { "First half" }),
        (MaskHalf::Second, if zh { "后半" } else { "Second half" }),
      ] {
        figure { key: "{label}",
          Mask { shape: MaskShape::Star2, half, class: "size-12 bg-primary/15", "aria-hidden": "true",
            span { class: "block size-full bg-primary forced-colors:forced-color-adjust-none forced-colors:[background:CanvasText]" }
          }
          figcaption { "{label}" }
        }
      }
    }
  }
}
