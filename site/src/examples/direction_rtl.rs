use dioxus::prelude::*;
use dioxus_shadcn::{Direction, Tabs, TabsContent, TabsList, TabsTrigger, TextDirection};

#[component]
pub fn DirectionRtlDemo(#[props(default)] zh: bool) -> Element {
  let mut rtl = use_signal(|| true);
  let dir = if rtl() { TextDirection::Rtl } else { TextDirection::Ltr };
  let directions =
    if zh { ["从左到右", "从右到左"] } else { ["Left to right", "Right to left"] };
  let stops = [
    (
      "1",
      "09:00",
      if zh { "港口" } else { "Harbor" },
      "M12 3v13M12 3l8 10h-8M9 6l-6 7h6M2 16h20l-3 4H5Z",
    ),
    (
      "2",
      "12:30",
      if zh { "集市" } else { "Market" },
      "M4 11v10h16V11M2 9l2-6h16l2 6a5 5 0 0 1-10 0A5 5 0 0 1 2 9ZM9 21v-5h6v5",
    ),
    (
      "3",
      "17:00",
      if zh { "灯塔" } else { "Beacon" },
      "M5 21h14M8 21l2-11h4l2 11M8 10h8M9 10V5l3-3 3 3v5M2 5l4 1M2 9l4-1M22 5l-4 1M22 9l-4-1",
    ),
  ];

  rsx! {
    div {
      lang: if zh { "zh" } else { "en" },
      class: "mx-auto grid w-full max-w-sm grid-cols-1 gap-4 text-sm text-foreground wrap-anywhere",
      div { class: "flex flex-wrap justify-center gap-1",
        for (i, label) in directions.into_iter().enumerate() {
          button {
            r#type: "button",
            class: "min-h-11 max-w-full cursor-pointer rounded-full border border-border px-3 py-1 font-medium hover:border-foreground focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-foreground aria-pressed:border-foreground aria-pressed:bg-foreground aria-pressed:text-background forced-colors:aria-pressed:underline",
            "aria-pressed": (rtl() == (i == 1)).to_string(),
            onclick: move |_| rtl.set(i == 1),
            "{label}"
          }
        }
      }
      // Published 0.11.0 needs explicit outlines and a forced-color selection cue.
      Direction { dir,
        Tabs { default_value: "1",
          TabsList {
            class: "grid h-auto w-full grid-cols-3",
            "aria-label": if zh { "行程站点" } else { "Itinerary stops" },
            for (value, ..) in stops {
              TabsTrigger {
                key: "{value}",
                value,
                class: "min-h-11 min-w-0 cursor-pointer px-1 text-foreground transition-none focus-visible:outline-solid focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-foreground aria-selected:bg-foreground aria-selected:font-bold aria-selected:text-background forced-colors:aria-selected:underline",
                "{value}"
              }
            }
          }
          for (value, time, stop, icon) in stops {
            TabsContent {
              key: "{value}",
              value,
              class: "rounded-xl border border-border bg-card p-3 text-card-foreground focus-visible:outline-solid focus-visible:outline-2 focus-visible:outline-foreground",
              div { class: "flex flex-wrap items-center gap-3",
                svg {
                  class: "size-9", "aria-hidden": "true", view_box: "0 0 24 24",
                  fill: "none", stroke: "currentColor", stroke_width: "1.5",
                  stroke_linecap: "round", stroke_linejoin: "round",
                  path { d: icon }
                }
                div { class: "min-w-0",
                  time { dir: "ltr", class: "tabular-nums", "{time}" }
                  p { class: "text-lg font-semibold", "{stop}" }
                }
              }
            }
          }
        }
      }
      p { class: "flex flex-wrap items-center justify-center gap-2",
        if zh { "下一站" } else { "Next stop" }
        kbd { class: "rounded-md border border-border px-2 shadow-sm",
          if rtl() { "←" } else { "→" }
        }
      }
    }
  }
}
