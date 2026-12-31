use dioxus::prelude::*;
use dioxus_shadcn::{
  AlertDialog, AlertDialogAction, AlertDialogActionVariant, AlertDialogCancel, AlertDialogContent,
  AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogOverlay,
  AlertDialogTitle, AlertDialogTrigger, ButtonSize, ButtonVariant, button_class, use_density,
};

#[component]
pub fn AlertDialogConfirmDemo(#[props(default)] zh: bool) -> Element {
  #[derive(Clone, Copy)]
  enum Decision {
    Pending,
    Cancelled,
    Deleted,
  }
  let mut decision = use_signal(|| Decision::Pending);
  let (en, cn) = match decision() {
    Decision::Pending => ("pending", "待确认"),
    Decision::Cancelled => ("cancelled", "已取消"),
    Decision::Deleted => ("deleted", "已删除"),
  };

  rsx! {
    AlertDialog {
      AlertDialogTrigger {
        class: button_class(ButtonVariant::Destructive, ButtonSize::Md, use_density(), ""),
        if zh { "删除项目" } else { "Delete project" }
      }
      p { class: "mt-3 text-sm text-muted-foreground", role: "status",
        if zh { "结果：{cn}" } else { "Result: {en}" }
      }
      AlertDialogOverlay {}
      AlertDialogContent {
        AlertDialogHeader {
          AlertDialogTitle { if zh { "删除项目？" } else { "Delete project?" } }
          AlertDialogDescription {
            if zh { "此操作将永久删除项目及其所有部署记录。" }
            else { "This permanently deletes the project and its deployments." }
          }
        }
        AlertDialogFooter {
          AlertDialogCancel {
            onclick: move |_| decision.set(Decision::Cancelled),
            if zh { "取消" } else { "Cancel" }
          }
          AlertDialogAction {
            variant: AlertDialogActionVariant::Destructive,
            onclick: move |_| decision.set(Decision::Deleted),
            if zh { "删除" } else { "Delete" }
          }
        }
      }
    }
  }
}
