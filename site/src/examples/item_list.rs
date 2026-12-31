use dioxus::prelude::*;
use dioxus_shadcn::{
  Button, ButtonSize, ButtonVariant, Item, ItemActions, ItemContent, ItemDescription, ItemMedia,
  ItemTitle,
};

const PEOPLE: [(&str, &str, &str, &str); 3] = [
  ("AL", "Ada Lovelace", "艾达·洛夫莱斯", "ada@example.com"),
  ("GH", "Grace Hopper", "格蕾丝·霍珀", "grace@example.com"),
  ("AT", "Alan Turing", "艾伦·图灵", "alan@example.com"),
];

#[component]
pub fn ItemListDemo(#[props(default)] zh: bool) -> Element {
  let mut favorites = use_signal(|| [false, true, false]);

  rsx! {
    ul {
      class: "@container mx-auto grid w-full max-w-md grid-cols-1 gap-1",
      lang: if zh { "zh" } else { "en" },
      "aria-label": if zh { "联系人" } else { "Contacts" },
      for (index, (initials, en, cn, email)) in PEOPLE.into_iter().enumerate() {
        li { key: "{email}",
          Item {
            selected: favorites()[index],
            class: "flex-wrap items-center gap-2 p-2 wrap-anywhere",
            ItemMedia {
              span {
                "aria-hidden": "true",
                class: "flex size-8 items-center justify-center rounded-full bg-primary text-xs font-medium text-primary-foreground",
                "{initials}"
              }
            }
            ItemContent { class: "basis-36 @max-[16rem]:order-last @max-[16rem]:basis-full",
              ItemTitle { class: "whitespace-normal", if zh { "{cn}" } else { "{en}" } }
              ItemDescription { class: "line-clamp-none", span { dir: "ltr", "{email}" } }
            }
            ItemActions { class: "ms-auto rtl:ml-0",
              Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Icon,
                class: "min-w-[48px] hover:bg-primary/10 focus-visible:outline-hidden",
                "aria-label": if zh { "收藏{cn}" } else { "Favorite {en}" },
                "aria-pressed": favorites()[index].to_string(),
                onclick: move |_| favorites.write()[index] ^= true,
                svg {
                  class: "size-5",
                  "aria-hidden": "true",
                  view_box: "0 0 24 24",
                  fill: if favorites()[index] { "currentColor" } else { "none" },
                  stroke: "currentColor",
                  stroke_width: "1.75",
                  stroke_linejoin: "round",
                  path { d: "M12 2.5l3 6.2 6.8 1-4.9 4.8 1.2 6.8-6.1-3.2-6.1 3.2 1.2-6.8-4.9-4.8 6.8-1z" }
                }
              }
            }
          }
        }
      }
    }
  }
}
