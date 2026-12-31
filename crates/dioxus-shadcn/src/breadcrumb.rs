//! Breadcrumb: semantic parts for a navigation trail. It owns structure and
//! styling; routing, links, and which page is current stay with the app.

use crate::default_attribute::default_attribute;
use crate::safe_url::safe_href;
use dioxus::prelude::*;
use dioxus_shadcn_core::{classes, merge_classes};

const BREADCRUMB_BASE_CLASS: &str = "";
const BREADCRUMB_LIST_BASE_CLASS: &str =
  "flex flex-wrap items-center gap-1.5 text-sm text-muted-foreground";
const BREADCRUMB_ITEM_BASE_CLASS: &str = "inline-flex items-center gap-1.5 wrap-anywhere";
const BREADCRUMB_LINK_BASE_CLASS: &str = "transition-colors hover:text-foreground focus-visible:outline-2 focus-visible:outline-[color:var(--dxui-focus,var(--foreground))] focus-visible:transition-none motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none";
const BREADCRUMB_LINK_CURRENT_CLASS: &str = "font-normal text-foreground";
const BREADCRUMB_PAGE_BASE_CLASS: &str = "font-normal text-foreground";
const BREADCRUMB_SEPARATOR_BASE_CLASS: &str = "text-muted-foreground";
const BREADCRUMB_ELLIPSIS_BASE_CLASS: &str =
  "flex h-9 w-9 items-center justify-center text-muted-foreground";

/// Classes for the `nav` root; it has no base classes, so this is `class`.
pub fn breadcrumb_class(class: &str) -> String {
  merge_classes(classes([Some(BREADCRUMB_BASE_CLASS)]), class)
}

/// Classes for the list: a wrapping row of muted text, with `class` merged over it.
pub fn breadcrumb_list_class(class: &str) -> String {
  merge_classes(classes([Some(BREADCRUMB_LIST_BASE_CLASS)]), class)
}

/// An item can break a long label to fit. Use `wrap-normal` to opt out.
pub fn breadcrumb_item_class(class: &str) -> String {
  merge_classes(classes([Some(BREADCRUMB_ITEM_BASE_CLASS)]), class)
}

/// Classes for a link: base classes, foreground text when it is the `current`
/// page, then `class` merged over them.
pub fn breadcrumb_link_class(current: bool, class: &str) -> String {
  merge_classes(
    classes([Some(BREADCRUMB_LINK_BASE_CLASS), current.then_some(BREADCRUMB_LINK_CURRENT_CLASS)]),
    class,
  )
}

/// Classes for the current page's text, with `class` merged over them.
pub fn breadcrumb_page_class(class: &str) -> String {
  merge_classes(classes([Some(BREADCRUMB_PAGE_BASE_CLASS)]), class)
}

/// Classes for the separator between items, with `class` merged over them.
pub fn breadcrumb_separator_class(class: &str) -> String {
  merge_classes(classes([Some(BREADCRUMB_SEPARATOR_BASE_CLASS)]), class)
}

/// Classes for the ellipsis that stands in for collapsed items, with `class`
/// merged over them.
pub fn breadcrumb_ellipsis_class(class: &str) -> String {
  merge_classes(classes([Some(BREADCRUMB_ELLIPSIS_BASE_CLASS)]), class)
}

#[component]
pub fn Breadcrumb(
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes, extends = nav)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = breadcrumb_class(&class);
  let label = default_attribute(&attributes, "aria-label", "breadcrumb");

  rsx! {
    nav {
      class,
      "aria-label": label,
      ..attributes,
      {children}
    }
  }
}

#[component]
pub fn BreadcrumbList(#[props(default)] class: String, children: Element) -> Element {
  let class = breadcrumb_list_class(&class);

  rsx! {
    ol {
      class,
      {children}
    }
  }
}

#[component]
pub fn BreadcrumbItem(#[props(default)] class: String, children: Element) -> Element {
  let class = breadcrumb_item_class(&class);

  rsx! {
    li {
      class,
      {children}
    }
  }
}

#[component]
pub fn BreadcrumbLink(
  #[props(default)] href: String,
  #[props(default)] current: bool,
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes, extends = a)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = breadcrumb_link_class(current, &class);

  rsx! {
    a {
      class,
      href: safe_href(href),
      "aria-current": if current { "page" } else { "false" },
      ..attributes,
      {children}
    }
  }
}

#[component]
pub fn BreadcrumbPage(#[props(default)] class: String, children: Element) -> Element {
  let class = breadcrumb_page_class(&class);

  rsx! {
    span {
      class,
      "aria-current": "page",
      {children}
    }
  }
}

#[component]
pub fn BreadcrumbSeparator(#[props(default)] class: String, children: Element) -> Element {
  let class = breadcrumb_separator_class(&class);

  rsx! {
    li {
      class,
      role: "presentation",
      "aria-hidden": "true",
      {children}
    }
  }
}

#[component]
pub fn BreadcrumbEllipsis(#[props(default)] class: String) -> Element {
  let class = breadcrumb_ellipsis_class(&class);

  rsx! {
    span {
      class,
      role: "presentation",
      "aria-hidden": "true",
      "..."
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
  }

  #[test]
  fn ssr_link_renders_passed_attributes_and_keeps_aria_current() {
    fn app() -> Element {
      rsx! { BreadcrumbLink { href: "/docs", current: true, title: "Documentation", "Docs" } }
    }
    let html = render(app);

    assert!(html.contains(r#"title="Documentation""#));
    assert!(html.contains(r#"aria-current="page""#));
  }

  #[test]
  fn breadcrumb_link_class_reflects_current_state() {
    let actual = breadcrumb_link_class(true, "underline");

    assert!(actual.contains(BREADCRUMB_LINK_BASE_CLASS));
    assert!(actual.contains(BREADCRUMB_LINK_CURRENT_CLASS));
    assert!(actual.ends_with("underline"));
  }

  #[test]
  fn link_focus_color_can_be_overridden() {
    for current in [false, true] {
      let custom = breadcrumb_link_class(current, "focus-visible:outline-foreground");
      assert!(custom.contains("focus-visible:outline-2"));
      assert!(custom.contains("focus-visible:outline-foreground"));
      assert!(!custom.contains("var(--dxui-focus,"));
      assert_eq!(custom.contains("font-normal"), current);
    }
  }

  #[test]
  fn ssr_breadcrumb_allows_custom_aria_label() {
    fn app() -> Element {
      rsx! { Breadcrumb { "aria-label": "Workspace path" } }
    }
    let html = render(app);

    assert!(html.contains(r#"aria-label="Workspace path""#));
    assert!(!html.contains(r#"aria-label="breadcrumb""#));
  }

  #[test]
  fn ssr_item_wraps_long_labels_and_respects_overrides() {
    fn app() -> Element {
      rsx! {
        BreadcrumbList {
          BreadcrumbItem { BreadcrumbLink { href: "/files", "Files" } }
          BreadcrumbItem { class: "wrap-normal", BreadcrumbPage { "Design" } }
        }
      }
    }
    let html = render(app);

    assert_eq!(html.matches("wrap-anywhere").count(), 1);
    assert!(html.contains("wrap-normal"));
    assert_eq!(html.matches(r#"aria-current="page""#).count(), 1);
  }

  #[test]
  fn breadcrumb_list_class_appends_user_class() {
    let actual = breadcrumb_list_class("gap-2");

    assert_eq!(actual, "flex flex-wrap items-center text-sm text-muted-foreground gap-2");
    assert!(actual.ends_with("gap-2"));
  }
}
