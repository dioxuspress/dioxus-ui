use dioxus::prelude::*;
use dioxus_shadcn::{Label, Textarea, TextareaSize, TextareaVariant};

#[component]
pub fn TextareaBasicDemo(#[props(default)] zh: bool) -> Element {
  let mut message = use_signal(String::new);
  let mut note = use_signal(String::new);
  let mut draft = use_signal(String::new);
  let count = message.read().chars().count();

  rsx! {
    // The published 0.11.0 fields use --ring and suppress the forced-colors outline.
    div { class: "grid max-w-sm gap-3 px-1 [&_textarea]:[--ring:var(--dxui-focus,var(--foreground))] [&_textarea:focus-visible]:outline-hidden",
      div { class: "grid gap-1.5",
        Label { r#for: "textarea-basic-message", if zh { "留言" } else { "Message" } }
        Textarea {
          id: "textarea-basic-message",
          placeholder: if zh { "写下你的想法" } else { "Tell us what you think" },
          invalid: count > 140,
          "aria-describedby": "textarea-basic-count",
          value: message(),
          on_value_change: move |value| message.set(value),
        }
        p { id: "textarea-basic-count", class: "text-sm text-muted-foreground", "{count} / 140" }
      }
      div { class: "grid gap-1.5",
        Label { r#for: "textarea-basic-soft", if zh { "简短备注（柔和 · 小号）" } else { "Soft compact note" } }
        Textarea {
          id: "textarea-basic-soft",
          size: TextareaSize::Sm,
          variant: TextareaVariant::Soft,
          value: note(),
          on_value_change: move |value| note.set(value),
          placeholder: if zh { "添加内部备注…" } else { "Quick internal note..." },
        }
      }
      div { class: "grid gap-1.5",
        Label { r#for: "textarea-basic-ghost", if zh { "编辑区（无边框 · 大号）" } else { "Ghost large editor" } }
        Textarea {
          id: "textarea-basic-ghost",
          size: TextareaSize::Lg,
          variant: TextareaVariant::Ghost,
          value: draft(),
          on_value_change: move |value| draft.set(value),
          placeholder: if zh { "点击后显示边框，开始输入…" } else { "Click to reveal border and write freely..." },
        }
      }
      div { class: "grid gap-1.5",
        Label { r#for: "textarea-basic-disabled", if zh { "已禁用" } else { "Disabled" } }
        Textarea { id: "textarea-basic-disabled", disabled: true, placeholder: if zh { "不可编辑" } else { "Read only" } }
      }
    }
  }
}
