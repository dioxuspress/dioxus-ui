//! Marks for the checkbox and radio items of Dropdown, Context Menu, and
//! Menubar, drawn in the item's inset before its label, and the chevron of
//! their sub triggers.

use dioxus::prelude::*;

/// A check mask, the same as the Select and Combobox check mark.
pub const MENU_CHECKBOX_MARK_CLASS: &str = "before:absolute before:start-2 before:size-4 before:bg-current before:[mask:url(data:image/svg+xml,%3Csvg%20xmlns=%27http://www.w3.org/2000/svg%27%20viewBox=%270%200%2016%2016%27%20fill=%27none%27%20stroke=%27black%27%20stroke-width=%272%27%20stroke-linecap=%27round%27%20stroke-linejoin=%27round%27%3E%3Cpath%20d=%27M3.5%208.5l3%203%206-7%27/%3E%3C/svg%3E)_center/contain_no-repeat]";
pub const MENU_RADIO_MARK_CLASS: &str =
  "before:absolute before:start-3 before:size-2 before:rounded-full before:bg-current";

/// Shows the mark of a checked item and hides that of an unchecked one.
pub fn menu_mark_state_class(checked: bool) -> &'static str {
  if checked { "before:opacity-100" } else { "before:opacity-0" }
}

/// The highlight that stays on a sub trigger while its submenu is open.
pub const MENU_SUB_TRIGGER_CLASS: &str = "data-[state=open]:bg-accent";

/// Inline-end chevron styling for submenu triggers, mirrored in right-to-left.
pub const MENU_SUB_TRIGGER_CHEVRON_CLASS: &str = "ms-auto size-4 shrink-0 rtl:rotate-180";

/// Inline chevron icon for submenu triggers, avoiding Tailwind arbitrary
/// `after:[mask:url(...)]` so plain-CSS desktop builds render it cleanly.
pub(crate) fn menu_sub_trigger_chevron() -> Element {
  rsx! {
    svg {
      class: MENU_SUB_TRIGGER_CHEVRON_CLASS,
      "aria-hidden": "true",
      view_box: "0 0 16 16",
      fill: "none",
      stroke: "currentColor",
      stroke_width: "2",
      stroke_linecap: "round",
      stroke_linejoin: "round",
      path { d: "M6 3.5l4.5 4.5-4.5 4.5" }
    }
  }
}
