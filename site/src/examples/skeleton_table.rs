use dioxus::prelude::*;
use dioxus_shadcn::Skeleton;

#[component]
pub fn SkeletonTableDemo(#[props(default)] zh: bool) -> Element {
  let columns = "grid grid-cols-[1.2fr_1.5fr_1fr_0.8fr] items-center gap-[3cqi] px-[4cqi] py-[min(3cqi,0.875rem)]";

  // 0.11.0 does not yet stop the pulse on its own.
  let motion =
    "motion-reduce:[--animate-pulse:none] in-[[data-dxui-motion=off]]:[--animate-pulse:none]";

  rsx! {
    span { class: "sr-only", role: "status",
      if zh { "正在加载表格数据" } else { "Loading table rows" }
    }
    div {
      class: "@container mx-auto max-w-xl divide-y divide-border rounded-lg border border-border {motion}",
      div { class: "{columns} bg-muted/40",
        Skeleton { class: "h-[min(4cqi,0.875rem)] w-2/3" }
        Skeleton { class: "h-[min(4cqi,0.875rem)] w-3/4" }
        Skeleton { class: "h-[min(4cqi,0.875rem)] w-2/3" }
        Skeleton { class: "h-[min(4cqi,0.875rem)] w-3/4 justify-self-end" }
      }
      for row in 0..4 {
        div { key: "{row}", class: "{columns}",
          Skeleton { class: "h-[min(4cqi,1rem)] w-5/6" }
          Skeleton { class: "h-[min(4cqi,1rem)] w-full" }
          Skeleton { class: "h-[min(5cqi,1.25rem)] w-4/5 rounded-full" }
          Skeleton { class: "h-[min(4cqi,1rem)] w-2/3 justify-self-end" }
        }
      }
    }
  }
}
