use dioxus::prelude::*;
use dioxus_shadcn::{Diff, DiffAfter, DiffBefore};

#[component]
pub fn DiffCompareDemo(#[props(default)] zh: bool) -> Element {
  let mut position = use_signal(|| 50.0);
  let lighthouse = rsx! {
    svg {
      class: "absolute inset-0 size-full", view_box: "0 0 320 180", preserve_aspect_ratio: "xMidYMid slice",
      "aria-hidden": "true", stroke_linejoin: "round",
      rect { width: "320", height: "180", fill: "#ffdfb4" }
      circle { cx: "230", cy: "62", r: "38", fill: "#ff855b" }
      path { d: "M0 105 68 84 165 113 262 82 320 91V130H0Z", fill: "#cd9390" }
      path { d: "M0 115H320V180H0Z", fill: "#32858e" }
      path { d: "M184 121H276L206 127H248L218 134H242L224 140 231 145 193 132H215Z", fill: "#ffc583" }
      path { d: "M74 110 82 46H100L108 110Z", fill: "#fff9e6" }
      path { d: "M80 62H102L104 78H78Z", fill: "#e25237" }
      path { d: "M76 42H106V48H76ZM80 29 91 20 102 29V42H80ZM88 87H94V110H88Z", fill: "#16314b" }
      rect { x: "84", y: "31", width: "14", height: "9", fill: "#ffcb71" }
      path { d: "M0 79 44 98 112 100 175 141 0 172Z", fill: "#21605b" }
      path { d: "M0 116 56 108 136 135 79 147 301 165 320 157V180H0Z", fill: "#16314b" }
      path { d: "M140 40q6 -2 11 4 2 -7 9 -7M165 55q5 -1 8 3 2 -5 7 -5", fill: "none", stroke: "#16314b", stroke_width: "2" }
    }
  };

  rsx! {
    figure { lang: if zh { "zh" } else { "en" }, class: "@container grid max-w-lg gap-2",
      Diff {
        // Keep the grip visible with the published 0.11.0 styles too.
        class: "aspect-video border border-border [&>input]:px-[8px] [&>input+div+div]:size-[28px] [&>input+div+div]:left-[clamp(16px,var(--diff-position),100%_-_16px)] forced-colors:[&>input+div]:[background-color:CanvasText] forced-colors:[&>input:focus-visible+div+div]:[outline:2px_solid_Highlight]",
        position: position(),
        label: if zh { "对比灯塔线稿和彩稿" } else { "Compare the lighthouse sketch and color illustration" },
        on_position_change: move |value| position.set(value),
        DiffBefore { class: "relative text-muted-foreground [&_svg>*]:fill-background [&_svg>*]:stroke-current",
          {lighthouse.clone()}
        }
        DiffAfter { class: "relative forced-color-adjust-none", {lighthouse} }
      }
      figcaption {
        dir: "ltr",
        class: "grid grid-cols-[1fr_auto_1fr] items-center text-xs font-medium text-muted-foreground @max-[9rem]:grid-cols-2 @min-[15rem]:text-sm",
        span { if zh { "线稿" } else { "Sketch" } }
        span { class: "text-center text-foreground tabular-nums @max-[9rem]:col-span-full @max-[9rem]:row-start-2", "{position}%" }
        span { class: "text-right", if zh { "彩稿" } else { "Color" } }
      }
    }
  }
}
