use dioxus::prelude::*;
use dioxus_shadcn::{MockupBrowser, MockupCode, MockupCodeLine, MockupPhone};

#[component]
pub fn MockupFramesDemo(#[props(default)] zh: bool) -> Element {
  let title = if zh { "港口漫步" } else { "Harbor walk" };
  let cover = rsx! {
    svg { class: "w-full text-primary", view_box: "0 0 240 112", "aria-hidden": "true",
      circle { cx: "162", cy: "44", r: "32", class: "fill-warning" }
      path { d: "M0 66 48 38 128 72 198 46 240 62V112H0Z", fill: "currentColor", opacity: ".25" }
      path { d: "M0 74H240V112H0Z M76 70 106 22V70Z M111 39 131 70H111Z", fill: "currentColor" }
      path { d: "M67 74H138L128 83H78Z M146 90H193 M123 100H162", class: "fill-background stroke-background", stroke_width: "2" }
    }
    p { class: "mt-3 text-lg font-semibold", "{title}" }
    p { class: "text-sm text-muted-foreground", if zh { "沿着老码头走 3 公里" } else { "3 km along the old pier" } }
  };

  rsx! {
    div { lang: if zh { "zh" } else { "en" }, class: "flex flex-wrap items-center gap-6 wrap-anywhere",
      div { class: "grid min-w-0 flex-[1_1_20rem] grid-cols-1 gap-6",
        MockupBrowser {
          url: "localhost:8080",
          class: "[&>div]:flex-wrap [&_.truncate]:w-fit [&_.truncate]:whitespace-normal",
          content_class: "p-[min(5%,1.5rem)] text-center",
          {cover.clone()}
        }
        MockupCode {
          role: "region", aria_label: if zh { "预览命令" } else { "Preview commands" },
          dir: "ltr", tabindex: "0", class: "[&>pre]:min-w-full [&>pre]:w-max",
          MockupCodeLine { prefix: "$", "dxui add mockup" }
          MockupCodeLine { prefix: "$", highlight: true, "dx serve --platform web" }
        }
      }
      MockupPhone {
        class: "w-52 max-w-full [&>.absolute]:max-w-[60%]",
        display_class: "flex flex-col justify-center p-[5%] text-center",
        {cover}
      }
    }
  }
}
