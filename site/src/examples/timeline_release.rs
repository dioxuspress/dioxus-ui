use dioxus::prelude::*;
use dioxus_shadcn::{
  Timeline, TimelineContent, TimelineItem, TimelineMarker, TimelineOrientation, TimelineTime,
};

#[component]
pub fn TimelineReleaseDemo(#[props(default)] zh: bool) -> Element {
  let releases = if zh {
    [
      ("2026-09-12", "9月12日", "初稿", "收录六条徒步路线。"),
      ("2026-09-28", "9月28日", "实地核对", "补上沿途的水源点。"),
      ("2026-10-05", "10月5日", "手册发布", "地图现在可以离线查看。"),
    ]
  } else {
    [
      ("2026-09-12", "Sep 12", "First draft", "Six trails mapped."),
      ("2026-09-28", "Sep 28", "Field test", "Added water stops."),
      ("2026-10-05", "Oct 5", "Guide published", "Maps now work offline."),
    ]
  };
  let milestones = if zh {
    [
      ("2026-07", "7月", "规划"),
      ("2026-08", "8月", "绘图"),
      ("2026-09", "9月", "测试"),
      ("2026-10", "10月", "发布"),
    ]
  } else {
    [
      ("2026-07", "Jul", "Plan"),
      ("2026-08", "Aug", "Draw"),
      ("2026-09", "Sep", "Test"),
      ("2026-10", "Oct", "Ship"),
    ]
  };

  rsx! {
    div { class: "mx-auto grid max-w-lg grid-cols-1 gap-8 wrap-anywhere",
      Timeline { aria_label: if zh { "手册发布记录" } else { "Guide releases" },
        for (i, (date, day, title, detail)) in releases.into_iter().enumerate() {
          // Limit the date column on 0.11.0, which always shows it beside the marker.
          TimelineItem { key: "{date}", class: "grid-cols-[min(38%,5rem)_1rem_minmax(0,1fr)] gap-x-[min(3%,0.75rem)]",
            TimelineTime { datetime: date, class: "text-end tabular-nums", "{day}" }
            if i + 1 == releases.len() {
              TimelineMarker { class: "text-success",
                svg {
                  class: "size-4", view_box: "0 0 16 16", fill: "none", stroke: "currentColor",
                  stroke_width: "2.5", stroke_linecap: "round", stroke_linejoin: "round",
                  path { d: "M3.5 8.5l3 3 6-7" }
                }
              }
            } else {
              TimelineMarker {}
            }
            TimelineContent {
              p { class: "font-medium", "{title}" }
              p { class: "text-sm text-muted-foreground", "{detail}" }
            }
          }
        }
      }
      Timeline {
        orientation: TimelineOrientation::Horizontal,
        aria_label: if zh { "项目里程碑" } else { "Project milestones" },
        class: "border-t border-border pt-6",
        for (month, label, stage) in milestones {
          TimelineItem { key: "{month}", class: "min-w-0",
            TimelineTime { datetime: month, "{label}" }
            TimelineMarker {}
            TimelineContent { class: "text-sm font-medium group-data-[orientation=horizontal]/timeline:px-0", "{stage}" }
          }
        }
      }
    }
  }
}
