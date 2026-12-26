//! Interactive cases for scripts/controls-verify.mjs, also built from CLI copies.
use dioxus::prelude::*;
use dioxus_shadcn::TextRotate;

fn main() {
  dioxus::launch(App);
}

#[component]
fn App() -> Element {
  let mut mounted = use_signal(|| false);
  let mut second = use_signal(|| false);
  let mut period = use_signal(|| 210_u64);
  let mut count = use_signal(|| 2);
  let mut controlled = use_signal(|| false);
  let mut pause = use_signal(|| true);

  rsx! {
    button { id: "visit", onclick: move |_| mounted.toggle(), "Visit or leave" }
    button { id: "second", onclick: move |_| second.toggle(), "Second instance" }
    button { id: "control", onclick: move |_| controlled.toggle(), "Controlled" }
    button { id: "hover", onclick: move |_| pause.toggle(), "Pause on hover" }
    for delay in [0, 210, 270] {
      button { id: "delay-{delay}", onclick: move |_| period.set(delay), "{delay} ms" }
    }
    for n in 0..=3 {
      button { id: "items-{n}", onclick: move |_| count.set(n), "{n} items" }
    }
    div { id: "scope",
      if mounted() {
        TextRotate {
          id: "primary",
          interval_ms: period(),
          items: (0..count()).map(|n| format!("Item {n}")).collect::<Vec<_>>(),
          index: controlled().then_some(1),
          pause_on_hover: pause(),
        }
      }
    }
    if second() {
      TextRotate { id: "other", interval_ms: 160, items: vec!["A".into(), "B".into()] }
    }
  }
}
