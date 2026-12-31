use dioxus::prelude::*;
use dioxus_shadcn::{Avatar, AvatarFallback, AvatarShape, AvatarSize};

#[component]
pub fn AvatarSizesDemo(#[props(default)] zh: bool) -> Element {
  let sizes = [AvatarSize::Xs, AvatarSize::Sm, AvatarSize::Md, AvatarSize::Lg, AvatarSize::Xl];
  let labels =
    if zh { ["特小", "小", "中", "大", "特大"] } else { ["XS", "Sm", "Md", "Lg", "XL"] };

  rsx! {
    div { class: "flex flex-wrap items-stretch justify-center gap-3",
      lang: if zh { "zh" } else { "en" },
      for (size, label) in sizes.into_iter().zip(labels) {
        figure { key: "{label}", class: "grid grid-rows-[1fr_1fr_auto] place-items-center gap-3",
          for shape in [AvatarShape::Circle, AvatarShape::Square] {
            div { key: "{shape:?}", "aria-hidden": "true",
              Avatar { size, shape, class: if size == AvatarSize::Xs { "[&>span]:text-[0.625rem]" } else { "" },
                AvatarFallback {
                  class: if shape == AvatarShape::Circle { "bg-primary text-primary-foreground" }
                    else { "bg-secondary text-secondary-foreground" },
                  if zh { "陈" } else { "M" }
                }
              }
            }
          }
          figcaption { class: "text-xs font-medium text-muted-foreground", "{label}" }
        }
      }
    }
  }
}
