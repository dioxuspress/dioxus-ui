use dioxus::prelude::*;
use dioxus_shadcn::{Button, ButtonSize, ButtonVariant, Label, Textarea};

#[component]
pub fn TextareaFormDemo(
  #[props(default)] zh: bool,
  #[props(default)] note: String,
  #[props(default)] attempted: bool,
  submitted: Option<String>,
) -> Element {
  let note = use_signal(|| note);
  let attempted = use_signal(|| attempted);
  let submitted = use_signal(|| submitted);
  feedback_form(zh, note, attempted, submitted)
}

pub(crate) fn feedback_form(
  zh: bool,
  mut note: Signal<String>,
  mut attempted: Signal<bool>,
  mut submitted: Signal<Option<String>>,
) -> Element {
  let is_short = move || note.read().trim().chars().count() < 12;
  let too_short = attempted() && is_short();
  let prompts = if zh {
    [
      "深色模式下的文字对比很清晰。",
      "希望增加不同表格密度的示例。",
      "第一次用命令行复制组件源码就成功了。",
    ]
  } else {
    [
      "Great theme contrast across dark mode.",
      "Would love more table density examples.",
      "CLI source copy worked cleanly on the first run.",
    ]
  };

  rsx! {
    div { class: "grid max-w-md gap-3",
      div { class: "grid gap-1.5",
        Label { r#for: "textarea-form-feedback", if zh { "版本反馈" } else { "Release feedback" } }
        Textarea {
          id: "textarea-form-feedback",
          placeholder: if zh { "哪些地方好用？遇到了什么问题？" } else { "Share what worked well or what slowed you down..." },
          invalid: too_short,
          "aria-describedby": "textarea-form-help",
          value: note(),
          on_value_change: move |value| {
            note.set(value);
            submitted.set(None);
          },
        }
        p {
          id: "textarea-form-help",
          "aria-live": "polite",
          class: "text-xs text-muted-foreground",
          if too_short {
            if zh { "请至少输入 12 个字符再提交。" } else { "Enter at least 12 characters before submitting." }
          } else {
            if zh { "至少 12 个字符。可以选择下方示例，也可以自己填写。" } else { "Minimum 12 characters. Pick a quick starter below or write your own." }
          }
        }
      }
      div { class: "flex flex-wrap gap-2",
        for (index, prompt) in prompts.into_iter().enumerate() {
          Button {
            key: "{index}",
            variant: ButtonVariant::Soft,
            size: ButtonSize::Xs,
            onclick: move |_| {
              note.set(prompt.to_string());
              attempted.set(false);
              submitted.set(None);
            },
            if zh { "示例 {index + 1}" } else { "Preset {index + 1}" }
          }
        }
      }
      div { class: "flex flex-wrap items-center gap-2",
        Button {
          size: ButtonSize::Sm,
          class: "h-auto py-1.5 wrap-anywhere",
          onclick: move |_| {
            if is_short() {
              attempted.set(true);
              submitted.set(None);
              return;
            }
            submitted.set(Some(note.read().trim().to_owned()));
            note.set(String::new());
            attempted.set(false);
          },
          if zh { "提交反馈" } else { "Submit feedback" }
        }
        Button {
          variant: ButtonVariant::Ghost,
          size: ButtonSize::Sm,
          disabled: note.read().is_empty() && !attempted() && submitted.read().is_none(),
          onclick: move |_| {
            note.set(String::new());
            attempted.set(false);
            submitted.set(None);
          },
          if zh { "清空" } else { "Clear" }
        }
      }
      div { role: "status", class: "empty:sr-only",
        if let Some(sent) = submitted() {
          p { class: "text-sm text-muted-foreground [overflow-wrap:anywhere] transition-opacity duration-[var(--dxui-duration-fast,135ms)] ease-[var(--dxui-ease,ease-out)] starting:opacity-0 motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none",
            if zh { "已提交：“{sent}”" } else { "Sent: \"{sent}\"" }
          }
        }
      }
    }
  }
}
