//! Command: a command palette or searchable action list. Focus stays in the input
//! while the arrow keys move the highlight; filtering stays with the app.
use dioxus::prelude::*;
use dioxus_shadcn_core::{classes, merge_classes};
pub use dioxus_shadcn_primitives::ActiveDescendantState;

use crate::density::{density_control_class, use_density, with_density};
use crate::element_id::next_element_id;
use crate::listbox::{ListboxMode, use_listbox};
use crate::root_state::use_root_context;
const COMMAND_BASE_CLASS: &str =
  "flex h-full w-full flex-col overflow-hidden rounded-md bg-background text-foreground";
const COMMAND_INPUT_BASE_CLASS: &str = "flex h-11 w-full rounded-md bg-transparent px-3 py-2 text-sm focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-[color:var(--dxui-focus,var(--foreground))] placeholder:text-muted-foreground disabled:cursor-not-allowed disabled:opacity-50";
const COMMAND_LIST_BASE_CLASS: &str = "max-h-80 overflow-y-auto overflow-x-hidden";
const COMMAND_EMPTY_BASE_CLASS: &str = "py-6 text-center text-sm text-muted-foreground";
const COMMAND_STATUS_BASE_CLASS: &str = "sr-only";
const COMMAND_GROUP_BASE_CLASS: &str = "overflow-hidden p-1 text-foreground";
const COMMAND_LABEL_BASE_CLASS: &str = "px-2 py-1.5 text-xs font-medium text-muted-foreground";
const COMMAND_ITEM_BASE_CLASS: &str = "relative flex cursor-default select-none items-center rounded-sm px-2 py-1.5 text-sm data-highlighted:bg-accent data-highlighted:text-accent-foreground forced-colors:data-highlighted:outline-2 forced-colors:-outline-offset-2 data-[disabled=true]:pointer-events-none data-[disabled=true]:opacity-50";
const COMMAND_SEPARATOR_BASE_CLASS: &str = "-mx-1 my-1 h-px bg-border";
const COMMAND_SHORTCUT_BASE_CLASS: &str = "ml-auto text-xs tracking-normal text-muted-foreground";

/// Classes for the palette's column, with `class` merged over them.
pub fn command_class(class: &str) -> String {
  merge_classes(classes([Some(COMMAND_BASE_CLASS)]), class)
}

/// Classes for the borderless search input, with `class` merged over them.
pub fn command_input_class(class: &str) -> String {
  merge_classes(classes([Some(COMMAND_INPUT_BASE_CLASS)]), class)
}

fn command_list_class(class: &str) -> String {
  merge_classes(classes([Some(COMMAND_LIST_BASE_CLASS)]), class)
}

fn command_empty_class(class: &str) -> String {
  merge_classes(classes([Some(COMMAND_EMPTY_BASE_CLASS)]), class)
}

fn command_status_class(class: &str) -> String {
  merge_classes(classes([Some(COMMAND_STATUS_BASE_CLASS)]), class)
}

fn command_group_class(class: &str) -> String {
  merge_classes(classes([Some(COMMAND_GROUP_BASE_CLASS)]), class)
}

fn command_label_class(class: &str) -> String {
  merge_classes(classes([Some(COMMAND_LABEL_BASE_CLASS)]), class)
}

/// Classes for an item: the highlighted and disabled states' styles, then `class` merged
/// over them.
pub fn command_item_class(class: &str) -> String {
  merge_classes(classes([Some(COMMAND_ITEM_BASE_CLASS)]), class)
}

fn command_separator_class(class: &str) -> String {
  merge_classes(classes([Some(COMMAND_SEPARATOR_BASE_CLASS)]), class)
}

fn command_shortcut_class(class: &str) -> String {
  merge_classes(classes([Some(COMMAND_SHORTCUT_BASE_CLASS)]), class)
}

/// Returns true when the trimmed `query` is empty or `label` contains it,
/// ignoring case.
pub fn command_matches(label: &str, query: &str) -> bool {
  let query = query.trim();

  query.is_empty() || label.to_lowercase().contains(&query.to_lowercase())
}

/// Scores how well `query` matches `label` as a case-insensitive subsequence,
/// returning `None` when not every non-whitespace query character appears in
/// order. Higher scores reward exact matches, prefixes, consecutive runs, and
/// word-boundary hits (such as `"expng"` matching `"Export PNG"`).
pub fn command_fuzzy_score(label: &str, query: &str) -> Option<u32> {
  let trimmed = query.trim();
  if trimmed.is_empty() {
    return Some(0);
  }
  let needle: Vec<char> =
    trimmed.to_lowercase().chars().filter(|character| !character.is_whitespace()).collect();
  if needle.is_empty() {
    return Some(0);
  }
  let haystack: Vec<char> = label.to_lowercase().chars().collect();
  let mut score: u32 = 0;
  let mut hay_idx = 0usize;
  let mut prev_match: Option<usize> = None;
  let mut first_match: Option<usize> = None;

  for &wanted in &needle {
    let mut found = None;
    for (idx, &ch) in haystack.iter().enumerate().skip(hay_idx) {
      if ch == wanted {
        found = Some(idx);
        break;
      }
    }
    let idx = found?;
    if first_match.is_none() {
      first_match = Some(idx);
    }
    score += 10;
    if idx == 0 {
      score += 20;
    } else if matches!(haystack[idx - 1], ' ' | '-' | '_' | '/' | ':' | '.' | '(' | '[') {
      score += 12;
    }
    if let Some(prev) = prev_match {
      if idx == prev + 1 {
        score += 15;
      }
    }
    prev_match = Some(idx);
    hay_idx = idx + 1;
  }

  if let (Some(first), Some(last)) = (first_match, prev_match) {
    let span = last.saturating_sub(first) + 1;
    let extra = span.saturating_sub(needle.len()) as u32;
    score += 20_u32.saturating_sub(extra);
  }
  if haystack.len() == needle.len() {
    score += 25;
  }
  Some(score)
}

/// Returns true when `query` fuzzy-matches `label` via [`command_fuzzy_score`].
pub fn command_fuzzy_matches(label: &str, query: &str) -> bool {
  command_fuzzy_score(label, query).is_some()
}

#[derive(Clone, PartialEq)]
struct CommandContext {
  base_id: String,
}

impl CommandContext {
  fn input_id(&self) -> String {
    format!("{}-input", self.base_id)
  }

  fn list_id(&self) -> String {
    format!("{}-list", self.base_id)
  }
}

/// The root of a command list: it owns which option is highlighted (RFC 0077).
/// Keeps focus in `CommandInput` and highlights options from there, pointing
/// the input's `aria-activedescendant` at the highlighted one: the first
/// option starts highlighted, Up, Down, Home, and End move the highlight, and
/// a query change moves it back to the first option. Enter or a click on an
/// option calls `on_select` with its value.
#[component]
pub fn Command(
  #[props(default)] on_select: Option<EventHandler<String>>,
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = command_class(&class);
  let base_id = use_hook(|| format!("dxui-command-{}", next_element_id()));
  let context = use_context_provider(|| CommandContext { base_id });
  let listbox = use_listbox(true, Some(context.input_id()), ListboxMode::Command, on_select, None);

  rsx! {
    div {
      class,
      "data-dxui-listbox": listbox,
      ..attributes,
      {children}
    }
  }
}

/// Typed text reaches the app through `oninput`; the app filters the items it
/// renders, for example with `command_matches`.
#[component]
pub fn CommandInput(
  #[props(default)] value: String,
  #[props(default)] placeholder: String,
  #[props(default)] disabled: bool,
  #[props(default)] oninput: Option<EventHandler<FormEvent>>,
  #[props(default)] class: String,
) -> Element {
  let context = use_root_context::<CommandContext>("CommandInput", "Command");
  let class = command_input_class(&with_density(density_control_class(use_density()), &class));

  rsx! {
    input {
      role: "combobox",
      id: context.input_id(),
      class,
      value,
      placeholder,
      disabled,
      autocomplete: "off",
      "aria-autocomplete": "list",
      "aria-controls": context.list_id(),
      "aria-expanded": "true",
      oninput: move |event| {
        if let Some(handler) = oninput {
          handler.call(event);
        }
      },
    }
  }
}

#[component]
pub fn CommandList(#[props(default)] class: String, children: Element) -> Element {
  let context = use_root_context::<CommandContext>("CommandList", "Command");
  let class = command_list_class(&class);

  rsx! {
    div {
      role: "listbox",
      id: context.list_id(),
      class,
      {children}
    }
  }
}

#[component]
pub fn CommandEmpty(#[props(default)] class: String, children: Element) -> Element {
  let class = command_empty_class(&class);

  rsx! {
    div {
      class,
      {children}
    }
  }
}

/// A visually hidden polite status region for result announcements. Keep it
/// mounted and change only its children; an empty text says nothing.
#[component]
pub fn CommandStatus(#[props(default)] class: String, children: Element) -> Element {
  let class = command_status_class(&class);

  rsx! {
    div {
      role: "status",
      class,
      "aria-live": "polite",
      "aria-atomic": "true",
      {children}
    }
  }
}

#[component]
pub fn CommandGroup(#[props(default)] class: String, children: Element) -> Element {
  let class = command_group_class(&class);

  rsx! {
    div {
      role: "group",
      class,
      {children}
    }
  }
}

#[component]
pub fn CommandLabel(#[props(default)] class: String, children: Element) -> Element {
  let class = command_label_class(&class);

  rsx! {
    div {
      class,
      {children}
    }
  }
}

/// Returns the value an item reports when chosen: `value`, or else its `id`.
fn command_item_value(id: &str, value: Option<String>) -> String {
  value.unwrap_or_else(|| id.to_string())
}

/// Reports `value`, or its `id` without one, when chosen; `data-highlighted`
/// marks it while highlighted.
#[component]
pub fn CommandItem(
  id: String,
  #[props(default)] value: Option<String>,
  #[props(default)] disabled: bool,
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = command_item_class(&with_density(density_control_class(use_density()), &class));
  let value = command_item_value(&id, value);

  rsx! {
    div {
      id,
      role: "option",
      class,
      "aria-disabled": disabled.to_string(),
      "data-disabled": disabled.to_string(),
      "data-value": value,
      ..attributes,
      {children}
    }
  }
}

#[component]
pub fn CommandSeparator(#[props(default)] class: String) -> Element {
  let class = command_separator_class(&class);

  rsx! {
    div {
      role: "separator",
      class,
    }
  }
}

#[component]
pub fn CommandShortcut(#[props(default)] class: String, children: Element) -> Element {
  let class = command_shortcut_class(&class);

  rsx! {
    span {
      class,
      {children}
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
  fn command_input_keeps_keyboard_focus_inside_the_palette() {
    let actual = command_input_class("");
    assert!(actual.contains("focus-visible:outline-2"));
    assert!(actual.contains("focus-visible:-outline-offset-2"));
    assert!(actual.contains("focus-visible:outline-[color:var(--dxui-focus,var(--foreground))]"));

    let custom = command_input_class("focus-visible:outline-transparent");
    assert!(!custom.contains("--dxui-focus"));
    assert!(custom.contains("focus-visible:outline-2"));
    assert!(custom.ends_with("focus-visible:outline-transparent"));
  }

  #[test]
  fn command_item_class_appends_user_class() {
    let actual = command_item_class("gap-2");

    assert!(actual.contains("data-highlighted:bg-accent"));
    assert!(actual.contains("forced-colors:data-highlighted:outline-2"));
    assert!(actual.contains("forced-colors:-outline-offset-2"));
    assert!(actual.ends_with("gap-2"));
  }

  #[test]
  fn ssr_the_root_links_the_input_to_the_list() {
    fn app() -> Element {
      rsx! {
        Command {
          CommandInput {}
          CommandList { CommandItem { id: "open", "Open" } }
        }
      }
    }
    let html = render(app);

    assert!(html.contains(r#"id="dxui-command-0-input""#), "{html}");
    assert!(html.contains(r#"aria-controls="dxui-command-0-list""#));
    assert!(html.contains(r#"id="dxui-command-0-list""#));
    assert!(!html.contains("aria-activedescendant") && !html.contains("aria-selected"));
  }

  #[test]
  fn an_input_outside_its_command_renders_nothing() {
    fn app() -> Element {
      rsx! {
        p { "before" }
        CommandInput {}
        CommandList { "Results" }
        p { "after" }
      }
    }

    assert_eq!(render(app), "<p>before</p><p>after</p>");
  }

  #[test]
  fn command_matches_ignores_case_and_surrounding_space() {
    assert!(command_matches("Settings", ""));
    assert!(command_matches("Settings", "  "));
    assert!(command_matches("Settings", " SET "));
    assert!(command_matches("Search Emoji", "emoji"));
    assert!(!command_matches("Calendar", "set"));
  }

  #[test]
  fn command_item_value_falls_back_to_id() {
    assert_eq!(command_item_value("command-calendar", None), "command-calendar");
    assert_eq!(command_item_value("command-calendar", Some("calendar".to_string())), "calendar");
  }

  #[test]
  fn command_fuzzy_score_matches_abbreviations_and_ranks_exact_and_prefix_higher() {
    assert_eq!(command_fuzzy_score("Export PNG", ""), Some(0));
    assert!(command_fuzzy_matches("Export Dual-Theme SVG + PNG + PDF", "expng"));
    assert!(command_fuzzy_matches("Switch Theme: Editorial Dark", "edark"));
    assert!(!command_fuzzy_matches("Calendar", "xyz"));

    let exact = command_fuzzy_score("Export", "export").unwrap_or(0);
    let prefix = command_fuzzy_score("Export PNG", "export").unwrap_or(0);
    let scattered = command_fuzzy_score("Example Port", "export").unwrap_or(0);
    assert!(exact > prefix && prefix > scattered, "{exact} > {prefix} > {scattered}");
  }

  #[test]
  fn ssr_command_and_item_forward_extra_attributes() {
    fn app() -> Element {
      rsx! {
        Command { "data-testid": "palette",
          CommandInput {}
          CommandList {
            CommandItem { id: "export", "data-testid": "palette-export", "Export PNG" }
          }
        }
      }
    }
    let html = render(app);
    assert!(html.contains(r#"data-testid="palette""#), "{html}");
    assert!(html.contains(r#"data-testid="palette-export""#), "{html}");
  }
}
