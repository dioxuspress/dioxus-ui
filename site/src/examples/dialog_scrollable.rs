use dioxus::prelude::*;
use dioxus_shadcn::{
  Button, ButtonSize, ButtonVariant, Dialog, DialogClose, DialogContent, DialogDescription,
  DialogOverlay, DialogTitle, DialogTrigger, button_class, use_density,
};

#[component]
pub fn DialogScrollableDemo(#[props(default)] zh: bool) -> Element {
  let mut open = use_signal(|| false);
  let mut accepted = use_signal(|| false);

  rsx! {
    Dialog { open: open(), on_open_change: move |next| open.set(next),
      div { class: "flex flex-wrap items-center gap-3",
        DialogTrigger {
          class: button_class(ButtonVariant::Outline, ButtonSize::Md, use_density(), ""),
          if zh { "查看发布条款" } else { "Review release terms" }
        }
        if accepted() {
          span { class: "text-sm text-muted-foreground", role: "status", if zh { "已接受条款。" } else { "Terms accepted." } }
        }
      }
      DialogOverlay {}
      DialogContent { class: "max-w-lg",
        DialogTitle { if zh { "发布清单与条款" } else { "Release checklist & terms" } }
        DialogDescription {
          if zh { "请向下滚动阅读条款，再确认发布。" } else { "Scroll the summary before confirming publication." }
        }
        div {
          class: "max-h-56 space-y-3 overflow-y-auto rounded-md border border-border bg-muted/30 p-3 text-sm leading-6 text-foreground",
          tabindex: "0",
          if zh {
            p { "1. 语义化版本。在同一主版本内，公开的辅助函数签名保持向后兼容。" }
            p { "2. 无障碍。检查每个交互组件的键盘导航、焦点管理和 ARIA 状态。" }
            p { "3. 主题一致性。在浅色和深色模式下，检查全部 33 款预设主题的文字对比度是否达到 WCAG AA 标准。" }
            p { "4. 内容安全策略。Web 端的运行时辅助函数无需调用 eval 或执行不安全的内联脚本。" }
            p { "5. 模板同步。逐行对照 CLI 复制的源码模板和随 crate 发布的模块。" }
          } else {
            p { "1. Keep public helper signatures backwards compatible across minor releases." }
            p { "2. Check keyboard navigation, focus management and ARIA states for each interactive widget." }
            p { "3. Check WCAG AA text contrast for all 33 theme presets in light and dark modes." }
            p { "4. Verify that Web helpers work without eval or unsafe inline scripts." }
            p { "5. Compare CLI source templates with the packaged crate modules line by line." }
          }
        }
        div { class: "flex justify-end gap-2",
          Button { variant: ButtonVariant::Outline, onclick: move |_| open.set(false), if zh { "取消" } else { "Cancel" } }
          Button {
            onclick: move |_| {
              accepted.set(true);
              open.set(false);
            },
            if zh { "同意并发布" } else { "Accept & publish" }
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
