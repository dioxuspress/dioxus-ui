use dioxus::prelude::*;
use dioxus_shadcn::Skeleton;

#[component]
pub fn SkeletonCardDemo() -> Element {
  rsx! {
    div {
      class: "mx-auto flex max-w-xs items-center gap-3",
      role: "status",
      "aria-busy": "true",
      "aria-label": "Loading profile",
      Skeleton { class: "size-[min(3rem,56px)] shrink-0 rounded-full" }
      div { class: "grid flex-1 gap-2",
        Skeleton { class: "h-4 w-3/4" }
        Skeleton { class: "h-3 w-1/2" }
      }
    }
  }
}
