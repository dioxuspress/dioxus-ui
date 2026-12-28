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
  // Also reserve the dot targets on 0.11.0.
  let (dot, controls) = if use_density() == UiDensity::Touch {
    ("m-4.5 shrink-0", "flex w-full max-w-64 flex-wrap items-center justify-between")
  } else {
    ("", "flex items-center gap-2")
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
      CarouselViewport { class: "h-32",
        CarouselContent { class: "h-32",
          for (index, (title, detail)) in tips.into_iter().enumerate() {
            CarouselItem {
              key: "{index}",
              index,
              "aria-label": if zh { format!("第 {} 张，共 {count} 张", index + 1) } else { format!("{} of {count}", index + 1) },
              "aria-roledescription": if zh { "幻灯片" } else { "slide" },
              div { class: "flex h-full flex-col justify-center gap-1 rounded-xl border border-border bg-card px-4 text-card-foreground",
                p { class: "font-semibold", "{title}" }
                p { class: "text-sm", "{detail}" }
              }
            }
          }
        }
      }
      div { class: "flex flex-wrap items-center justify-center gap-2",
        div { class: controls,
          CarouselPrevious { "aria-label": if zh { "上一张" } else { "Previous slide" }, "↑" }
          for index in 0..count {
            CarouselIndicator {
              key: "{index}",
              index,
              class: dot,
              "aria-label": if zh { format!("显示第 {} 张", index + 1) } else { format!("Show slide {}", index + 1) },
            }
          }
          CarouselNext { "aria-label": if zh { "下一张" } else { "Next slide" }, "↓" }
        }
        span { role: "status", class: "text-xs text-muted-foreground tabular-nums",
          "{current() + 1} / {count} · "
          if zh { "循环" } else { "Looping" }
        }
      }
    }
  }
}
