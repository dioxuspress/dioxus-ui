use dioxus::prelude::*;
use dioxus_shadcn::{Tooltip, TooltipContent, TooltipTrigger};

const GUIDE: &str = "https://ui.dioxuspress.dev/components/tooltip";

async fn copy_guide() -> bool {
  #[cfg(target_arch = "wasm32")]
  {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(
      inline_js = "export async function copyGuide(url) { await navigator.clipboard.writeText(url); }"
    )]
    extern "C" {
      #[wasm_bindgen(catch, js_name = copyGuide)]
      async fn write_text(url: &str) -> Result<(), JsValue>;
    }

    write_text(GUIDE).await.is_ok()
  }
  #[cfg(not(target_arch = "wasm32"))]
  {
    false
  }
}

#[component]
pub fn TooltipBasicDemo(#[props(default)] zh: bool) -> Element {
  let mut pending = use_signal(|| false);
  let mut copied = use_signal(|| None::<bool>);

  rsx! {
    div { class: "mx-auto grid max-w-sm grid-cols-1 justify-items-center gap-2 text-center",
      Tooltip {
        TooltipTrigger {
          class: "inline-flex min-h-12 max-w-full items-center gap-2 rounded-md border border-input px-3 py-1 text-sm font-medium hover:bg-accent focus-visible:outline-2 focus-visible:outline-[color:var(--dxui-focus,var(--foreground))]",
          "aria-busy": pending().to_string(),
          onclick: move |_| async move {
            if pending() { return; }
            pending.set(true);
            copied.set(Some(copy_guide().await));
            pending.set(false);
          },
          svg {
            "aria-hidden": "true", class: "size-4 shrink-0", view_box: "0 0 20 20",
            fill: "none", stroke: "currentColor", stroke_width: "1.5",
            rect { x: "7", y: "7", width: "10", height: "11", rx: "2" }
            path { d: "M4 13H3a1 1 0 0 1-1-1V4a2 2 0 0 1 2-2h8a1 1 0 0 1 1 1v1" }
          }
          if zh { "复制链接" } else { "Copy link" }
        }
        TooltipContent { if zh { "复制本页文档地址" } else { "Copy the guide URL" } }
      }
      p { role: "status", class: "text-sm wrap-anywhere",
        if pending() {
          if zh { "正在复制…" } else { "Copying…" }
        } else if copied() == Some(true) {
          if zh { "链接已复制" } else { "Copied" }
        } else if copied() == Some(false) {
          if zh { "请选中下方链接手动复制。" } else { "Select the link below to copy it manually." }
        }
      }
      if copied() == Some(false) {
        textarea {
          readonly: true, rows: "2", dir: "ltr", value: GUIDE,
          "aria-label": if zh { "文档地址" } else { "Guide URL" },
          class: "w-full rounded-md border border-input p-2 font-mono text-sm focus-visible:outline-2 focus-visible:outline-[color:var(--dxui-focus,var(--foreground))]",
        }
      } else {
        code { dir: "ltr", class: "max-w-full select-all text-balance text-xs text-muted-foreground wrap-anywhere", "{GUIDE}" }
      }
    }
  }
}
