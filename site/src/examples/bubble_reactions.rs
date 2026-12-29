use dioxus::prelude::*;
use dioxus_shadcn::{
  Bubble, BubbleAlign, BubbleContent, BubbleGroup, BubbleReactionAlign, BubbleReactionSide,
  BubbleReactions, BubbleVariant,
};

#[component]
pub fn BubbleReactionsDemo(#[props(default)] zh: bool) -> Element {
  rsx! {
    div { lang: if zh { "zh" } else { "en" }, class: "mx-auto max-w-md wrap-anywhere",
      BubbleGroup { class: "gap-4",
        Bubble { variant: BubbleVariant::Outline, class: "w-fit",
          BubbleContent { variant: BubbleVariant::Outline,
            if zh { "周五中午前定稿。" } else { "Final artwork is due Friday at noon." }
          }
          BubbleReactions { side: BubbleReactionSide::Top, align: BubbleReactionAlign::Start,
            if zh { "小林已置顶" } else { "Pinned by Lin" }
          }
        }
        Bubble { align: BubbleAlign::End, class: "w-fit ms-auto",
          BubbleContent { if zh { "蓝色海报已定稿。" } else { "The blue poster is ready." } }
          BubbleReactions { class: "flex-wrap justify-center gap-x-3",
            span { if zh { "3 人点赞" } else { "3 likes" } }
            span { if zh { "1 人收藏" } else { "1 save" } }
          }
        }
        Bubble { variant: BubbleVariant::Muted, class: "w-fit",
          BubbleContent { variant: BubbleVariant::Muted,
            if zh { "小林已下载样稿。" } else { "Lin downloaded the proof." }
          }
          BubbleReactions { align: BubbleReactionAlign::End,
            if zh { "2 分钟前" } else { "2 minutes ago" }
          }
        }
        Bubble { variant: BubbleVariant::Ghost,
          BubbleContent { variant: BubbleVariant::Ghost,
            if zh { "讨论已结束。" } else { "Discussion closed." }
          }
        }
      }
    }
  }
}
