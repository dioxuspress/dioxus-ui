use dioxus::prelude::*;
use dioxus_shadcn::{Card, CardBody, CardTitle, Hover3D, Hover3dIntensity};

#[component]
pub fn Hover3dIntensityDemo(#[props(default)] zh: bool) -> Element {
  let presets = if zh {
    [
      (Hover3dIntensity::Subtle, "轻微", "密集网格"),
      (Hover3dIntensity::Default, "默认", "功能卡片"),
      (Hover3dIntensity::Strong, "强烈", "主视觉展示"),
    ]
  } else {
    [
      (Hover3dIntensity::Subtle, "Subtle", "Dense grids"),
      (Hover3dIntensity::Default, "Default", "Feature cards"),
      (Hover3dIntensity::Strong, "Strong", "Hero images"),
    ]
  };

  rsx! {
    div { class: "@container px-[min(6%,2rem)] py-4",
      div { class: "grid grid-cols-1 justify-items-center gap-4 @min-[32em]:grid-cols-3",
        for (intensity, title, usage) in presets {
          Hover3D {
            key: "{intensity.max_degrees()}",
            intensity,
            class: "w-full max-w-72 wrap-anywhere",
            surface_class: "h-full",
            Card { class: "h-full rounded-[inherit]",
              CardBody { class: "@container px-[min(6%,1.5rem)] py-4",
                svg { class: "w-full max-w-32 text-primary", view_box: "0 0 100 32", "aria-hidden": "true",
                  path { d: "M4 28H96", stroke: "currentColor", stroke_dasharray: "2 3", opacity: "0.4" }
                  g { transform: "rotate(-{intensity.max_degrees()} 4 28)",
                    path { d: "M4 28H96", stroke: "currentColor", stroke_width: "2" }
                    circle { cx: "96", cy: "28", r: "3", fill: "currentColor" }
                  }
                }
                CardTitle { class: "flex flex-wrap items-baseline gap-x-2 text-base leading-snug @max-[7em]:flex-col",
                  "{title}"
                  span { class: "font-mono font-normal", "{intensity.max_degrees()}°" }
                }
                p { class: "text-sm text-muted-foreground", "{usage}" }
              }
            }
          }
        }
      }
    }
  }
}
