use dioxus::prelude::*;
use dioxus_shadcn::{
  Button, ButtonSize, ButtonVariant, Label, NativeSelect, NativeSelectOption, Switch, Textarea,
};

use super::{CodeBlock, InstallMode};

const LABEL_CLASS: &str = "max-w-full min-h-min max-sm:px-[4%] whitespace-pre-wrap wrap-anywhere";
const VARIANTS: [(ButtonVariant, &str); 8] = [
  (ButtonVariant::Primary, "主要"),
  (ButtonVariant::Secondary, "次要"),
  (ButtonVariant::Soft, "柔和"),
  (ButtonVariant::Outline, "描边"),
  (ButtonVariant::Dash, "虚线"),
  (ButtonVariant::Ghost, "幽灵"),
  (ButtonVariant::Destructive, "危险"),
  (ButtonVariant::Link, "链接"),
];
const SIZES: [(ButtonSize, &str, &str); 4] = [
  (ButtonSize::Xs, "Extra small", "特小号"),
  (ButtonSize::Sm, "Small", "小号"),
  (ButtonSize::Md, "Medium", "中号"),
  (ButtonSize::Lg, "Large", "大号"),
];

#[derive(Clone, Default)]
struct Draft {
  text: Option<String>,
  variant: ButtonVariant,
  size: ButtonSize,
  loading: bool,
  disabled: bool,
}

impl Draft {
  fn source(&self, label: &str, mode: InstallMode) -> String {
    let path = match mode {
      InstallMode::Crate => "dioxus_shadcn",
      InstallMode::Source => "crate::components::ui::button",
    };
    // A Rust expression keeps braces in user text out of RSX interpolation.
    format!(
      r#"use {path}::{{Button, ButtonSize, ButtonVariant}};

rsx! {{
  Button {{
    variant: ButtonVariant::{:?},
    size: ButtonSize::{:?},
    loading: {},
    disabled: {},
    class: "{LABEL_CLASS}",
    {{ {label:?} }}
  }}
}}"#,
      self.variant, self.size, self.loading, self.disabled
    )
  }
}

#[component]
pub(super) fn ButtonPlayground(zh: bool) -> Element {
  let mode = use_context::<Signal<InstallMode>>();
  let mut draft = use_signal(Draft::default);
  let current = draft();
  let default = if zh { "保存更改" } else { "Save changes" };
  let text = current.text.as_deref().unwrap_or(default);
  let label = if text.trim().is_empty() { default } else { text };
  let source = current.source(label, mode());

  rsx! {
    section {
      class: "@container/button mt-6", "data-button-playground": "",
      "aria-labelledby": "configure-button",
      div { class: "mb-3 flex flex-wrap items-center justify-between gap-2",
        h2 { id: "configure-button", class: "text-lg font-semibold wrap-anywhere",
          if zh { "配置按钮" } else { "Configure Button" }
        }
        Button {
          variant: ButtonVariant::Ghost, size: ButtonSize::Sm, class: "min-h-10",
          onclick: move |_| draft.set(Draft::default()),
          if zh { "重置" } else { "Reset" }
        }
      }
      div { class: "grid grid-cols-1 rounded-xl border border-border @[40rem]/button:grid-cols-[1fr_20rem]",
        div {
          class: "site-sample flex min-h-32 min-w-0 items-center justify-center rounded-xl px-[min(4%,1.25rem)] py-5",
          "data-button-preview": "",
          Button {
            variant: current.variant, size: current.size,
            disabled: current.disabled, loading: current.loading,
            class: LABEL_CLASS,
            "{label}"
          }
        }
        div { class: "grid min-w-0 grid-cols-1 gap-4 border-t border-border p-4 @[18rem]/button:grid-cols-2 @[40rem]/button:border-s @[40rem]/button:border-t-0",
          div { class: "col-span-full grid min-w-0 gap-2",
            Label { r#for: "button-text", if zh { "按钮文字" } else { "Label" } }
            Textarea {
              id: "button-text", rows: "2", class: "min-h-16 resize-y",
              value: text, placeholder: default,
              on_value_change: move |value| draft.write().text = Some(value),
            }
          }
          div { class: "grid min-w-0 gap-2",
            Label { r#for: "button-variant", if zh { "样式" } else { "Variant" } }
            NativeSelect {
              id: "button-variant",
              on_value_change: move |value| {
                if let Some((variant, _)) = VARIANTS.iter().find(|(v, _)| format!("{v:?}") == value) {
                  draft.write().variant = *variant;
                }
              },
              for (variant, cn) in VARIANTS {
                NativeSelectOption { key: "{variant:?}", value: "{variant:?}", selected: current.variant == variant,
                  if zh { "{cn}" } else { "{variant:?}" }
                }
              }
            }
          }
          div { class: "grid min-w-0 gap-2",
            Label { r#for: "button-size", if zh { "尺寸" } else { "Size" } }
            NativeSelect {
              id: "button-size",
              on_value_change: move |value| {
                if let Some((size, ..)) = SIZES.iter().find(|(s, ..)| format!("{s:?}") == value) {
                  draft.write().size = *size;
                }
              },
              for (size, en, cn) in SIZES {
                NativeSelectOption { key: "{size:?}", value: "{size:?}", selected: current.size == size,
                  if zh { "{cn}" } else { "{en}" }
                }
              }
            }
          }
          div { class: "flex min-h-10 items-center justify-between gap-2",
            Label { r#for: "button-loading", if zh { "加载中" } else { "Loading" } }
            Switch { id: "button-loading", checked: current.loading,
              on_checked_change: move |on| draft.write().loading = on,
            }
          }
          div { class: "flex min-h-10 items-center justify-between gap-2",
            Label { r#for: "button-disabled", if zh { "禁用" } else { "Disabled" } }
            Switch { id: "button-disabled", checked: current.disabled,
              on_checked_change: move |on| draft.write().disabled = on,
            }
          }
        }
      }
      CodeBlock {
        key: "{source}", code: source.clone(), lang: "rust",
        copy_label: if zh { "复制按钮 RSX" } else { "Copy Button RSX" },
        "data-button-rsx": "",
      }
      p { class: "mt-2 text-sm text-muted-foreground wrap-anywhere",
        if zh { "将代码粘贴到 Dioxus 组件的函数体内。" }
        else { "Paste this code into the body of a Dioxus component." }
        if mode() == InstallMode::Source {
          if zh { " 确保项目已声明 " } else { " Your app needs a " }
          code { "components::ui" }
          if zh { " 模块。" } else { " module." }
        }
      }
    }
  }
}
