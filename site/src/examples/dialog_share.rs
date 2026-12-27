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
pub fn DialogShareDemo() -> Element {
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
        "Share preview"
      }
      DialogOverlay {}
      DialogContent { class: "max-w-md",
        div { class: "flex items-center gap-2",
          DialogTitle { "Share link" }
          Badge { variant: BadgeVariant::Secondary, "Public" }
        }
        DialogDescription { "Anyone with this link can view the live component preview." }
        div { class: "grid gap-2",
          Label { r#for: "dialog-share-url", "Preview URL" }
          div { class: "flex gap-2",
            Input {
              id: "dialog-share-url",
              value: PREVIEW_URL,
              readonly: true,
            }
            Button {
              variant: ButtonVariant::Outline,
              onclick: move |_| {
                if let Some(task) = pending.take() {
                  task.cancel();
                }
                copied.set(None);
                pending.set(Some(spawn(async move { copied.set(Some(copy_preview_url().await)) })));
              },
              if copied() == Some(true) { "Copied" } else { "Copy" }
            }
          }
        }
        p { class: "text-xs text-muted-foreground", role: "status",
          if copied() == Some(true) {
            "Link ready to paste."
          } else if copied() == Some(false) {
            "Copy failed. Select the link and copy it manually."
          }
        }
        DialogClose { "×" }
      }
    }
  }
}
