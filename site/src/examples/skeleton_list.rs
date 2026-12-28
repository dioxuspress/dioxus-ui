use dioxus::prelude::*;
use dioxus_shadcn::Skeleton;

#[component]
pub fn SkeletonListDemo(#[props(default)] zh: bool) -> Element {
  // 0.11.0 does not yet stop the pulse on its own.
  let motion =
    "motion-reduce:[--animate-pulse:none] in-[[data-dxui-motion=off]]:[--animate-pulse:none]";

  rsx! {
    span { class: "sr-only", role: "status",
      if zh { "正在加载动态" } else { "Loading activity feed" }
    }
    div {
      class: "mx-auto max-w-md divide-y divide-border rounded-lg border border-border {motion}",
      for width in ["w-4/5", "w-3/5", "w-full"] {
        div { key: "{width}", class: "flex items-center gap-[3%] p-[4%]",
          Skeleton { class: "aspect-square w-1/5 max-w-10 rounded-full" }
          div { class: "grid flex-1 gap-2",
            Skeleton { class: "h-3.5 {width}" }
            Skeleton { class: "h-3 w-1/2" }
          }
          Skeleton { class: "aspect-[2/1] w-1/5 max-w-16" }
        }
      }
    }
  }
}
