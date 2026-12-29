use dioxus::prelude::*;
use dioxus_shadcn::{Badge, BadgeVariant, Progress};

#[component]
pub fn ProgressStepsDemo(#[props(default)] zh: bool) -> Element {
  let title = if zh { "工作区存储" } else { "Workspace storage" };
  let usage = if zh { "已用 7.8 GB，共 10 GB" } else { "7.8 GB of 10 GB used" };

  rsx! {
    div { class: "@container mx-auto max-w-md rounded-lg border border-border bg-card text-card-foreground wrap-anywhere",
      lang: if zh { "zh" } else { "en" },
      div { class: "space-y-4 p-[min(5cqi,1rem)]",
        div { class: "flex flex-wrap items-center justify-between gap-2",
          div {
            p { class: "text-sm font-semibold", "{title}" }
            p { dir: "auto", class: "text-xs text-muted-foreground", "{usage}" }
          }
          Badge { variant: BadgeVariant::Warning, "78%" }
        }
        Progress { class: "h-2.5", indicator_class: "bg-warning", value: 78.0,
          "aria-label": title, "aria-valuetext": usage,
        }
        div { class: "grid grid-cols-1 gap-3 pt-1 text-xs",
          for (en, cn, used, value, tone) in [
            ("Build artifacts", "构建产物", "4.6 GB", 46.0_f32, "bg-primary"),
            ("Media assets", "媒体文件", "2.1 GB", 21.0_f32, "bg-info"),
            ("Database snapshots", "数据库快照", "1.1 GB", 11.0_f32, "bg-success"),
          ] {
            div { key: "{en}", class: "grid grid-cols-1 gap-1",
              div { class: "flex flex-wrap justify-between gap-1 text-muted-foreground",
                span { if zh { "{cn}" } else { "{en}" } }
                span { dir: "auto", class: "tabular-nums", "{used}" }
              }
              Progress { class: "h-1.5", indicator_class: tone, value,
                "aria-label": if zh { cn } else { en },
                "aria-valuetext": if zh { "共 10 GB，已用 {used}" } else { "{used} of 10 GB" },
              }
            }
          }
        }
      }
    }
  }
}
