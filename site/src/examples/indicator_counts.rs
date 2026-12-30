use dioxus::prelude::*;
use dioxus_shadcn::{
  Avatar, AvatarFallback, Badge, BadgeVariant, Button, ButtonVariant, Indicator, IndicatorItem,
  IndicatorPlacement, Status, StatusSize, StatusVariant,
};

#[component]
pub fn IndicatorCountsDemo(#[props(default)] zh: bool) -> Element {
  let mut unread = use_signal(|| true);
  let label = match (zh, unread()) {
    (false, true) => "Inbox, 3 unread. Mark all as read",
    (false, false) => "Inbox, all read. Restore 3 unread",
    (true, true) => "收件箱，3 条未读。全部标为已读",
    (true, false) => "收件箱，全部已读。恢复 3 条未读",
  };

  rsx! {
    div {
      lang: if zh { "zh" } else { "en" },
      class: "flex flex-wrap items-center justify-center gap-6 py-4",
      Indicator { class: "me-4",
        Button {
          r#type: "button",
          variant: ButtonVariant::Outline,
          "aria-label": label,
          title: label,
          onclick: move |_| unread.toggle(),
          if zh { "收件箱" } else { "Inbox" }
        }
        if unread() {
          IndicatorItem { class: "pointer-events-none flex", "aria-hidden": "true",
            Badge { class: "rounded-full px-1.5", variant: BadgeVariant::Destructive, "3" }
          }
        }
      }
      Indicator {
        Avatar { AvatarFallback { "JD" } }
        IndicatorItem { placement: IndicatorPlacement::BottomEnd, class: "flex",
          Status {
            class: "ring-2 ring-background",
            variant: StatusVariant::Success,
            size: StatusSize::Lg,
            label: if zh { "在线" } else { "Online" },
          }
        }
      }
      Indicator { class: "ms-6",
        span { class: "grid size-18 place-items-center rounded-md border border-border text-sm text-muted-foreground",
          if zh { "内容" } else { "Content" }
        }
        IndicatorItem { placement: IndicatorPlacement::TopStart, class: "flex",
          Badge { variant: BadgeVariant::Info, if zh { "上新" } else { "New" } }
        }
      }
    }
  }
}
