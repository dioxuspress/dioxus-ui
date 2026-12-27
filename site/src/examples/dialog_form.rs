use dioxus::prelude::*;
use dioxus_shadcn::{
  Button, ButtonSize, ButtonVariant, Dialog, DialogClose, DialogContent, DialogDescription,
  DialogOverlay, DialogTitle, DialogTrigger, Input, Label, button_class, use_density,
};

#[component]
pub fn DialogFormDemo(#[props(default)] zh: bool) -> Element {
  let mut open = use_signal(|| false);
  let mut name = use_signal(|| "dioxus-shadcn".to_string());

  rsx! {
    Dialog { open: open(), on_open_change: move |next| open.set(next),
      DialogTrigger {
        class: button_class(ButtonVariant::Outline, ButtonSize::Md, use_density(), ""),
        if zh { "重命名项目" } else { "Rename project" }
      }
      p { class: "mt-3 text-sm text-muted-foreground [overflow-wrap:anywhere]",
        if zh { "项目：{name}" } else { "Project: {name}" }
      }
      DialogOverlay {}
      DialogContent {
        DialogTitle { if zh { "重命名项目" } else { "Rename project" } }
        DialogDescription {
          if zh { "关闭对话框前，键盘焦点会留在框内。" } else { "Focus stays inside the dialog until it closes." }
        }
        div { class: "grid gap-2",
          Label { r#for: "dialog-form-name", if zh { "项目名称" } else { "Name" } }
          Input { id: "dialog-form-name", value: name(), on_value_change: move |value| name.set(value) }
        }
        div { class: "flex justify-end",
          Button { onclick: move |_| open.set(false), if zh { "保存" } else { "Save" } }
        }
        DialogClose {
          span { class: "sr-only", if zh { "关闭" } else { "Close" } }
          span { "aria-hidden": "true", "×" }
        }
      }
    }
  }
}
