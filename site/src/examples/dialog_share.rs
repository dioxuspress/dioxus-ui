use dioxus::prelude::*;
use dioxus_shadcn::{
  Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Dialog, DialogClose, DialogContent,
  DialogDescription, DialogOverlay, DialogTitle, DialogTrigger, Input, Label, button_class,
  use_density,
};

const PREVIEW_URL: &str = "https://ui.dioxuspress.dev/components/dialog";

async fn copy_preview_url() -> bool {
  #[cfg(target_arch = "wasm32")]
  {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(inline_js = "export async function copyLink(url) { await navigator.clipboard.writeText(url); }")]
    extern "C" {
      #[wasm_bindgen(catch, js_name = copyLink)]
      async fn copy_link(url: &str) -> Result<(), JsValue>;
    }

    copy_link(PREVIEW_URL).await.is_ok()
  }
  #[cfg(not(target_arch = "wasm32"))]
  {
    false
  }
}

#[component]
pub fn DialogShareDemo(#[props(default)] zh: bool) -> Element {
  let mut open = use_signal(|| false);
  let mut copied = use_signal(|| None::<bool>);
  let mut pending = use_signal(|| None::<dioxus::core::Task>);

  rsx! {
    Dialog {
      open: open(),
      on_open_change: move |next| {
        open.set(next);
        if !next {
          if let Some(task) = pending.take() {
            task.cancel();
          }
          copied.set(None);
        }
      },
      DialogTrigger {
        class: button_class(ButtonVariant::Primary, ButtonSize::Md, use_density(), ""),
        if zh { "分享预览" } else { "Share preview" }
      }
      DialogOverlay {}
      DialogContent { class: "max-w-md",
        div { class: "flex flex-wrap items-center gap-2",
          DialogTitle { if zh { "分享链接" } else { "Share link" } }
          Badge { variant: BadgeVariant::Secondary, if zh { "公开" } else { "Public" } }
        }
        DialogDescription {
          if zh { "任何获得此链接的人都能查看组件的实时预览。" } else { "Anyone with this link can view the live component preview." }
        }
        div { class: "grid gap-2",
          Label { r#for: "dialog-share-url", if zh { "预览链接" } else { "Preview URL" } }
          div { class: "flex flex-wrap gap-2",
            Input {
              id: "dialog-share-url",
              class: "min-w-0 flex-[1_1_6rem]",
              value: PREVIEW_URL,
              readonly: true,
            }
            Button {
              variant: ButtonVariant::Outline,
              class: "shrink-0",
              onclick: move |_| {
                if let Some(task) = pending.take() {
                  task.cancel();
                }
                copied.set(None);
                pending.set(Some(spawn(async move { copied.set(Some(copy_preview_url().await)) })));
              },
              if copied() == Some(true) {
                if zh { "已复制" } else { "Copied" }
              } else {
                if zh { "复制" } else { "Copy" }
              }
            }
          }
        }
        p { class: "text-xs text-muted-foreground", role: "status",
          if copied() == Some(true) {
            if zh { "链接已复制，可以粘贴了。" } else { "Link ready to paste." }
          } else if copied() == Some(false) {
            if zh { "复制失败。请选中链接并手动复制。" } else { "Copy failed. Select the link and copy it manually." }
          }
        }
        DialogClose {
          span { class: "sr-only", if zh { "关闭" } else { "Close" } }
          span { "aria-hidden": "true", "×" }
        }
      }
    }
  }
}
