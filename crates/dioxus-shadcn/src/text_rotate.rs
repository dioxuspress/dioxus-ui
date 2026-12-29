//! TextRotate: cycles vertically through a list of phrases with smooth slide-and-fade transitions.

use crate::element_id::next_element_id;
use crate::script::{Script, component_script};
use dioxus::prelude::*;
use dioxus_shadcn_core::{classes, merge_classes};
use std::rc::Rc;

component_script!(
  text_rotate_script = r#"
export async function run(dioxus) {
  const [id, initial] = await dioxus.recv();
  const root = document.querySelector(`[data-dxui-rotate="${id}"]`);
  if (!root) return;
  const reduced = matchMedia("(prefers-reduced-motion: reduce)");
  let interval = initial;
  let timer = null;
  function schedule() {
    clearInterval(timer);
    timer = null;
    if (!interval || document.hidden || reduced.matches || root.closest('[data-dxui-motion="off"]')) return;
    timer = setInterval(() => dioxus.send("tick"), interval);
  }

  const observer = new MutationObserver(schedule);
  try {
    for (let ancestor = root; ancestor; ancestor = ancestor.parentElement) {
      observer.observe(ancestor, { attributeFilter: ["data-dxui-motion"] });
    }
    document.addEventListener("visibilitychange", schedule);
    reduced.addEventListener("change", schedule);
    schedule();
    while ((interval = await dioxus.recv()) !== null) schedule();
  } finally {
    clearInterval(timer);
    observer.disconnect();
    document.removeEventListener("visibilitychange", schedule);
    reduced.removeEventListener("change", schedule);
  }
}
"#
);

const TEXT_ROTATE_BASE_CLASS: &str =
  "inline-grid max-w-full overflow-hidden align-bottom wrap-anywhere";

/// Classes for the `TextRotate` container.
pub fn text_rotate_class(class: &str) -> String {
  merge_classes(classes([Some(TEXT_ROTATE_BASE_CLASS)]), class)
}

/// Rotates through `items` unless controlled, paused on hover, hidden or motion is reduced.
/// Set `interval_ms` to zero to pause without changing the displayed item.
#[component]
pub fn TextRotate(
  items: Vec<String>,
  #[props(default = 2500)] interval_ms: u64,
  #[props(default = true)] pause_on_hover: bool,
  #[props(default)] index: Option<usize>,
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
  let total = items.len();
  let mut internal_index = use_signal(|| 0usize);
  let mut hovered = use_signal(|| false);
  let current = if total == 0 { 0 } else { index.unwrap_or(internal_index()) % total };
  let scope_id = use_hook(next_element_id);
  let mut script_signal = use_signal(|| None::<Rc<Script>>);
  let automatic = index.is_none() && total > 1 && interval_ms > 0;
  // A long-lived reader must use the latest list and control mode on each tick.
  let advance = use_callback(move |()| {
    if automatic && !(pause_on_hover && *hovered.peek()) {
      internal_index.with_mut(|i| *i = (*i + 1) % total);
    }
  });

  use_effect(use_reactive(
    (&automatic, &interval_ms, &pause_on_hover),
    move |(automatic, interval_ms, pause_on_hover)| {
      let period = if automatic && !(pause_on_hover && hovered()) {
        interval_ms.min(i32::MAX as u64)
      } else {
        0
      };
      if let Some(script) = script_signal.peek().as_ref() {
        let _ = script.send(period);
        return;
      }
      if period == 0 {
        return;
      }
      let script = Rc::new(text_rotate_script::start());
      let _ = script.send((scope_id, period));
      script_signal.set(Some(script.clone()));
      spawn(async move {
        while script.recv::<String>().await.is_ok() {
          advance.call(());
        }
      });
    },
  ));
  // The scope cancels the Rust reader. End the page loop before detaching it.
  use_drop(move || {
    if let Some(script) = script_signal.peek().as_ref() {
      let _ = script.send(());
    }
  });

  let class = text_rotate_class(&class);

  rsx! {
    span {
      class,
      "data-dxui-rotate": "{scope_id}",
      "data-active-index": "{current}",
      onmouseenter: move |_| hovered.set(true),
      onmouseleave: move |_| hovered.set(false),
      ..attributes,
      for (idx, item) in items.iter().enumerate() {
        span {
          key: "{idx}-{item}",
          class: if idx == current {
            "col-start-1 row-start-1 inline-block translate-y-0 opacity-100 transition-[translate,opacity] duration-300 ease-out motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none"
          } else {
            "col-start-1 row-start-1 inline-block -translate-y-full opacity-0 transition-[translate,opacity] duration-300 ease-out motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none pointer-events-none select-none"
          },
          "aria-hidden": (idx != current).to_string(),
          "{item}"
        }
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use dioxus_ssr::render_element;

  #[test]
  fn long_phrases_wrap_inside_the_animation_clip_unless_overridden() {
    let base = text_rotate_class("");
    assert!(base.contains("overflow-hidden"));
    assert!(base.contains("max-w-full") && base.contains("wrap-anywhere"), "{base}");
    let custom = text_rotate_class("max-w-none wrap-normal");
    assert!(!custom.contains("max-w-full") && !custom.contains("wrap-anywhere"));
  }

  #[test]
  fn text_rotate_renders_items_and_active_index() {
    let html = render_element(rsx! {
      TextRotate {
        items: vec!["Fast".to_string(), "Type-safe".to_string(), "Accessible".to_string()],
        index: Some(1),
      }
    });
    assert!(html.contains("data-active-index=\"1\""));
    assert!(html.contains("Type-safe"));
    assert!(html.contains("aria-hidden=\"false\""));
    assert!(html.contains("aria-hidden=\"true\""));
  }
}
