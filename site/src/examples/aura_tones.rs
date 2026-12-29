use dioxus::prelude::*;
use dioxus_shadcn::{Aura, AuraSize, AuraTone, Card, CardBody, CardTitle};

#[component]
pub fn AuraTonesDemo(#[props(default)] zh: bool) -> Element {
  let piers = [
    (
      AuraTone::Secondary,
      AuraSize::Sm,
      if zh { "东码头" } else { "East pier" },
      if zh { "开放" } else { "Open" },
    ),
    (
      AuraTone::Destructive,
      AuraSize::Md,
      if zh { "西码头" } else { "West pier" },
      if zh { "关闭" } else { "Closed" },
    ),
  ];
  rsx! {
    div { class: "@container mx-auto w-full max-w-2xl wrap-anywhere", lang: if zh { "zh" } else { "en" },
      // Keep the 0.11.0 backdrop inside the same bounds as the current one.
      div { class: "isolate grid grid-cols-1 gap-8 px-[min(6%,2rem)] py-6 @[32em]:grid-cols-2 @[32em]:gap-12 [&>*]:isolation-auto [&>*>[aria-hidden]]:inset-0",
        for (tone, size, pier, status) in piers {
          Aura { key: "{pier}", tone, size,
            Card {
              CardBody { class: "px-[min(8%,1.5rem)] py-4",
                CardTitle { class: "text-base leading-snug", "{pier}" }
                p { class: "flex items-center gap-2 text-sm",
                  span {
                    class: if tone == AuraTone::Secondary { "size-2 shrink-0 rounded-full bg-success" }
                      else { "size-2 shrink-0 rounded-sm bg-destructive" },
                    "aria-hidden": "true",
                  }
                  "{status}"
                }
              }
            }
          }
        }
      }
    }
  }
}
