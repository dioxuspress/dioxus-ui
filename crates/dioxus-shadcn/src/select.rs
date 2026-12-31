//! Select: a root that owns the chosen value and open state, with styled
//! trigger, value, content, group, label, item, and separator parts.

use dioxus::prelude::*;
use dioxus_shadcn_core::{UiDensity, classes, merge_classes};
pub use dioxus_shadcn_primitives::{
  DismissBehavior, OverlayAlign, OverlaySide, SelectPrimitiveConfig,
};

use crate::anchored_overlay::{AnchoredPlacement, use_anchored_overlay};
use crate::choice::{Choice, use_choice};
use crate::default_attribute::default_attribute;
use crate::density::{density_control_class, use_density, with_density};
use crate::element_id::next_element_id;
use crate::listbox::{ListboxMode, use_listbox};
use crate::root_state::{Controllable, use_controllable, use_root_context};

const SELECT_TRIGGER_BASE_CLASS: &str = "flex h-10 w-full items-center justify-between rounded-[var(--dxui-radius-control,calc(var(--radius)_-_2px))] border bg-background px-3 py-2 text-sm text-foreground transition-colors motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none focus-visible:outline-hidden focus-visible:ring-2 disabled:cursor-not-allowed disabled:opacity-50";
const SELECT_VALUE_BASE_CLASS: &str = "truncate";
const SELECT_CONTENT_BASE_CLASS: &str = "z-50 max-h-[min(24rem,calc(100dvh-16px))] min-w-[min(calc(100vw-16px),max(8rem,var(--dxui-anchor-width,0px)))] max-w-[calc(100vw-16px)] overflow-x-hidden overflow-y-auto wrap-anywhere rounded-[var(--dxui-radius-control,calc(var(--radius)_-_2px))] border border-[color:var(--dxui-edge,var(--border))] bg-popover p-1 text-popover-foreground shadow-[shadow:var(--dxui-depth-surface,0_0_transparent),var(--shadow-md)]";
const SELECT_GROUP_BASE_CLASS: &str = "p-1";
const SELECT_LABEL_BASE_CLASS: &str = "px-2 py-1.5 text-xs font-medium text-muted-foreground";
// A selected option shows a check mark at the inline end, so it stays
// distinct from the highlighted one, which takes the accent background
// (RFC 0062).
const SELECT_ITEM_BASE_CLASS: &str = "relative flex cursor-default select-none items-center rounded-sm px-2 py-1.5 text-sm text-foreground transition-colors focus:bg-accent data-highlighted:bg-accent forced-colors:data-highlighted:outline-2 forced-colors:-outline-offset-2 data-[disabled=true]:pointer-events-none data-[disabled=true]:opacity-50 pe-8 after:absolute after:end-2 after:size-4 after:bg-current forced-colors:after:[background-color:CanvasText] after:[mask:url(data:image/svg+xml,%3Csvg%20xmlns=%27http://www.w3.org/2000/svg%27%20viewBox=%270%200%2016%2016%27%20fill=%27none%27%20stroke=%27black%27%20stroke-width=%272%27%20stroke-linecap=%27round%27%20stroke-linejoin=%27round%27%3E%3Cpath%20d=%27M3.5%208.5l3%203%206-7%27/%3E%3C/svg%3E)_center/contain_no-repeat]";
const SELECT_SEPARATOR_BASE_CLASS: &str = "-mx-1 my-1 h-px bg-border";

/// Classes for the trigger: base classes, a destructive border and ring when
/// `invalid`, then `class` merged over them.
pub fn select_trigger_class(invalid: bool, class: &str) -> String {
  let invalid_class = if invalid {
    "border-destructive focus-visible:ring-destructive"
  } else {
    "border-[color:var(--dxui-track,var(--input))] focus-visible:ring-[color:var(--dxui-focus,var(--foreground))]"
  };

  merge_classes(classes([Some(SELECT_TRIGGER_BASE_CLASS), Some(invalid_class)]), class)
}

fn select_value_class(class: &str) -> String {
  merge_classes(classes([Some(SELECT_VALUE_BASE_CLASS)]), class)
}

fn select_content_class(class: &str) -> String {
  merge_classes(classes([Some(SELECT_CONTENT_BASE_CLASS)]), class)
}

fn select_group_class(class: &str) -> String {
  merge_classes(classes([Some(SELECT_GROUP_BASE_CLASS)]), class)
}

fn select_label_class(class: &str) -> String {
  merge_classes(classes([Some(SELECT_LABEL_BASE_CLASS)]), class)
}

/// Classes for an option: base classes, a visible check mark when `selected`,
/// then `class` merged over them.
pub fn select_item_class(selected: bool, class: &str) -> String {
  let selected_class = if selected { "after:opacity-100" } else { "after:opacity-0" };

  merge_classes(classes([Some(SELECT_ITEM_BASE_CLASS), Some(selected_class)]), class)
}

fn select_separator_class(class: &str) -> String {
  merge_classes(classes([Some(SELECT_SEPARATOR_BASE_CLASS)]), class)
}

/// What a `Select` shares with its parts (RFC 0077).
#[derive(Clone)]
struct SelectContext {
  trigger_id: String,
  choice: Choice,
  open: Controllable<bool>,
  set_open: Callback<bool>,
}

impl SelectContext {
  fn trigger_id(&self) -> String {
    self.trigger_id.clone()
  }

  fn content_id(&self) -> String {
    format!("{}-content", self.trigger_id)
  }
}

/// The root of a select: it owns the chosen value, or values with
/// `multiple`, and whether the list is open, and links its parts. Pass
/// `value` (`values`) or `open` to control them, or `default_value`
/// (`default_values`) and `default_open` to start them; the change callbacks
/// hear every change the user makes either way. `id` names the trigger, for
/// a `Label` to point at; without it the ids are generated.
#[component]
pub fn Select(
  #[props(default)] id: Option<String>,
  #[props(default)] value: ReadSignal<Option<String>>,
  #[props(default)] default_value: Option<String>,
  #[props(default)] on_value_change: Option<EventHandler<String>>,
  #[props(default)] multiple: bool,
  #[props(default)] values: ReadSignal<Option<Vec<String>>>,
  #[props(default)] default_values: Vec<String>,
  #[props(default)] on_values_change: Option<EventHandler<Vec<String>>>,
  #[props(default)] open: ReadSignal<Option<bool>>,
  #[props(default)] default_open: bool,
  #[props(default)] on_open_change: Option<EventHandler<bool>>,
  children: Element,
) -> Element {
  let generated = use_hook(|| format!("dxui-select-{}-trigger", next_element_id()));
  let trigger_id = id.unwrap_or(generated);
  let choice = use_choice(
    multiple,
    value,
    default_value,
    on_value_change,
    values,
    default_values,
    on_values_change,
  );
  let open = use_controllable(move || open.cloned(), move || default_open, on_open_change);
  let set_open = use_callback(move |next: bool| open.set(next));
  use_context_provider(|| SelectContext { trigger_id, choice, open, set_open });

  rsx! { {children} }
}

/// Click toggles the list, and ArrowDown or ArrowUp on a closed trigger opens
/// it.
#[component]
pub fn SelectTrigger(
  #[props(default)] invalid: bool,
  #[props(default)] disabled: bool,
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let context = use_root_context::<SelectContext>("SelectTrigger", "Select");
  let density_class = match use_density() {
    UiDensity::Compact => {
      "h-[var(--dxui-compact-height,calc(var(--spacing)*10))] py-[var(--dxui-compact-inset,calc(var(--spacing)*2))]"
    }
    density => density_control_class(density),
  };
  let class = select_trigger_class(invalid, &with_density(density_class, &class));
  let open = context.open.get();
  let set_open = context.set_open;
  let controls = default_attribute(&attributes, "aria-controls", context.content_id());

  rsx! {
    button {
      r#type: "button",
      role: "combobox",
      id: context.trigger_id(),
      class,
      disabled,
      "aria-controls": controls,
      "aria-expanded": open.to_string(),
      "aria-haspopup": "listbox",
      "aria-invalid": invalid.to_string(),
      onclick: move |_| set_open.call(!open),
      onkeydown: move |event| {
        if !open && matches!(event.key(), Key::ArrowDown | Key::ArrowUp) {
          event.prevent_default();
          set_open.call(true);
        }
      },
      ..attributes,
      {children}
    }
  }
}

/// The chosen value, the chosen values joined with commas, or the
/// placeholder. To show labels other than the values, put them in the
/// `SelectTrigger` instead.
#[component]
pub fn SelectValue(
  #[props(default)] placeholder: String,
  #[props(default)] class: String,
) -> Element {
  let context = use_root_context::<SelectContext>("SelectValue", "Select");
  let class = select_value_class(&class);
  let chosen = context.choice.chosen().join(", ");
  let empty = chosen.is_empty();
  let text = if empty { placeholder } else { chosen };

  rsx! {
    span {
      class,
      "data-placeholder": empty.then_some("true"),
      "{text}"
    }
  }
}

#[component]
pub fn SelectContent(
  #[props(default)] class: String,
  #[props(default = OverlaySide::Bottom)] side: OverlaySide,
  #[props(default = OverlayAlign::Start)] align: OverlayAlign,
  #[props(default = 4)] side_offset: i32,
  #[props(default = DismissBehavior::popover_default())] dismiss: DismissBehavior,
  children: Element,
) -> Element {
  let context = use_root_context::<SelectContext>("SelectContent", "Select");
  let class = select_content_class(&class);
  let open = context.open.get();
  let anchor_id = Some(context.trigger_id());
  let closes_on_choice = (!context.choice.multiple).then_some(context.set_open);
  let listbox = use_listbox(
    open,
    anchor_id.clone(),
    ListboxMode::Select,
    Some(context.choice.choose),
    closes_on_choice,
  );
  let anchored = use_anchored_overlay(
    open,
    AnchoredPlacement {
      anchor_id,
      anchor_point: None,
      anchor_rect: None,
      side,
      align,
      side_offset,
    },
    dismiss,
    Some(context.set_open),
  );

  rsx! {
    div {
      role: "listbox",
      id: context.content_id(),
      class,
      "aria-labelledby": context.trigger_id(),
      "aria-multiselectable": context.choice.multiple.then_some("true"),
      hidden: !open,
      "data-state": if open { "open" } else { "closed" },
      "data-dxui-anchored": anchored,
      "data-dxui-listbox": listbox,
      {children}
    }
  }
}

#[component]
pub fn SelectGroup(#[props(default)] class: String, children: Element) -> Element {
  let class = select_group_class(&class);

  rsx! {
    div {
      role: "group",
      class,
      {children}
    }
  }
}

#[component]
pub fn SelectLabel(#[props(default)] class: String, children: Element) -> Element {
  let class = select_label_class(&class);

  rsx! {
    div {
      class,
      {children}
    }
  }
}

#[component]
pub fn SelectItem(
  value: String,
  #[props(default)] disabled: bool,
  #[props(default)] class: String,
  children: Element,
) -> Element {
  let context = use_root_context::<SelectContext>("SelectItem", "Select");
  let selected = context.choice.chosen().contains(&value);
  let class =
    select_item_class(selected, &with_density(density_control_class(use_density()), &class));

  rsx! {
    div {
      role: "option",
      class,
      "aria-selected": selected.to_string(),
      "aria-disabled": disabled.to_string(),
      "data-disabled": disabled.to_string(),
      "data-value": value,
      {children}
    }
  }
}

#[component]
pub fn SelectSeparator(#[props(default)] class: String) -> Element {
  let class = select_separator_class(&class);

  rsx! {
    div {
      "aria-hidden": "true",
      class,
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

  fn fruit_items() -> Element {
    rsx! {
      SelectItem { value: "apple", "Apple" }
      SelectItem { value: "banana", "Banana" }
      SelectItem { value: "apricot", disabled: true, "Apricot" }
    }
  }

  #[test]
  fn ssr_select_links_its_parts_and_shows_the_default_value() {
    fn app() -> Element {
      rsx! {
        Select { default_value: "apple", default_open: true,
          SelectTrigger { SelectValue { placeholder: "Pick" } }
          SelectContent { {fruit_items()} }
        }
      }
    }
    let html = render(app);

    assert!(html.contains(r#"id="dxui-select-0-trigger""#), "{html}");
    assert!(html.contains(r#"aria-controls="dxui-select-0-trigger-content""#));
    assert!(html.contains(r#"id="dxui-select-0-trigger-content""#));
    assert!(html.contains(r#"aria-labelledby="dxui-select-0-trigger""#));
    assert!(html.contains(r#"aria-expanded="true""#));
    assert!(!html.contains(r#" hidden"#), "{html}");
    assert_eq!(html.matches(r#"aria-selected="true""#).count(), 1);
    assert!(html.contains(
      r#"aria-selected="true" aria-disabled="false" data-disabled="false" data-value="apple""#
    ));
    assert!(html.contains(">apple</span>"));
    assert!(html.contains(r#"aria-disabled="true""#));
  }

  #[test]
  fn ssr_select_id_names_the_trigger_for_a_label() {
    fn app() -> Element {
      rsx! {
        Select { id: "fruit",
          SelectTrigger { SelectValue {} }
          SelectContent { {fruit_items()} }
        }
      }
    }
    let html = render(app);

    assert!(html.contains(r#"role="combobox" id="fruit""#), "{html}");
    assert!(html.contains(r#"aria-controls="fruit-content""#));
    assert!(html.contains(r#"id="fruit-content""#));
    assert!(html.contains(r#"aria-labelledby="fruit""#));
  }

  #[test]
  fn ssr_controlled_value_wins_over_the_default() {
    fn app() -> Element {
      rsx! {
        Select { value: "banana", default_value: "apple",
          SelectTrigger { SelectValue {} }
          SelectContent { {fruit_items()} }
        }
      }
    }
    let html = render(app);

    assert!(html.contains(
      r#"aria-selected="true" aria-disabled="false" data-disabled="false" data-value="banana""#
    ));
    assert_eq!(html.matches(r#"aria-selected="true""#).count(), 1);
    assert!(html.contains(">banana</span>"));
    assert!(html.contains(r#"aria-expanded="false""#));
    assert!(html.contains(r#" hidden"#), "{html}");
  }

  #[test]
  fn ssr_multiple_select_marks_each_chosen_value() {
    fn app() -> Element {
      rsx! {
        Select { multiple: true, default_values: vec!["rust".to_string(), "go".to_string()],
          SelectTrigger { SelectValue {} }
          SelectContent {
            SelectItem { value: "rust", "Rust" }
            SelectItem { value: "go", "Go" }
            SelectItem { value: "zig", "Zig" }
          }
        }
      }
    }
    let html = render(app);

    assert!(html.contains(r#"aria-multiselectable="true""#));
    assert_eq!(html.matches("after:opacity-100").count(), 2);
    assert_eq!(html.matches("after:opacity-0").count(), 1);
    assert_eq!(html.matches("forced-colors:after:[background-color:CanvasText]").count(), 3);
    assert_eq!(html.matches("forced-colors:data-highlighted:outline-2").count(), 3);
    assert!(html.contains(">rust, go</span>"));
    assert!(!select_item_class(true, "").contains("bg-accent text-accent-foreground"));
  }

  #[test]
  fn ssr_select_value_shows_the_placeholder_until_a_value_is_chosen() {
    fn app() -> Element {
      rsx! {
        Select {
          SelectTrigger { SelectValue { placeholder: "Pick a fruit" } }
          SelectContent { {fruit_items()} }
        }
      }
    }
    let html = render(app);

    assert!(html.contains(r#"data-placeholder="true""#));
    assert!(html.contains(">Pick a fruit</span>"));
    assert!(!html.contains(r#"aria-selected="true""#));
  }

  #[test]
  fn two_renders_write_the_same_ids() {
    fn app() -> Element {
      rsx! {
        Select { default_value: "apple",
          SelectTrigger { SelectValue {} }
          SelectContent { {fruit_items()} }
        }
        Select {
          SelectTrigger { SelectValue {} }
          SelectContent { {fruit_items()} }
        }
      }
    }
    let first = render(app);

    assert_eq!(first, render(app));
    assert_eq!(first.matches(r#"role="combobox" id="dxui-select-"#).count(), 2);
    assert!(first.contains(r#"id="dxui-select-0-trigger""#));
  }

  #[test]
  fn a_part_outside_its_select_renders_nothing() {
    fn app() -> Element {
      rsx! {
        p { "before" }
        SelectItem { value: "apple", "Apple" }
        p { "after" }
      }
    }
    let html = render(app);

    assert_eq!(html, "<p>before</p><p>after</p>");
  }

  #[test]
  fn panel_bounds_allow_custom_dimensions_and_overflow() {
    let defaults = select_content_class("");
    assert!(defaults.contains("100dvh") && defaults.contains("100vw"));
    assert!(defaults.contains("overflow-y-auto"));
    let custom = select_content_class("max-h-40 min-w-0 max-w-xs overflow-y-hidden");
    assert!(!custom.contains("100dvh") && !custom.contains("100vw"));
    assert!(!custom.contains("overflow-y-auto"));
    assert!(custom.ends_with("max-h-40 min-w-0 max-w-xs overflow-y-hidden"));
  }

  #[test]
  fn select_trigger_class_respects_focus_overrides() {
    let normal = select_trigger_class(false, "");
    assert!(normal.contains("focus-visible:ring-[color:var(--dxui-focus,var(--foreground))]"));
    let custom = select_trigger_class(false, "focus-visible:ring-primary");
    assert!(custom.contains("focus-visible:ring-2"));
    assert!(custom.ends_with("focus-visible:ring-primary"));
    assert!(!custom.contains("--dxui-focus"));
  }

  #[test]
  fn select_trigger_class_reflects_invalid_state() {
    let actual = select_trigger_class(true, "w-44");

    assert!(actual.contains("focus-visible:outline-hidden"));
    assert!(actual.contains("--dxui-radius-control"));
    assert!(!actual.contains("w-full"));
    assert!(actual.contains("border-destructive focus-visible:ring-destructive"));
    assert!(!actual.contains("--dxui-focus"));
    assert!(actual.ends_with("w-44"));
  }

  #[test]
  fn select_primitive_config_is_reexported() {
    let config = SelectPrimitiveConfig::controlled(true, Some("system".to_string()));

    assert!(config.open);
    assert_eq!(config.value, Some("system".to_string()));
  }
}
