use dioxus::prelude::*;
use dioxus_shadcn::{Button, ButtonSize, ButtonVariant, Skeleton};

#[component]
pub fn SkeletonCardDemo(#[props(default)] zh: bool) -> Element {
  let mut loading = use_signal(|| true);
  let (status, action) = match (zh, loading()) {
    (false, true) => ("Loading profile", "Show profile"),
    (false, false) => ("Profile loaded", "Show skeleton"),
    (true, true) => ("正在加载个人资料", "显示资料"),
    (true, false) => ("个人资料已加载", "显示骨架"),
  };
  let avatar = "size-[min(3rem,56px)] shrink-0 rounded-full";

  // 0.11.0 does not yet stop the pulse on its own.
  let motion =
    "motion-reduce:[--animate-pulse:none] in-[[data-dxui-motion=off]]:[--animate-pulse:none]";

  rsx! {
    div { class: "mx-auto grid max-w-xs grid-cols-1 gap-4",
      span { class: "sr-only", role: "status", "{status}" }
      div { class: "flex min-h-12 items-center gap-3 {motion}", "aria-busy": "{loading}",
        if loading() {
          Skeleton { class: "{avatar}" }
          div { class: "grid flex-1 gap-2",
            Skeleton { class: "h-4 w-3/4" }
            Skeleton { class: "h-3 w-1/2" }
          }
        } else {
          span {
            class: "{avatar} grid place-items-center bg-primary text-sm font-medium text-primary-foreground",
            "aria-hidden": "true",
            if zh { "林" } else { "LY" }
          }
          div { class: "grid gap-1 wrap-anywhere",
            span { class: "text-sm font-semibold", if zh { "林雨" } else { "Lin Yu" } }
            span { class: "text-xs text-muted-foreground", if zh { "设计师" } else { "Designer" } }
          }
        }
      }
      Button {
        size: ButtonSize::Xs,
        variant: ButtonVariant::Outline,
        class: "max-w-full justify-self-start",
        onclick: move |_| loading.toggle(),
        "{action}"
      }
    }
  }
}
