use dioxus::prelude::*;
use dioxus_shadcn::{
  Button, ButtonVariant, Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle,
  Input, Label,
};

#[component]
pub fn CardBasicDemo(#[props(default)] zh: bool) -> Element {
  let mut draft = use_signal(|| "Atlas".to_string());
  let mut saved = use_signal(String::new);
  let empty = draft.read().trim().is_empty();
  let padding = "px-[min(6%,1.5rem)]";
  let action = "h-auto max-w-full grow basis-24 px-2.5 py-2";

  rsx! {
    form {
      class: "mx-auto w-full max-w-sm wrap-anywhere",
      lang: if zh { "zh" } else { "en" },
      onsubmit: move |event| {
        event.prevent_default();
        let name = draft.read().trim().to_string();
        if !name.is_empty() {
          draft.set(name.clone());
          saved.set(name);
        }
      },
      Card {
        CardHeader { class: "{padding} pb-4",
          CardTitle { class: "text-xl leading-tight", if zh { "项目草稿" } else { "Project draft" } }
          CardDescription {
            if zh { "离开此页后草稿会清空。" } else { "This draft lasts until you leave the page." }
          }
        }
        CardContent { class: "{padding} grid grid-cols-1 gap-2 pb-4",
          Label { class: "grid grid-cols-1 gap-2 leading-snug",
            if zh { "项目名称" } else { "Project name" }
            Input {
              class: "min-w-0 px-[min(5%,0.75rem)] font-normal",
              value: draft(),
              required: true,
              invalid: empty,
              on_value_change: move |value| draft.set(value),
            }
          }
          p { role: "status", class: "text-sm text-muted-foreground",
            if empty {
              if zh { "请输入名称。" } else { "Enter a name." }
            } else if draft() == saved() {
              if zh { "已保存 · " } else { "Saved · " }
              bdi { "{saved}" }
            } else if zh { "尚未保存" } else { "Unsaved changes" }
          }
        }
        CardFooter { class: "{padding} flex-wrap gap-2",
          Button {
            r#type: "button", class: action, variant: ButtonVariant::Outline,
            disabled: draft() == saved(),
            onclick: move |_| draft.set(saved()),
            if zh { "还原" } else { "Reset" }
          }
          Button { r#type: "submit", class: "{action} hover:bg-primary hover:underline", disabled: empty,
            if zh { "保存" } else { "Save" }
          }
        }
      }
    }
  }
}
