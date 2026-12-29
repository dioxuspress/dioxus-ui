use dioxus::prelude::*;
use dioxus_shadcn::{
  Carousel, CarouselContent, CarouselIndicator, CarouselItem, CarouselNext, CarouselOrientation,
  CarouselPrevious, CarouselViewport, UiDensity, use_density,
};

#[component]
pub fn CarouselVerticalDemo(#[props(default)] zh: bool) -> Element {
  let mut current = use_signal(|| 0_usize);
  let tips = if zh {
    [
      ("逐张浏览", "聚焦任意按钮，按上下方向键切换。"),
      ("直接跳转", "按 Tab 键移到目标圆点，再按回车键。"),
      ("循环浏览", "在最后一张按向下键，回到第一张。"),
    ]
  } else {
    [
      ("One slide at a time", "Focus any button and press the up or down arrow key."),
      ("Jump to a slide", "Tab to a dot and press Enter to show that slide."),
      ("Loop back", "Press the down arrow on the last slide to return to the first."),
    ]
  };
  let count = tips.len();
  // Reserve 44 px per dot even when the visible dot grows with the text.
  let (dot, dots) = if use_density() == UiDensity::Touch {
    ("m-[calc(22px-0.25rem)] shrink-0 after:size-[44px]", "flex")
  } else {
    ("", "flex gap-2")
  };

  rsx! {
    Carousel {
      class: "max-w-sm",
      "aria-label": if zh { "轮播操作提示" } else { "Carousel tips" },
      "aria-roledescription": if zh { "轮播" } else { "carousel" },
      count,
      looping: true,
      orientation: CarouselOrientation::Vertical,
      index: Some(current()),
      on_index_change: move |next| current.set(next),
      CarouselViewport {
        // One grid cell gives every slide the height of the tallest tip.
        CarouselContent { class: "grid grid-cols-1",
          for (index, (title, detail)) in tips.into_iter().enumerate() {
            CarouselItem {
              key: "{index}",
              index,
              class: "col-start-1 row-start-1",
              style: "translate: 0 {index * 100}%;",
              "aria-label": if zh { format!("第 {} 张，共 {count} 张", index + 1) } else { format!("{} of {count}", index + 1) },
              "aria-roledescription": if zh { "幻灯片" } else { "slide" },
              div { class: "flex h-full min-h-28 flex-col justify-center gap-1 rounded-xl border border-border bg-card px-[min(1rem,5%)] py-3 wrap-anywhere text-card-foreground",
                p { class: "font-semibold", "{title}" }
                p { class: "text-sm", "{detail}" }
              }
            }
          }
        }
      }
      div { class: "mt-2 flex flex-wrap items-center justify-center gap-2",
        div { class: "flex items-center gap-2",
          CarouselPrevious { "aria-label": if zh { "上一张" } else { "Previous slide" }, "↑" }
          CarouselNext { "aria-label": if zh { "下一张" } else { "Next slide" }, "↓" }
        }
        div { class: dots,
          for index in 0..count {
            CarouselIndicator {
              key: "{index}",
              index,
              class: dot,
              "aria-label": if zh { format!("显示第 {} 张", index + 1) } else { format!("Show slide {}", index + 1) },
            }
          }
        }
        span { role: "status", class: "text-xs text-muted-foreground tabular-nums",
          "{current() + 1} / {count} · "
          if zh { "循环" } else { "Looping" }
        }
      }
    }
  }
}
