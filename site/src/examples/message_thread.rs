use dioxus::prelude::*;
use dioxus_shadcn::{
  Bubble, BubbleAlign, BubbleContent, BubbleVariant, Message, MessageAlign, MessageAvatar,
  MessageContent, MessageFooter, MessageGroup, MessageHeader,
};

#[component]
pub fn MessageThreadDemo(#[props(default)] zh: bool) -> Element {
  rsx! {
    div { lang: if zh { "zh" } else { "en" }, class: "mx-auto max-w-lg wrap-anywhere",
      MessageGroup {
        Message { class: "flex-wrap",
          MessageAvatar { span { aria_hidden: "true", if zh { "林" } else { "L" } } }
          MessageContent { class: "flex-[1_1_10rem]",
            MessageHeader { class: "flex-wrap",
              bdi { class: "font-medium text-foreground", if zh { "小林" } else { "Lin" } }
              time { datetime: "10:02", "10:02" }
            }
            Bubble { variant: BubbleVariant::Secondary,
              BubbleContent { variant: BubbleVariant::Secondary,
                if zh { "海报上的日期看得清吗？" } else { "Can you read the date on the poster?" }
              }
            }
          }
        }
        Message { align: MessageAlign::End, class: "flex-wrap justify-start",
          MessageAvatar { if zh { "我" } else { "Me" } }
          MessageContent { align: MessageAlign::End, class: "flex-[1_1_10rem]",
            Bubble { align: BubbleAlign::End,
              BubbleContent {
                if zh { "可以，坐在后排也看得清。" } else { "Yes, even from the back row." }
              }
            }
            MessageFooter { class: "flex-wrap justify-end",
              time { datetime: "10:04", "10:04" }
              span { if zh { "已读" } else { "Read" } }
            }
          }
        }
      }
    }
  }
}
