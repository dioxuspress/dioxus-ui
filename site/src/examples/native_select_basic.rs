use dioxus::prelude::*;
use dioxus_shadcn::{Label, NativeSelect, NativeSelectGroup, NativeSelectOption};

#[component]
pub fn NativeSelectBasicDemo(#[props(default)] zh: bool) -> Element {
  let mut timezone = use_signal(|| "utc".to_string());
  let groups = [
    (if zh { "美洲" } else { "Americas" }, [
      ("new-york", if zh { "纽约" } else { "New York" }),
      ("sao-paulo", if zh { "圣保罗" } else { "São Paulo" }),
    ]),
    (if zh { "亚洲" } else { "Asia" }, [
      ("tokyo", if zh { "东京" } else { "Tokyo" }),
      ("shanghai", if zh { "上海" } else { "Shanghai" }),
    ]),
  ];
  let city = groups
    .iter()
    .flat_map(|(_, cities)| cities)
    .find(|(id, _)| *id == *timezone.read())
    .map_or("UTC", |(_, city)| *city);

  rsx! {
    div { class: "grid w-full max-w-xs grid-cols-1 gap-2 px-1",
      Label { r#for: "native-select-basic", if zh { "时区" } else { "Time zone" } }
      NativeSelect {
        id: "native-select-basic",
        name: "timezone",
        // The 0.11.0 picker needs an outline in WebKit and forced colors.
        class: "focus-visible:ring-0 focus-visible:outline-solid focus-visible:outline-2 focus-visible:outline-[color:var(--dxui-focus,var(--foreground))] focus-visible:transition-none forced-colors:focus-visible:outline-offset-2",
        on_value_change: move |value| timezone.set(value),
        NativeSelectOption { value: "utc", selected: *timezone.read() == "utc", "UTC" }
        for (group, cities) in groups {
          NativeSelectGroup { key: "{cities[0].0}", label: group,
            for (id, label) in cities {
              NativeSelectOption { key: "{id}", value: id, selected: *timezone.read() == id, disabled: id == "shanghai",
                "{label}"
              }
            }
          }
        }
      }
      p { role: "status", class: "text-sm wrap-anywhere text-muted-foreground",
        if zh { "已选择{city}" } else { "Selected {city}" }
      }
    }
  }
}
