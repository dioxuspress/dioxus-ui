use dioxus::prelude::*;
use dioxus_shadcn::{
  Badge, BadgeStyle, BadgeVariant, Timeline, TimelineContent, TimelineItem, TimelineMarker,
  TimelineTime,
};

#[component]
pub fn TimelineCardsDemo(#[props(default)] zh: bool) -> Element {
  let updates = if zh {
    [
      ("2026-11-10", "11月10日", "等高线", "已上线", "每隔 20 米标出海拔。", BadgeVariant::Success),
      ("2026-11-18", "11月18日", "岔路口", "测试中", "靠近路口时提醒转向。", BadgeVariant::Info),
      ("2026-11-24", "11月24日", "夜间地图", "计划中", "日落后切换到深色。", BadgeVariant::Outline),
    ]
  } else {
    [
      ("2026-11-10", "Nov 10", "Contours", "Live", "Lines every 20 m.", BadgeVariant::Success),
      (
        "2026-11-18",
        "Nov 18",
        "Trail forks",
        "Beta",
        "Get a cue before each turn.",
        BadgeVariant::Info,
      ),
      ("2026-11-24", "Nov 24", "Night map", "Next", "Dim the map at dusk.", BadgeVariant::Outline),
    ]
  };

  rsx! {
    Timeline {
      class: "mx-auto w-full max-w-lg wrap-anywhere",
      aria_label: if zh { "地图更新" } else { "Map updates" },
      for (date, day, title, status, detail, variant) in updates {
        TimelineItem { key: "{date}", class: "grid-cols-[min(38%,5rem)_1rem_minmax(0,1fr)] gap-x-[min(3%,0.75rem)]",
          TimelineTime { datetime: date, class: "text-end tabular-nums", "{day}" }
          TimelineMarker {}
          TimelineContent { class: "pb-5 @max-[24em]/timeline:pt-1",
            div {
              class: "rounded-lg border border-border bg-card px-[min(6%,0.875rem)] py-3 text-card-foreground",
              class: if variant == BadgeVariant::Outline { "border-dashed" } else { "shadow-sm" },
              div { class: "flex flex-wrap items-center justify-between gap-2",
                p { class: "text-sm font-semibold", "{title}" }
                Badge { variant, style: BadgeStyle::Soft, class: "px-1.5", "{status}" }
              }
              p { class: "mt-1 text-xs leading-5 text-muted-foreground", "{detail}" }
            }
          }
        }
      }
    }
  }
}
