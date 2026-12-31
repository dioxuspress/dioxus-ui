use dioxus::prelude::*;
use dioxus_shadcn::{Input, InputSize, InputVariant, Label};

#[component]
pub fn InputStatesDemo(#[props(default)] zh: bool) -> Element {
  let mut email = use_signal(String::new);
  let mut title = use_signal(String::new);

  rsx! {
    // The published 0.11.0 fields use --ring and suppress the forced-colors outline.
    div { class: "grid max-w-sm gap-4 px-1 [&_input]:[--ring:var(--dxui-focus,var(--foreground))] [&_input:focus-visible]:outline-hidden",
      div { class: "grid gap-2",
        Label { r#for: "input-states-email", if zh { "邮箱（默认 · 中号）" } else { "Email (Default · Md)" } }
        Input {
          id: "input-states-email",
          r#type: "email",
          placeholder: "you@example.com",
          value: email(),
          on_value_change: move |value| email.set(value),
        }
      }
      div { class: "grid gap-2",
        Label { r#for: "input-states-soft", if zh { "工作区标识（柔和 · 小号）" } else { "Workspace slug (Soft · Sm)" } }
        Input {
          id: "input-states-soft",
          size: InputSize::Sm,
          variant: InputVariant::Soft,
          placeholder: "dioxus-press",
        }
      }
      div { class: "grid gap-2",
        Label { r#for: "input-states-ghost", if zh { "文档标题（无边框 · 大号）" } else { "Document title (Ghost · Lg)" } }
        Input {
          id: "input-states-ghost",
          size: InputSize::Lg,
          variant: InputVariant::Ghost,
          value: title(),
          on_value_change: move |value| title.set(value),
          placeholder: if zh { "未命名文档" } else { "Untitled specification" },
        }
      }
      div { class: "grid gap-2",
        Label { r#for: "input-states-invalid", if zh { "格式错误" } else { "Invalid" } }
        Input { id: "input-states-invalid", invalid: true, value: "ada@" }
      }
      div { class: "grid gap-2",
        Label { r#for: "input-states-disabled", if zh { "已禁用" } else { "Disabled" } }
        Input { id: "input-states-disabled", disabled: true, placeholder: if zh { "暂不可用" } else { "Unavailable" } }
      }
    }
  }
}
