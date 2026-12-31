use dioxus::prelude::*;
use dioxus_shadcn::{Aura, AuraSize, AuraTone, Card, CardBody, CardTitle};

#[component]
pub fn AuraSpotlightDemo(#[props(default)] zh: bool) -> Element {
  let times = [
    (AuraTone::Primary, AuraSize::Md, if zh { "日出" } else { "Sunrise" }, "06:24"),
    (AuraTone::Accent, AuraSize::Lg, if zh { "日落" } else { "Sunset" }, "19:08"),
  ];
  rsx! {
    div { class: "@container mx-auto w-full max-w-2xl wrap-anywhere", lang: if zh { "zh" } else { "en" },
      // Keep the 0.11.0 backdrop inside the same bounds as the current one.
      div { class: "isolate grid grid-cols-1 gap-8 px-[min(6%,2rem)] py-6 @[32em]:grid-cols-2 @[32em]:gap-12 [&>*]:isolation-auto [&>*>[aria-hidden]]:inset-0",
        for (tone, size, label, at) in times {
          Aura {
            key: "{at}", tone, size,
            class: if tone == AuraTone::Primary { "[--primary:var(--warning)] [--accent:var(--chart-1)]" }
              else { "[--primary:var(--chart-3)] [--accent:var(--info)]" },
            Card {
              CardBody { class: "flex-row flex-wrap items-center justify-between gap-3 px-[min(8%,1.5rem)] py-5",
                div {
                  CardTitle { class: "text-sm font-medium leading-snug text-muted-foreground", "{label}" }
                  time { class: "mt-1 block text-lg font-semibold tabular-nums @[12em]:text-3xl",
                    datetime: at, "{at}"
                  }
                }
                svg {
                  class: "w-16 max-w-full", view_box: "0 0 72 48", fill: "none", "aria-hidden": "true",
                  if tone == AuraTone::Primary {
                    path { class: "fill-warning", d: "M18 32a18 18 0 0 1 36 0Z" }
                    path { d: "M36 4v4M16 12l3 3M56 12l-3 3M9 23l4 1M63 23l-4 1",
                      stroke: "currentColor", stroke_width: "2", stroke_linecap: "round" }
                  } else {
                    path { class: "fill-info", d: "M18 32a20 20 0 0 1 36 0Z" }
                  }
                  path { d: "M3 32h66M15 38h42M28 44h16", stroke: "currentColor",
                    stroke_width: "2", stroke_linecap: "round" }
                }
              }
            }
          }
        }
      }
    }
  }
}
