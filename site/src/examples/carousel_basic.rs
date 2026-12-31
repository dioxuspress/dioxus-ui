use dioxus::prelude::*;
use dioxus_shadcn::{
  Carousel, CarouselContent, CarouselIndicator, CarouselItem, CarouselNext, CarouselPrevious,
  CarouselViewport, UiDensity, use_density,
};

#[component]
pub fn CarouselBasicDemo(#[props(default)] zh: bool) -> Element {
  let slides = [
    ("Dawn", "黎明", 89, 97),
    ("Morning", "上午", 128, 62),
    ("Noon", "正午", 176, 43),
    ("Dusk", "黄昏", 230, 94),
  ];
  let count = slides.len();
  // Center the arrows on the 320 × 140 drawing when there is room.
  let arrow = "@[14rem]:absolute @[14rem]:top-[21.875cqw] @[14rem]:-translate-y-1/2 text-xl disabled:bg-muted disabled:text-muted-foreground disabled:opacity-100 disabled:shadow-none";
  // Reserve 44 px per dot even when the visible dot grows with the text.
  let dot = if use_density() == UiDensity::Touch {
    "m-[calc(22px-0.25rem)] shrink-0 after:size-[44px]"
  } else {
    ""
  };

  rsx! {
    Carousel {
      class: "@container max-w-xs",
      "aria-label": if zh { "山间一日" } else { "A day in the mountains" },
      "aria-roledescription": if zh { "轮播" } else { "carousel" },
      count,
      div { class: "relative flex flex-wrap justify-center gap-2",
        CarouselViewport { class: "w-full rounded-xl bg-muted",
          CarouselContent {
            for (index, (title, name, x, y)) in slides.into_iter().enumerate() {
              CarouselItem {
                key: "{index}",
                index,
                "aria-roledescription": if zh { "幻灯片" } else { "slide" },
                "aria-label": if zh { format!("第 {} 张，共 {count} 张", index + 1) } else { format!("{} of {count}", index + 1) },
                div {
                  svg {
                    view_box: "0 0 320 140",
                    class: "w-full text-primary",
                    fill: "currentColor",
                    "aria-hidden": "true",
                    circle { cx: "{x}", cy: "{y}", r: "21", class: "text-chart-2" }
                    path { d: "M0 112 68 74 103 93 182 61 245 97 320 63V140H0Z", opacity: "0.35" }
                    path { d: "M0 94 84 111 141 88 215 119 320 90V140H0Z", opacity: "0.65" }
                    path { d: "M0 140V119L72 102 146 128 241 100 320 124V140Z" }
                  }
                  p { class: "py-2 text-center font-medium wrap-anywhere text-foreground",
                    if zh { "{name}" } else { "{title}" }
                  }
                }
              }
            }
          }
        }
        CarouselPrevious {
          class: "{arrow} @[14rem]:start-2",
          "aria-label": if zh { "上一张" } else { "Previous slide" },
          "‹"
        }
        CarouselNext {
          class: "{arrow} @[14rem]:end-2",
          "aria-label": if zh { "下一张" } else { "Next slide" },
          "›"
        }
      }
      div { class: "mt-2 flex flex-wrap justify-center gap-[min(0.5rem,4%)]",
        for index in 0..count {
          CarouselIndicator {
            key: "{index}",
            index,
            class: dot,
            "aria-label": if zh { format!("显示第 {} 张", index + 1) } else { format!("Show slide {}", index + 1) },
          }
        }
      }
    }
  }
}
