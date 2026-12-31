use dioxus::prelude::*;
use dioxus_shadcn::{
  AlertDialog, AlertDialogAction, AlertDialogActionVariant, AlertDialogCancel, AlertDialogContent,
  AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogOverlay,
  AlertDialogTitle, AlertDialogTrigger, ButtonSize, ButtonVariant, Input, Label, button_class,
  use_density,
};

#[component]
pub fn AlertDialogInputDemo(#[props(default)] zh: bool) -> Element {
  #[derive(Clone, Copy)]
  enum Transfer {
    Active,
    Cancelled,
    Scheduled,
  }
  let mut confirm_text = use_signal(String::new);
  let mut status = use_signal(|| Transfer::Active);
  let (en, cn) = match status() {
    Transfer::Active => ("workspace active", "工作区使用中"),
    Transfer::Cancelled => ("transfer cancelled", "已取消转移"),
    Transfer::Scheduled => ("transfer scheduled", "已安排转移"),
  };
  let matches_slug = confirm_text().trim() == "acme-prod";

  rsx! {
    AlertDialog {
      AlertDialogTrigger {
        class: button_class(ButtonVariant::Outline, ButtonSize::Md, use_density(), "px-[min(7%,1rem)]"),
        if zh { "转移工作区" } else { "Transfer workspace" }
      }
      p { class: "mt-3 text-sm text-muted-foreground", role: "status",
        if zh { "状态：{cn}" } else { "Status: {en}" }
      }
      AlertDialogOverlay {}
      AlertDialogContent {
        AlertDialogHeader {
          AlertDialogTitle { if zh { "确认转移工作区" } else { "Confirm workspace transfer" } }
          AlertDialogDescription {
            if zh {
              "请输入 acme-prod，确认将工作区的所有权转移给平台团队。"
            } else {
              "Type acme-prod below to confirm transferring ownership to the platform team."
            }
          }
        }
        div { class: "grid gap-1.5 py-2",
          Label { r#for: "alert-dialog-slug-input", if zh { "工作区标识" } else { "Workspace slug" } }
          Input {
            id: "alert-dialog-slug-input",
            placeholder: "acme-prod",
            value: confirm_text(),
            on_value_change: move |next| confirm_text.set(next),
          }
        }
        AlertDialogFooter {
          AlertDialogCancel {
            onclick: move |_| {
              confirm_text.set(String::new());
              status.set(Transfer::Cancelled);
            },
            if zh { "取消" } else { "Cancel" }
          }
          AlertDialogAction {
            variant: AlertDialogActionVariant::Default,
            disabled: !matches_slug,
            onclick: move |_| {
              confirm_text.set(String::new());
              status.set(Transfer::Scheduled);
            },
            if zh { "确认转移" } else { "Transfer" }
          }
        }
      }
    }
  }
}
