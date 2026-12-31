use dioxus::prelude::*;
use dioxus_shadcn::{Card, CardBody, CardTitle, Hover3D, Hover3dIntensity};

#[component]
pub fn Hover3dCardDemo(#[props(default)] zh: bool) -> Element {
  rsx! {
    div { class: "flex justify-center px-[min(6%,2rem)] py-4",
      Hover3D {
        intensity: Hover3dIntensity::Default,
        class: "w-72 max-w-full wrap-anywhere",
        Card { class: "rounded-[inherit] border-transparent bg-primary text-primary-foreground",
          CardBody { class: "px-[min(6%,1.5rem)] py-5",
            div { class: "mb-2 grid size-9 grid-cols-3 place-items-center", "aria-hidden": "true",
              for zone in 0..9 {
                span {
                  key: "{zone}",
                  class: if zone == 4 { "size-2 rounded-full border-2 border-current" }
                    else { "size-1 rounded-full bg-current" },
                }
              }
            }
            CardTitle { class: "text-lg leading-tight",
              if zh { "试试倾斜" } else { "Tilt test" }
            }
            p { class: "text-sm",
              if zh { "将指针移向角落，再移回中心。" }
              else { "Move the pointer to a corner, then back to the center." }
            }
          }
        }
      }
    }
  }
}
