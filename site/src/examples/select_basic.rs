use dioxus::prelude::*;
use dioxus_shadcn::{
  Label, Select, SelectContent, SelectGroup, SelectItem, SelectLabel, SelectSeparator,
  SelectTrigger,
};

#[component]
pub fn SelectBasicDemo(#[props(default)] zh: bool) -> Element {
  let mut value = use_signal(|| "banana".to_string());
  let fruits = [
    ("apple", if zh { "苹果" } else { "Apple" }),
    ("banana", if zh { "香蕉" } else { "Banana" }),
    ("cherry", if zh { "樱桃" } else { "Cherry" }),
    ("grape", if zh { "葡萄" } else { "Grape" }),
  ];
  let none = if zh { "不选" } else { "None" };
  let label = fruits.iter().find(|(id, _)| *id == *value.read()).map_or(none, |(_, name)| *name);

  rsx! {
    Select { id: "select-basic-trigger", value: value(), on_value_change: move |next| value.set(next),
      div { class: "grid w-full max-w-xs grid-cols-1 gap-2 px-1",
        Label { r#for: "select-basic-trigger", if zh { "水果" } else { "Fruit" } }
        SelectTrigger {
          class: "focus-visible:outline-hidden focus-visible:ring-[color:var(--dxui-focus,var(--foreground))]",
          span { class: "truncate", "{label}" }
          span {
            "aria-hidden": "true",
            class: "ms-1 size-2 shrink-0 -translate-y-0.5 rotate-45 border-r-2 border-b-2 border-muted-foreground",
          }
        }
      }
      SelectContent {
        SelectGroup {
          SelectLabel { if zh { "水果" } else { "Fruits" } }
          for (id, name) in fruits {
            SelectItem { key: "{id}", value: id, disabled: id == "cherry", "{name}" }
          }
        }
        SelectSeparator {}
        SelectItem { value: "none", "{none}" }
      }
    }
  }
}
