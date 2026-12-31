use dioxus::prelude::*;
use dioxus_shadcn::{
  Combobox, ComboboxContent, ComboboxGroup, ComboboxItem, ComboboxList, ComboboxTrigger,
  ComboboxValue, Label,
};

const MODELS: [(&str, &str, &str); 6] = [
  ("Reasoning", "r1", "DeepSeek R1"),
  ("Reasoning", "o3", "OpenAI o3"),
  ("General", "gemini", "Gemini 2.5 Pro"),
  ("General", "claude", "Claude Sonnet"),
  ("Edge", "qwen", "Qwen 3 8B"),
  ("Edge", "gemma", "Gemma 3 12B"),
];

#[component]
pub fn ComboboxGroupsDemo(#[props(default)] zh: bool) -> Element {
  let mut selected = use_signal(|| "gemini".to_string());
  let prompt = if zh { "选择模型" } else { "Select a model" };
  let selected_label =
    MODELS.iter().find(|(_, id, _)| *id == *selected.read()).map_or(prompt, |(_, _, label)| *label);

  rsx! {
    div { class: "grid w-full max-w-xs grid-cols-1 gap-2 px-1",
      Label { r#for: "combobox-groups-trigger", if zh { "默认模型" } else { "Default model" } }
      Combobox {
        id: "combobox-groups-trigger",
        value: Some(selected()),
        on_value_change: move |next| selected.set(next),
        ComboboxTrigger {
          class: "focus-visible:outline-hidden focus-visible:ring-[color:var(--dxui-focus,var(--foreground))]",
          ComboboxValue { "{selected_label}" }
          span {
            "aria-hidden": "true",
            class: "ms-1 size-2 shrink-0 -translate-y-0.5 rotate-45 border-r-2 border-b-2 border-muted-foreground",
          }
        }
        ComboboxContent {
          ComboboxList {
            for (group, title) in [("Reasoning", "推理"), ("General", "通用"), ("Edge", "端侧")] {
              ComboboxGroup { key: "{group}",
                div { class: "px-2 py-1 text-xs font-medium text-muted-foreground",
                  if zh { "{title}" } else { "{group}" }
                }
                for (_, id, label) in MODELS.iter().filter(|(g, _, _)| *g == group) {
                  ComboboxItem { key: "{id}", value: *id, class: "cursor-pointer", "{label}" }
                }
              }
            }
          }
        }
      }
      p { role: "status", class: "text-sm wrap-anywhere text-muted-foreground",
        if zh { "已选择 {selected_label}" } else { "Selected {selected_label}" }
      }
    }
  }
}
