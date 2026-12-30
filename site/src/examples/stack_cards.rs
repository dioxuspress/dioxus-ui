use dioxus::prelude::*;
use dioxus_shadcn::{Stack, StackAlign};

#[component]
pub fn StackCardsDemo(#[props(default)] zh: bool) -> Element {
  let mut rtl = use_signal(|| false);
  let directions =
    if zh { ["从左到右", "从右到左"] } else { ["Left to right", "Right to left"] };
  let labels =
    if zh { ["上方", "下方", "行首", "行尾"] } else { ["Top", "Bottom", "Start", "End"] };
  // Published 0.11.0 uses physical offsets and scales from the center.
  let legacy = StackAlign::End.class().contains("]:translate-x-2");
  let mut sides = [StackAlign::Top, StackAlign::Bottom, StackAlign::Start, StackAlign::End];
  if legacy && rtl() {
    sides.swap(2, 3);
  }

  rsx! {
    div {
      lang: if zh { "zh" } else { "en" },
      class: "@container mx-auto grid w-full max-w-xl gap-4 text-sm font-medium text-foreground wrap-anywhere",
      div { class: "flex flex-wrap justify-center gap-1",
        for (i, label) in directions.into_iter().enumerate() {
          button {
            r#type: "button",
            class: "min-h-11 max-w-full cursor-pointer rounded-full border border-border bg-background px-3 py-1 hover:border-foreground focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-foreground aria-pressed:border-foreground aria-pressed:bg-foreground aria-pressed:text-background forced-colors:aria-pressed:underline",
            "aria-pressed": if rtl() == (i == 1) { "true" } else { "false" },
            onclick: move |_| rtl.set(i == 1),
            "{label}"
          }
        }
      }
      div { class: "grid grid-cols-1 gap-y-3 @[14rem]:grid-cols-2",
        for (i, align) in sides.into_iter().enumerate() {
          figure { class: "mx-auto grid w-full max-w-60 gap-5 px-5 pt-5",
            Stack {
              align,
              dir: if rtl() { "rtl" } else { "ltr" },
              class: if legacy { legacy_styles(align) } else { String::new() },
              div { class: "overflow-hidden rounded-xl border border-border bg-card shadow-sm",
                svg {
                  class: "block aspect-2/1 w-full",
                  "aria-hidden": "true",
                  view_box: "0 0 160 80",
                  rect { width: "160", height: "80", fill: ["#ffd6ac", "#bfe6f4", "#f8c4cc", "#cbcfef"][i] }
                  circle { cx: ["110", "46", "80", "118"][i], cy: "29", r: "16", fill: "#fff6d9" }
                  path { d: "M0 62 48 20 79 49 111 34 160 60V80H0Z", fill: ["#e47647", "#3a91af", "#c95473", "#746eba"][i] }
                  path { d: "M0 42Q42 62 76 58T160 44V80H0Z", fill: "#153444" }
                  path { d: "M0 73Q47 57 95 70T160 61V80H0Z", fill: "#2a626a" }
                }
              }
              div { "aria-hidden": "true", class: "rounded-xl border border-border bg-primary" }
              div { "aria-hidden": "true", class: "rounded-xl border border-border bg-foreground" }
            }
            figcaption { class: "text-center", "{labels[i]}" }
          }
        }
      }
    }
  }
}

fn legacy_styles(align: StackAlign) -> String {
  let origin = match align {
    StackAlign::Top => "[&>*]:origin-top",
    StackAlign::Bottom => "[&>*]:origin-bottom",
    StackAlign::Start => "[&>*]:origin-left",
    StackAlign::End => "[&>*]:origin-right",
  };
  format!(
    "{origin} [&>*]:motion-reduce:transition-none [&>*]:in-[[data-dxui-motion=off]]:transition-none"
  )
}
