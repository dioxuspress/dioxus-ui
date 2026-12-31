use dioxus::prelude::*;
use dioxus_shadcn::{Button, ButtonSize, ButtonVariant, Tree, TreeItem, UiDensity, use_density};

const FOLDERS: [&str; 3] = ["src", "src/components", "assets"];

#[component]
pub fn TreeFilesDemo(#[props(default)] zh: bool) -> Element {
  let mut selected = use_signal(|| "src/main.rs".to_string());
  let mut expanded = use_signal(|| vec!["src".to_string()]);
  let all_open = expanded.read().len() == FOLDERS.len();
  let (expand, collapse) =
    if zh { ("全部展开", "全部收起") } else { ("Expand all", "Collapse all") };
  // Keep the targets separate in copies made with 0.11.0.
  let targets = if use_density() == UiDensity::Touch {
    "[&_[data-dxui-tree-row]>span:first-child]:size-[max(44px,1.25rem)] [&_[data-dxui-tree-chevron]]:rounded-none [&_[role=group]]:mt-2"
  } else {
    ""
  };

  rsx! {
    div { class: "mx-auto grid max-w-sm grid-cols-1 rounded-lg border border-border bg-background",
      div { class: "flex flex-wrap items-center justify-between gap-2 border-b border-border px-2 py-2",
        p { role: "status", class: "grid min-w-0 grow basis-28 gap-0.5 ps-1 text-xs",
          span { class: "text-muted-foreground", if zh { "已选路径" } else { "Selected path" } }
          code { class: "font-medium wrap-anywhere", dir: "ltr",
            for part in selected.read().split_inclusive('/') {
              span { class: "inline-block max-w-full align-top", "{part}" }
            }
          }
        }
        Button {
          variant: ButtonVariant::Outline,
          size: ButtonSize::Xs,
          class: "max-w-full",
          onclick: move |_| {
            expanded.set(if all_open { Vec::new() } else { FOLDERS.map(String::from).into() });
          },
          if all_open { "{collapse}" } else { "{expand}" }
        }
      }
      Tree {
        class: "p-1 font-mono wrap-anywhere {targets}",
        "aria-label": if zh { "项目文件" } else { "Project files" },
        expanded: expanded(),
        on_expanded_change: move |open| expanded.set(open),
        selected: selected(),
        on_selected_change: move |value: String| selected.set(value),
        TreeItem {
          value: "src",
          group: rsx! {
            TreeItem { value: "src/main.rs", "main.rs" }
            TreeItem {
              value: "src/components",
              group: rsx! {
                TreeItem { value: "src/components/button.rs", "button.rs" }
                TreeItem { value: "src/components/tree.rs", "tree.rs" }
              },
              "components"
            }
          },
          "src"
        }
        TreeItem {
          value: "assets",
          group: rsx! {
            TreeItem { value: "assets/main.css", "main.css" }
          },
          "assets"
        }
        TreeItem { value: "Cargo.toml", "Cargo.toml" }
      }
    }
  }
}
