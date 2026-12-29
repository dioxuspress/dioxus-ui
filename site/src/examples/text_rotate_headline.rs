use dioxus::prelude::*;
use dioxus_shadcn::{Button, ButtonVariant, TextRotate};

#[component]
pub fn TextRotateHeadlineDemo(#[props(default)] zh: bool) -> Element {
  let mut pinned = use_signal(|| None::<usize>);
  let words = if zh {
    ["网页开发", "桌面开发", "移动开发"]
  } else {
    ["the web", "desktop", "mobile"]
  };
  let choices = [
    (None, "Auto", "自动"),
    (Some(0), "Web", "网页端"),
    (Some(1), "Desktop", "桌面端"),
    (Some(2), "Mobile", "移动端"),
  ];

  rsx! {
    div {
      lang: if zh { "zh" } else { "en" },
      class: "@container grid w-full grid-cols-1 justify-items-center gap-4 text-center wrap-anywhere",
      h2 { class: "flex max-w-full flex-wrap justify-center gap-x-1.5 text-xl font-bold tracking-tight @[12rem]:text-2xl",
        if zh { "Dioxus" } else { "Dioxus for " }
        TextRotate {
          index: pinned(),
          // Let the buttons own pausing. Hover while pinned can stall Auto on 0.11.0.
          pause_on_hover: false,
          class: "max-w-full wrap-anywhere",
          items: words.into_iter().map(String::from).collect::<Vec<_>>(),
        }
      }
      div {
        role: "group",
        "aria-label": if zh { "轮播或固定平台" } else { "Rotate or pin a platform" },
        class: "flex flex-wrap justify-center gap-1",
        for (index, en, cn) in choices {
          Button {
            key: "{en}",
            r#type: "button",
            variant: if pinned() == index { ButtonVariant::Primary } else { ButtonVariant::Ghost },
            class: "min-w-[48px] max-w-full px-1.5 focus-visible:outline-hidden forced-colors:aria-pressed:underline",
            "aria-pressed": (pinned() == index).to_string(),
            onclick: move |_| pinned.set(index),
            if zh { "{cn}" } else { "{en}" }
          }
        }
      }
    }
  }
}
