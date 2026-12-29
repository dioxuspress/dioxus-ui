//! Megamenu: a multi-column navigation panel triggered from a header or toolbar.

use std::rc::Rc;

use crate::default_attribute::default_attribute;
use crate::element_id::next_element_id;
use crate::safe_url::safe_href;
use dioxus::prelude::*;
use dioxus_shadcn_core::{classes, merge_classes};

const MEGAMENU_BASE_CLASS: &str = "relative inline-block w-full min-w-0 max-w-[36rem]";
const MEGAMENU_TRIGGER_BASE_CLASS: &str = "inline-flex min-h-11 max-w-full cursor-pointer items-center gap-1.5 rounded-md border border-border bg-background px-3 py-1.5 text-start text-sm font-medium wrap-anywhere text-foreground transition-colors motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none hover:bg-accent hover:text-accent-foreground focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-[color:var(--dxui-focus,var(--foreground))]";
const MEGAMENU_CONTENT_BASE_CLASS: &str = "absolute start-0 top-full z-40 mt-2 grid max-h-[60dvh] w-full grid-cols-[repeat(auto-fit,minmax(min(100%,9rem),1fr))] gap-4 overflow-y-auto rounded-lg border border-border bg-popover p-3 text-start text-popover-foreground shadow-lg";
const MEGAMENU_COLUMN_BASE_CLASS: &str = "flex min-w-0 flex-col gap-1";
const MEGAMENU_HEADING_BASE_CLASS: &str =
  "mb-1 px-2 text-xs font-semibold wrap-anywhere text-muted-foreground";
const MEGAMENU_LINK_BASE_CLASS: &str = "flex min-h-11 items-center rounded-sm px-2 py-1 text-sm wrap-anywhere text-popover-foreground transition-colors motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none hover:bg-accent hover:text-accent-foreground focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-[color:var(--dxui-focus,var(--foreground))]";

/// Classes for the `Megamenu` root wrapper.
pub fn megamenu_class(class: &str) -> String {
  merge_classes(classes([Some(MEGAMENU_BASE_CLASS)]), class)
}

/// Classes for `MegamenuTrigger`.
pub fn megamenu_trigger_class(class: &str) -> String {
  merge_classes(classes([Some(MEGAMENU_TRIGGER_BASE_CLASS)]), class)
}

/// Classes for `MegamenuContent`.
pub fn megamenu_content_class(class: &str) -> String {
  merge_classes(classes([Some(MEGAMENU_CONTENT_BASE_CLASS)]), class)
}

/// Classes for `MegamenuColumn`.
pub fn megamenu_column_class(class: &str) -> String {
  merge_classes(classes([Some(MEGAMENU_COLUMN_BASE_CLASS)]), class)
}

/// Classes for `MegamenuHeading`.
pub fn megamenu_heading_class(class: &str) -> String {
  merge_classes(classes([Some(MEGAMENU_HEADING_BASE_CLASS)]), class)
}

/// Classes for `MegamenuLink`.
pub fn megamenu_link_class(class: &str) -> String {
  merge_classes(classes([Some(MEGAMENU_LINK_BASE_CLASS)]), class)
}

#[derive(Clone, Copy)]
struct MegamenuContext {
  open: Signal<bool>,
  trigger: Signal<Option<Rc<MountedData>>>,
  id: usize,
}

impl MegamenuContext {
  fn content_id(self) -> String {
    format!("dxui-megamenu-{}-content", self.id)
  }
}

/// Root container managing open/close state for a multi-column `Megamenu`.
#[component]
pub fn Megamenu(
  #[props(default)] default_open: bool,
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let mut open = use_signal(|| default_open);
  let trigger = use_signal(|| None::<Rc<MountedData>>);
  use_context_provider(|| MegamenuContext { open, trigger, id: next_element_id() });
  let class = megamenu_class(&class);

  rsx! {
    div {
      class,
      "data-state": if open() { "open" } else { "closed" },
      onkeydown: move |event| {
        if open() && event.key() == Key::Escape && !event.is_composing() {
          event.prevent_default();
          event.stop_propagation();
          open.set(false);
          if let Some(button) = trigger() {
            spawn(async move {
              let _ = button.set_focus(true).await;
            });
          }
        }
      },
      ..attributes,
      {children}
    }
  }
}

/// Button that toggles `MegamenuContent`.
#[component]
pub fn MegamenuTrigger(
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let mut ctx = use_context::<MegamenuContext>();
  let is_open = (ctx.open)();
  let class = megamenu_trigger_class(&class);
  let controls =
    default_attribute(&attributes, "aria-controls", ctx.content_id()).filter(|_| is_open);

  rsx! {
    button {
      r#type: "button",
      class,
      "aria-expanded": if is_open { "true" } else { "false" },
      "aria-controls": controls,
      onmounted: move |event| ctx.trigger.set(Some(event.data())),
      onclick: move |_| {
        let current = (ctx.open)();
        ctx.open.set(!current);
      },
      ..attributes,
      {children}
    }
  }
}

/// Multi-column dropdown panel rendered when the `Megamenu` is open.
#[component]
pub fn MegamenuContent(
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let ctx = use_context::<MegamenuContext>();
  if !(ctx.open)() {
    return rsx! {};
  }
  let class = megamenu_content_class(&class);
  let id = default_attribute(&attributes, "id", ctx.content_id());

  rsx! {
    div { id, class, ..attributes, {children} }
  }
}

/// A single vertical column inside `MegamenuContent`.
#[component]
pub fn MegamenuColumn(
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = megamenu_column_class(&class);
  rsx! {
    div { class, ..attributes, {children} }
  }
}

/// Column heading inside `MegamenuColumn`.
#[component]
pub fn MegamenuHeading(
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = megamenu_heading_class(&class);
  rsx! {
    div { class, ..attributes, {children} }
  }
}

/// Safe navigation link inside `MegamenuColumn`.
#[component]
pub fn MegamenuLink(
  href: String,
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = megamenu_link_class(&class);
  let resolved_href = safe_href(href);
  rsx! {
    a { class, href: resolved_href, ..attributes, {children} }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use dioxus_ssr::render_element;

  #[test]
  fn links_each_expanded_button_to_its_own_panel() {
    let render = || {
      render_element(rsx! {
        for label in ["Products", "Help"] {
          Megamenu { default_open: true,
            MegamenuTrigger { "{label}" }
            MegamenuContent { "{label} links" }
          }
        }
      })
    };
    let html = render();
    assert_eq!(render(), html);
    assert!(!html.contains("aria-haspopup"));
    for i in 0..2 {
      let id = format!("dxui-megamenu-{i}-content");
      assert_eq!(html.matches(&format!(r#"aria-controls="{id}""#)).count(), 1);
      assert_eq!(html.matches(&format!(r#"id="{id}""#)).count(), 1);
    }
  }

  #[test]
  fn closed_button_has_no_panel_or_dangling_reference() {
    let html = render_element(rsx! {
      Megamenu {
        MegamenuTrigger { "Products" }
        MegamenuContent { "Hidden links" }
      }
    });
    assert!(html.contains(r#"aria-expanded="false""#));
    assert!(!html.contains("aria-controls") && !html.contains("Hidden links"));
    assert!(!html.contains("aria-haspopup"));
  }

  #[test]
  fn caller_can_replace_both_ends_of_the_link() {
    let html = render_element(rsx! {
      Megamenu { default_open: true,
        MegamenuTrigger { "aria-controls": "tools", "Tools" }
        MegamenuContent { id: "tools", class: "relative", "Tool links" }
      }
    });
    assert!(html.contains(r#"aria-controls="tools""#));
    assert!(html.contains(r#"id="tools""#));
    assert!(html.contains(&megamenu_content_class("relative")));
    assert!(!html.contains("dxui-megamenu-"));
  }

  #[test]
  fn long_labels_wrap_and_layout_remains_overridable() {
    for class in [megamenu_trigger_class(""), megamenu_link_class("")] {
      assert!(class.contains("wrap-anywhere"));
      assert!(class.contains("focus-visible:outline-hidden"));
      assert!(class.contains("motion-reduce:transition-none"));
      assert!(class.contains("in-[[data-dxui-motion=off]]:transition-none"));
    }
    assert!(megamenu_heading_class("").contains("wrap-anywhere"));
    assert!(megamenu_column_class("").contains("min-w-0"));
    let panel = megamenu_content_class("relative grid-cols-2");
    assert!(!panel.contains("absolute"));
    assert_eq!(panel.matches("grid-cols-").count(), 1);
  }

  #[test]
  fn megamenu_renders_when_default_open_and_filters_unsafe_links() {
    let html = render_element(rsx! {
      Megamenu { default_open: true,
        MegamenuTrigger { "Products" }
        MegamenuContent {
          MegamenuColumn {
            MegamenuHeading { "Core" }
            MegamenuLink { href: "/components/button".to_string(), "Button" }
            MegamenuLink { href: "javascript:alert(1)".to_string(), "Bad" }
          }
        }
      }
    });
    assert!(html.contains("aria-expanded=\"true\""));
    assert!(html.contains("href=\"/components/button\""));
    assert!(!html.contains("javascript:alert(1)"));
  }
}
