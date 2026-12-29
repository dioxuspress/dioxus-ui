use dioxus::prelude::*;
use dioxus_shadcn::{Mask, MaskHalf, MaskShape};

#[component]
pub fn MaskShapesDemo(#[props(default)] zh: bool) -> Element {
  let shapes = [
    (MaskShape::Squircle, if zh { "方圆形" } else { "Squircle" }),
    (MaskShape::Heart, if zh { "心形" } else { "Heart" }),
    (MaskShape::Hexagon, if zh { "六边形" } else { "Hexagon" }),
    (MaskShape::Star2, if zh { "星形" } else { "Star" }),
    (MaskShape::Star, if zh { "半星" } else { "Half star" }),
  ];
  rsx! {
    div { class: "flex flex-wrap justify-center gap-4", lang: if zh { "zh" } else { "en" },
      for (shape, label) in shapes {
        figure { key: "{label}", class: "grid w-16 justify-items-center gap-2 text-center",
          Mask {
            shape,
            half: if shape == MaskShape::Star { MaskHalf::First } else { MaskHalf::None },
            class: "size-16 bg-primary/15",
            "aria-hidden": "true",
            span { class: "block size-full bg-primary bg-linear-to-br from-primary via-primary to-info forced-colors:forced-color-adjust-none forced-colors:[background:CanvasText]" }
          }
          figcaption { class: "text-xs font-medium wrap-anywhere", "{label}" }
        }
      }
    }
  }
}
