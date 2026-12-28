use dioxus::prelude::*;
use dioxus_shadcn::{ButtonGroup, ButtonGroupItem, ButtonGroupOrientation};

#[component]
pub fn ButtonGroupBasicDemo(#[props(default)] zh: bool) -> Element {
  let choices = [
    ("text-left", if zh { "左对齐" } else { "Left" }),
    ("text-center", if zh { "居中" } else { "Center" }),
    ("text-right", if zh { "右对齐" } else { "Right" }),
  ];
  let mut align = use_signal(|| 0_usize);
  let mut history = use_signal(Vec::new);
  let mut undone = use_signal(Vec::new);
  let (position, label) = choices[align()];

  rsx! {
    div { class: "mx-auto flex max-w-lg flex-wrap items-start gap-4 p-1",
      div { class: "grid grow basis-52 gap-2",
        ButtonGroup { aria_label: if zh { "文本对齐" } else { "Text alignment" },
          for (index, (class, name)) in choices.into_iter().enumerate() {
            ButtonGroupItem {
              key: "{class}",
              class: if align() == index { "flex-1 bg-accent" } else { "flex-1" },
              "aria-pressed": (align() == index).to_string(),
              onclick: move |_| {
                if align() != index {
                  history.write().push(align());
                  undone.write().clear();
                  align.set(index);
                }
              },
              "{name}"
            }
          }
        }
        p { role: "status", class: "rounded-md border border-border p-3 text-sm {position}",
          if zh { "段落{label}" } else { "{label} aligned" }
          for width in ["w-4/5", "w-full", "w-2/3"] {
            span { key: "{width}", class: "block leading-3", "aria-hidden": "true",
              span { class: "inline-block h-1 rounded-full bg-muted-foreground/30 {width}" }
            }
          }
        }
      }
      ButtonGroup {
        aria_label: if zh { "操作历史" } else { "History" },
        orientation: ButtonGroupOrientation::Vertical,
        class: "grow",
        ButtonGroupItem {
          disabled: history.read().is_empty(),
          onclick: move |_| {
            if let Some(previous) = history.write().pop() {
              undone.write().push(align());
              align.set(previous);
            }
          },
          if zh { "撤销" } else { "Undo" }
        }
        ButtonGroupItem {
          disabled: undone.read().is_empty(),
          onclick: move |_| {
            if let Some(next) = undone.write().pop() {
              history.write().push(align());
              align.set(next);
            }
          },
          if zh { "重做" } else { "Redo" }
        }
        ButtonGroupItem {
          disabled: history.read().is_empty() && undone.read().is_empty(),
          onclick: move |_| {
            history.write().clear();
            undone.write().clear();
          },
          if zh { "清空历史" } else { "Clear history" }
        }
      }
    }
  }
}
