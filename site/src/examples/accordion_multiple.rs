use dioxus::prelude::*;
use dioxus_shadcn::{
  Accordion, AccordionContent, AccordionItem, AccordionTrigger, Button, ButtonSize, ButtonVariant,
};

#[component]
pub fn AccordionMultipleDemo(#[props(default)] zh: bool) -> Element {
  let mut open = use_signal(|| vec!["install".to_string(), "add".to_string()]);
  let count = open.read().len();
  let sections = [
    ("install", "Install the CLI", "安装命令行工具", "cargo install dioxus-shadcn-cli\ndxui init"),
    ("add", "Copy components", "复制组件", "dxui add button dialog tabs"),
    ("theme", "Add a theme", "添加主题", "dxui theme add nord"),
  ];

  rsx! {
    div {
      lang: if zh { "zh" } else { "en" },
      class: "grid max-w-md gap-3",
      div { class: "flex flex-wrap items-center justify-between gap-2",
        span { role: "status", class: "text-sm text-muted-foreground",
          if zh { "已展开 {count} 项，共 3 项" } else { "{count} of 3 open" }
        }
        div { class: "flex flex-wrap gap-2",
          Button {
            r#type: "button",
            variant: ButtonVariant::Outline,
            size: ButtonSize::Xs,
            class: "h-auto py-1.5",
            onclick: move |_| open.set(sections.iter().map(|s| s.0.to_string()).collect()),
            if zh { "全部展开" } else { "Expand all" }
          }
          Button {
            r#type: "button",
            variant: ButtonVariant::Ghost,
            size: ButtonSize::Xs,
            class: "h-auto py-1.5",
            onclick: move |_| open.set(Vec::new()),
            if zh { "全部收起" } else { "Collapse all" }
          }
        }
      }
      Accordion {
        class: "wrap-anywhere",
        multiple: true,
        values: Some(open()),
        on_values_change: move |next| open.set(next),
        for (i, (value, en, cn, commands)) in sections.into_iter().enumerate() {
          AccordionItem { key: "{value}", value,
            AccordionTrigger { class: "gap-2 text-start after:me-1 after:size-1.5 after:shrink-0 after:rotate-45 after:border-r-2 after:border-b-2 aria-expanded:after:rotate-225",
              if zh { "{i + 1}. {cn}" } else { "{i + 1}. {en}" }
            }
            AccordionContent {
              div { dir: "ltr", class: "grid gap-1 rounded-md bg-muted p-2 text-xs text-foreground",
                for command in commands.lines() {
                  code { "{command}" }
                }
              }
            }
          }
        }
      }
    }
  }
}
