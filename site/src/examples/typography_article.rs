use dioxus::prelude::*;
use dioxus_shadcn::{
  TypographyBlockquote, TypographyH2, TypographyH3, TypographyInlineCode, TypographyLead,
  TypographyMuted, TypographyP, TypographyProse,
};

#[component]
pub fn TypographyArticleDemo(#[props(default)] zh: bool) -> Element {
  rsx! {
    article { lang: if zh { "zh" } else { "en" }, class: "mx-auto max-w-prose",
      TypographyProse { class: "wrap-anywhere",
        TypographyH2 { if zh { "港口漫步" } else { "Harbor walk" } }
        TypographyLead { class: "mt-3",
          if zh { "从老码头到灯塔，沿海走 3 公里。" }
          else { "Follow the shore for 3 km from the old pier to the lighthouse." }
        }
        TypographyH3 { class: "mt-6", if zh { "出发前" } else { "Before you go" } }
        TypographyP { class: "mt-2",
          if zh { "把路线文件 " } else { "Save " }
          TypographyInlineCode { class: "inline-block max-w-full wrap-anywhere", "route.gpx" }
          if zh { " 存到手机上，离线也能看地图。" } else { " on your phone to use the map offline." }
        }
        TypographyBlockquote {
          if zh { "听到第一声汽笛时，回头看看码头上的晨光。" }
          else { "At the first ferry whistle, turn back to see the morning light on the pier." }
        }
        TypographyMuted { class: "mt-4", if zh { "步行约 45 分钟" } else { "About 45 minutes on foot" } }
      }
    }
  }
}
