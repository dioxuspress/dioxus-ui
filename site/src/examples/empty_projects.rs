use dioxus::prelude::*;
use dioxus_shadcn::{Button, Empty, EmptyActions, EmptyDescription, EmptyHeader, EmptyTitle};

#[component]
pub fn EmptyProjectsDemo(#[props(default)] zh: bool) -> Element {
  let mut created = use_signal(|| false);

  rsx! {
    Empty { class: "px-[min(6%,2rem)] wrap-anywhere",
      EmptyHeader {
        EmptyTitle {
          if created() { "Atlas" } else if zh { "暂无项目" } else { "No projects yet" }
        }
        EmptyDescription {
          span { role: "status",
            if created() {
              if zh { "已创建示例项目 Atlas。" } else { "Sample project Atlas created." }
            } else if zh {
              "创建你的第一个项目。"
            } else {
              "Create your first project to get started."
            }
          }
        }
      }
      EmptyActions {
        Button {
          r#type: "button",
          class: "h-auto py-2.5",
          onclick: move |_| created.toggle(),
          if created() {
            if zh { "重置示例" } else { "Reset example" }
          } else if zh { "创建项目" } else { "Create project" }
        }
      }
    }
  }
}
