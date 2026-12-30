use dioxus::prelude::*;
use dioxus_shadcn::{Marker, MarkerContent, MarkerIcon, MarkerVariant};

#[component]
pub fn MarkerVariantsDemo(#[props(default)] zh: bool) -> Element {
  let row = "px-[min(5%,0.75rem)] @max-[10em]:flex-col @max-[10em]:text-center";
  rsx! {
    div {
      lang: if zh { "zh" } else { "en" },
      class: "@container mx-auto grid max-w-md grid-cols-1 gap-3 wrap-anywhere",
      Marker { class: row,
        MarkerIcon {
          svg { class: "h-4 w-4", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2",
            circle { cx: "12", cy: "12", r: "9" }
            path { d: "M12 8h.01M11 12h1v4h1" }
          }
        }
        MarkerContent { class: "whitespace-normal text-balance",
          if zh { "Ada 加入了会话" } else { "Ada joined the conversation" }
        }
      }
      Marker { variant: MarkerVariant::Border, class: row,
        MarkerIcon {
          svg { class: "h-4 w-4", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2",
            path { d: "M12 17v5M9 3h6l-1 7 4 3H6l4-3z" }
          }
        }
        MarkerContent { class: "whitespace-normal text-balance",
          if zh { "Grace 已置顶" } else { "Pinned by Grace" }
        }
      }
      Marker { variant: MarkerVariant::Separator,
        MarkerContent { if zh { "今天" } else { "Today" } }
      }
    }
  }
}
