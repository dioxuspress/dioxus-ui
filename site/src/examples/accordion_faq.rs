use dioxus::prelude::*;
use dioxus_shadcn::{Accordion, AccordionContent, AccordionItem, AccordionTrigger};

#[component]
pub fn AccordionFaqDemo(#[props(default)] zh: bool) -> Element {
  let questions = if zh {
    [
      ("copy", "可以修改组件源码吗？", "可以。用 dxui add 将源码复制到项目里，再按需修改。"),
      ("styling", "如何调整样式？", "用 Tailwind CSS v4 工具类调整布局，用主题变量统一配色。"),
      ("dark", "支持深色主题吗？", "支持。给父元素添加 dark 类即可。"),
    ]
  } else {
    [
      (
        "copy",
        "Can I edit the components?",
        "Yes. Run dxui add to copy the source into your app, then edit it there.",
      ),
      (
        "styling",
        "How do I change the style?",
        "Use Tailwind CSS v4 utilities for layout and theme tokens for color.",
      ),
      ("dark", "Is there a dark theme?", "Yes. Add the dark class to a parent element."),
    ]
  };

  rsx! {
    div { lang: if zh { "zh" } else { "en" }, class: "max-w-md wrap-anywhere",
      Accordion { default_value: "copy",
        for (value, question, answer) in questions {
          AccordionItem { key: "{value}", value,
            AccordionTrigger { class: "gap-2 text-start after:me-1 after:size-1.5 after:shrink-0 after:rotate-45 after:border-r-2 after:border-b-2 aria-expanded:after:rotate-225",
              "{question}"
            }
            AccordionContent { "{answer}" }
          }
        }
      }
    }
  }
}
