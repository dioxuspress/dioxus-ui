use dioxus::prelude::*;
use dioxus_shadcn::{Label, TagsInput};

#[component]
pub fn TagsInputTopicsDemo(#[props(default)] zh: bool) -> Element {
  let mut topics = use_signal(|| vec!["dioxus".to_string(), "rust".to_string()]);
  let count = topics.read().len();
  // On 0.11.0 only Touch buttons use relative positioning and a larger pseudo-element.
  let targets = "[&_button.relative]:size-[48px] [&_button.relative]:rounded-[4px] [&_button.relative]:after:hidden";
  let focus = "focus-within:ring-[color:var(--dxui-focus,var(--foreground))] [&_:focus-visible]:outline-hidden [&_button:focus-visible]:ring-secondary-foreground";

  rsx! {
    div { class: "mx-auto grid w-full max-w-md grid-cols-1 gap-2 px-1 wrap-anywhere",
      lang: if zh { "zh" } else { "en" },
      div { class: "flex flex-wrap items-baseline justify-between gap-x-2 gap-y-1",
        Label { r#for: "tags-input-topics", if zh { "话题" } else { "Topics" } }
        span { role: "status", class: "text-xs text-muted-foreground tabular-nums",
          if zh { "{count} 个话题" } else if count == 1 { "1 topic" } else { "{count} topics" }
        }
      }
      TagsInput {
        id: "tags-input-topics",
        class: "[&_ul]:min-w-0 [&_li]:max-w-full [&_button]:shrink-0 [&_input.min-w-24]:min-w-[min(6rem,100%)] {targets} {focus}",
        "aria-describedby": "tags-input-hint",
        placeholder: if zh { "添加话题" } else { "Add topic" },
        remove_label: if zh { "移除" } else { "Remove" },
        tags: topics(),
        on_tags_change: move |tags| topics.set(tags),
      }
      p { id: "tags-input-hint", class: "text-sm text-pretty text-muted-foreground",
        if zh { "按回车或输入英文逗号添加话题。" } else { "Press Enter or type a comma to add a topic." }
      }
    }
  }
}
