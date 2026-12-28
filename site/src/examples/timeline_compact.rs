use dioxus::prelude::*;
use dioxus_shadcn::{Timeline, TimelineContent, TimelineItem, TimelineMarker, TimelineTime};

#[component]
pub fn TimelineCompactDemo(#[props(default)] zh: bool) -> Element {
  let events = if zh {
    [
      ("09:14", "测试通过", "全部 12 项检查通过。", "bg-success"),
      ("09:18", "灰度发布", "新版本接收 10% 的流量。", "bg-info"),
      ("09:25", "暂停发布", "等待人工核对地图。", "bg-warning"),
    ]
  } else {
    [
      ("09:14", "Tests passed", "All 12 checks passed.", "bg-success"),
      ("09:18", "Canary live", "Serving 10% of traffic.", "bg-info"),
      ("09:25", "Rollout paused", "Awaiting map review.", "bg-warning"),
    ]
  };

  rsx! {
    Timeline {
      class: "mx-auto w-full max-w-md wrap-anywhere text-sm",
      aria_label: if zh { "部署日志" } else { "Deployment log" },
      for (time, title, detail, color) in events {
        TimelineItem { key: "{time}", class: "grid-cols-[min(38%,5rem)_1rem_minmax(0,1fr)] gap-x-[min(3%,0.75rem)]",
          TimelineTime { datetime: time, class: "text-end tabular-nums", "{time}" }
          TimelineMarker {
            span { class: "size-2.5 rounded-full {color}" }
          }
          TimelineContent { class: "pb-4",
            p { class: "font-medium", "{title}" }
            p { class: "text-xs text-muted-foreground", "{detail}" }
          }
        }
      }
    }
  }
}
