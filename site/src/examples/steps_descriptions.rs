use dioxus::prelude::*;
use dioxus_shadcn::{Badge, BadgeVariant, Step, StepStatus, Steps, StepsOrientation};

#[component]
pub fn StepsDescriptionsDemo(#[props(default)] zh: bool) -> Element {
  let lang = if zh { "zh" } else { "en" };
  let row = "flex flex-wrap items-center gap-2 font-semibold";
  let detail = "mt-1 text-xs font-normal text-muted-foreground";

  rsx! {
    Steps {
      orientation: StepsOrientation::Vertical,
      class: "@container mx-auto max-w-lg wrap-anywhere [&>li]:text-start! [&>li]:gap-[min(4cqi,0.75rem)]! [&_[aria-hidden]>span]:size-[min(2rem,20cqi)]",
      "aria-label": if zh { "部署进度" } else { "Deployment milestones" },
      Step { lang, status: StepStatus::Complete,
        div { class: row,
          if zh { "构建应用" } else { "Build app" }
          Badge { variant: BadgeVariant::Success, "aria-hidden": "true",
            if zh { "已完成" } else { "Done" }
          }
        }
        p { class: detail,
          if zh { "已生成优化后的 WASM 文件，用时 42 秒。" }
          else { "Optimized the WASM bundle in 42 seconds." }
        }
      }
      Step { lang, status: StepStatus::Current,
        div { class: row,
          if zh { "检查文字对比度" } else { "Check contrast" }
          Badge { variant: BadgeVariant::Info, class: "max-w-full",
            if zh { "进行中" } else { "Running" }
          }
        }
        p { class: detail,
          if zh { "正在检查 33 款预设主题的文字对比度。" }
          else { "Checking text contrast in 33 theme presets." }
        }
      }
      Step { lang,
        div { class: row,
          if zh { "发布站点" } else { "Publish site" }
          Badge { variant: BadgeVariant::Outline, class: "max-w-full",
            if zh { "排队中" } else { "Queued" }
          }
        }
        p { class: detail,
          if zh { "检查通过后部署到 GitHub Pages。" }
          else { "Deploy to GitHub Pages when the checks pass." }
        }
      }
    }
  }
}
