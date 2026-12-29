//! Navbar: top-level application navigation bar with start, center, and end slots.

use dioxus::prelude::*;
use dioxus_shadcn_core::{classes, merge_classes};

const NAVBAR_BASE_CLASS: &str = "flex min-h-16 w-full flex-wrap items-center justify-between gap-4 border-b border-border bg-background px-[min(6%,1rem)] py-1.5 wrap-break-word text-foreground";
// Keep a long word inside its slot without overriding an explicit child max-width.
const NAVBAR_START_CLASS: &str =
  "flex max-w-full flex-1 flex-wrap items-center justify-start gap-2 [:where(&>*)]:max-w-full";
const NAVBAR_CENTER_CLASS: &str =
  "flex max-w-full shrink-0 flex-wrap items-center justify-center gap-2 [:where(&>*)]:max-w-full";
const NAVBAR_END_CLASS: &str =
  "flex max-w-full flex-1 flex-wrap items-center justify-end gap-2 [:where(&>*)]:max-w-full";

/// Classes for the `Navbar` container.
pub fn navbar_class(class: &str) -> String {
  merge_classes(classes([Some(NAVBAR_BASE_CLASS)]), class)
}

/// Classes for `NavbarStart`.
pub fn navbar_start_class(class: &str) -> String {
  merge_classes(classes([Some(NAVBAR_START_CLASS)]), class)
}

/// Classes for `NavbarCenter`.
pub fn navbar_center_class(class: &str) -> String {
  merge_classes(classes([Some(NAVBAR_CENTER_CLASS)]), class)
}

/// Classes for `NavbarEnd`.
pub fn navbar_end_class(class: &str) -> String {
  merge_classes(classes([Some(NAVBAR_END_CLASS)]), class)
}

/// Top navigation bar container.
#[component]
pub fn Navbar(
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = navbar_class(&class);
  rsx! {
    header { class, ..attributes, {children} }
  }
}

/// Leading slot inside `Navbar` (brand, menu trigger, primary links).
#[component]
pub fn NavbarStart(
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = navbar_start_class(&class);
  rsx! {
    div { class, ..attributes, {children} }
  }
}

/// Centered slot inside `Navbar`.
#[component]
pub fn NavbarCenter(
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = navbar_center_class(&class);
  rsx! {
    div { class, ..attributes, {children} }
  }
}

/// Trailing slot inside `Navbar` (search, theme switcher, account actions).
#[component]
pub fn NavbarEnd(
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = navbar_end_class(&class);
  rsx! {
    div { class, ..attributes, {children} }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use dioxus_ssr::render_element;

  #[test]
  fn navbar_wraps_slots_without_squeezing_the_brand() {
    let bar = navbar_class("");
    assert!(bar.contains("flex-wrap") && bar.contains("wrap-break-word"), "{bar}");
    let custom = navbar_class("flex-nowrap wrap-normal px-0");
    assert!(!custom.contains("flex-wrap") && !custom.contains("wrap-break-word"));
    assert!(!custom.contains("px-["));
    for slot in [navbar_start_class, navbar_center_class, navbar_end_class] {
      let base = slot("");
      assert!(base.contains("flex-wrap") && base.contains("max-w-full"), "{base}");
      assert!(base.contains("[:where(&>*)]:max-w-full"));
      let custom = slot("flex-nowrap max-w-none");
      assert!(
        !custom.contains("flex-wrap")
          && !custom.split_whitespace().any(|token| token == "max-w-full")
      );
    }
  }

  #[test]
  fn navbar_renders_all_slots() {
    let html = render_element(rsx! {
      Navbar {
        NavbarStart { "Brand" }
        NavbarCenter { "Center" }
        NavbarEnd { "Actions" }
      }
    });
    assert!(html.contains("<header"));
    assert!(html.contains("Brand"));
    assert!(html.contains("Center"));
    assert!(html.contains("Actions"));
  }
}
