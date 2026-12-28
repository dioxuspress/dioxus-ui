use dioxus::prelude::*;
use dioxus_shadcn::{
  Badge, BadgeSize, BadgeVariant, Tabs, TabsContent, TabsList, TabsTrigger, TabsVariant,
};

#[component]
pub fn TabsUnderlineDemo(#[props(default)] zh: bool) -> Element {
  let label = if zh { "测试版" } else { "Beta" };

  rsx! {
    div { class: "grid max-w-lg gap-6",
      Tabs { variant: TabsVariant::Underline, default_value: "overview",
        TabsList {
          class: "w-full flex-wrap max-sm:gap-2",
          "aria-label": if zh { "Atlas 示例仓库" } else { "Atlas sample repository" },
          TabsTrigger { value: "overview", if zh { "概览" } else { "Overview" } }
          TabsTrigger { value: "issues", class: "gap-1.5",
            if zh { "问题" } else { "Issues" }
            Badge { variant: BadgeVariant::Secondary, size: BadgeSize::Xs, pill: true, "3" }
          }
          TabsTrigger { value: "releases", if zh { "版本" } else { "Releases" } }
        }
        TabsContent { value: "overview", class: "pt-3 text-sm text-muted-foreground",
          if zh { "示例项目 Atlas 用于整理旅行照。" }
          else { "Atlas is a sample project for organizing travel photos." }
        }
        TabsContent { value: "issues", class: "pt-3 text-sm text-muted-foreground",
          if zh { "还有 3 个问题待处理，涉及照片导入、标签和搜索。" }
          else { "3 open issues cover photo imports, tags and search." }
        }
        TabsContent { value: "releases", class: "pt-3 text-sm text-muted-foreground",
          if zh { "Atlas 测试版支持按拍摄地点整理照片。" }
          else { "The Atlas beta groups photos by location." }
        }
      }
      Tabs { variant: TabsVariant::Bordered, default_value: "preview",
        TabsList { class: "max-w-full flex-wrap", "aria-label": if zh { "徽章示例" } else { "Badge example" },
          TabsTrigger { value: "preview", if zh { "预览" } else { "Preview" } }
          TabsTrigger { value: "code", if zh { "代码" } else { "Code" } }
        }
        TabsContent { value: "preview", Badge { "{label}" } }
        TabsContent { value: "code",
          code { class: "text-sm", "Badge {{ \"{label}\" }}" }
        }
      }
    }
  }
}
