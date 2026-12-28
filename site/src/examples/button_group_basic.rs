use dioxus::prelude::*;
use dioxus_shadcn::{ButtonGroup, ButtonGroupItem, ButtonGroupOrientation};

#[component]
pub fn ButtonGroupBasicDemo(#[props(default)] zh: bool) -> Element {
  let choices = [
    ("text-left", if zh { "左对齐" } else { "Left" }, "M3 4h11M3 10h14M3 16h8"),
    ("text-center", if zh { "居中" } else { "Center" }, "M4.5 4h11M3 10h14M6 16h8"),
    ("text-right", if zh { "右对齐" } else { "Right" }, "M6 4h11M3 10h14M9 16h8"),
  ];
  let mut align = use_signal(|| 0_usize);
  let mut history = use_signal(Vec::new);
  let mut undone = use_signal(Vec::new);
  let (position, label, _) = choices[align()];

  rsx! {
    div { class: "mx-auto flex max-w-lg flex-wrap items-start gap-4 p-1 wrap-anywhere",
      lang: if zh { "zh" } else { "en" },
      div { class: "@container grid min-w-0 grow basis-52 grid-cols-1 gap-2",
        ButtonGroup { aria_label: if zh { "文本对齐" } else { "Text alignment" },
          for (index, (class, name, path)) in choices.into_iter().enumerate() {
            ButtonGroupItem {
              key: "{class}",
              class: "min-w-[48px] flex-1 px-1 aria-pressed:bg-primary aria-pressed:text-primary-foreground",
              "aria-pressed": (align() == index).to_string(),
              onclick: move |_| {
                if align() != index {
                  history.write().push(align());
                  undone.write().clear();
                  align.set(index);
                }
              },
              span { class: "@max-[14em]:sr-only", "{name}" }
              svg {
                class: "size-5 @[14em]:hidden",
                "aria-hidden": "true",
                view_box: "0 0 20 20",
                stroke: "currentColor",
                stroke_width: "2",
                stroke_linecap: "round",
                path { d: path }
              }
            }
          }
        }
        p { role: "status", class: "rounded-md border border-border p-[min(5cqi,0.75rem)] text-sm {position}",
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
