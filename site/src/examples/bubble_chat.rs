use dioxus::prelude::*;
use dioxus_shadcn::{Bubble, BubbleAlign, BubbleContent, BubbleGroup, BubbleReactions, BubbleVariant};

#[component]
pub fn BubbleChatDemo(#[props(default)] zh: bool) -> Element {
  rsx! {
    div { lang: if zh { "zh" } else { "en" }, class: "mx-auto max-w-md wrap-anywhere",
      BubbleGroup {
        Bubble { variant: BubbleVariant::Secondary,
          BubbleContent { variant: BubbleVariant::Secondary,
            if zh { "海报用哪一版？" } else { "Which poster should we print?" }
          }
        }
        Bubble { align: BubbleAlign::End, class: "w-fit ms-auto",
          BubbleContent { if zh { "蓝色的那版。" } else { "The blue one." } }
          BubbleReactions { if zh { "2 人赞同" } else { "2 agree" } }
        }
        Bubble { variant: BubbleVariant::Tinted,
          BubbleContent { variant: BubbleVariant::Tinted,
            if zh { "我把样稿发给你。" } else { "I’ll send you the proof." }
          }
        }
        Bubble { variant: BubbleVariant::Destructive,
          BubbleContent { variant: BubbleVariant::Destructive,
            if zh { "样稿发送失败，文件过大。" } else { "Not sent. The file is too large." }
          }
        }
      }
    }
  }
}
