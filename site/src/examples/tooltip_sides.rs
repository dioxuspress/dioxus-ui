use dioxus::prelude::*;
use dioxus_shadcn::{
  ButtonSize, ButtonVariant, Tooltip, TooltipContent, TooltipSide, TooltipTrigger, button_class,
  use_density,
};

#[component]
pub fn TooltipSidesDemo(#[props(default)] zh: bool) -> Element {
  let mut borders = use_signal(|| [true, false, false, false]);
  let sides = [
    (TooltipSide::Top, "Top", "顶部", "切换上边框"),
    (TooltipSide::Right, "Right", "右侧", "切换右边框"),
    (TooltipSide::Bottom, "Bottom", "底部", "切换下边框"),
    (TooltipSide::Left, "Left", "左侧", "切换左边框"),
  ];
  let trigger_class = button_class(
    ButtonVariant::Outline,
    ButtonSize::Sm,
    use_density(),
    "aria-pressed:bg-primary aria-pressed:text-primary-foreground",
  );
  let edge = |index: usize| if borders()[index] { "solid" } else { "dashed" };

  rsx! {
    div { class: "grid grid-cols-1 justify-items-center gap-4",
      div {
        role: "group",
        "aria-label": if zh { "切换边框" } else { "Toggle borders" },
        class: "flex flex-wrap justify-center gap-2",
        for (index, (side, en, cn, hint)) in sides.into_iter().enumerate() {
          Tooltip { key: "{en}", delay_ms: 150,
            TooltipTrigger {
              class: "{trigger_class}",
              "aria-pressed": borders()[index].to_string(),
              onclick: move |_| borders.write()[index] ^= true,
              if zh { "{cn}" } else { "{en}" }
            }
            TooltipContent { side,
              if zh { "{hint}" } else { "Toggle {en.to_lowercase()} border" }
            }
          }
        }
      }
      div {
        role: "img",
        "aria-label": if zh { "边框预览" } else { "Border preview" },
        class: "grid h-16 w-28 max-w-full content-center gap-1.5 border-2 border-muted-foreground/50 px-4",
        border_top_style: edge(0),
        border_right_style: edge(1),
        border_bottom_style: edge(2),
        border_left_style: edge(3),
        class: if borders()[0] { "border-t-primary" },
        class: if borders()[1] { "border-r-primary" },
        class: if borders()[2] { "border-b-primary" },
        class: if borders()[3] { "border-l-primary" },
        div { class: "h-1 w-2/3 rounded-full bg-foreground" }
        div { class: "h-1 rounded-full bg-muted-foreground/40" }
        div { class: "h-1 w-4/5 rounded-full bg-muted-foreground/40" }
      }
    }
  }
}
