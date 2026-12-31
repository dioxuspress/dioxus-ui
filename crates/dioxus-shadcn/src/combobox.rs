//! Combobox: searchable selection. A trigger and text input filter a listbox
//! of options shown in a popover.

use dioxus::prelude::*;
use dioxus_shadcn_core::{UiDensity, classes, merge_classes};
pub use dioxus_shadcn_primitives::{
  ActiveDescendantState, DismissBehavior, OverlayAlign, OverlaySide, PopoverPrimitiveConfig,
};

use crate::anchored_overlay::{AnchoredPlacement, use_anchored_overlay};
use crate::choice::{Choice, use_choice};
use crate::default_attribute::default_attribute;
use crate::density::{density_control_class, use_density, with_density};
use crate::element_id::next_element_id;
use crate::listbox::{ListboxMode, use_listbox};
use crate::root_state::{Controllable, use_controllable, use_root_context};

const COMBOBOX_TRIGGER_BASE_CLASS: &str = "flex h-10 w-full items-center justify-between rounded-[var(--dxui-radius-control,calc(var(--radius)_-_2px))] border bg-background px-3 py-2 text-sm text-foreground transition-colors motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none focus-visible:outline-hidden focus-visible:ring-2 disabled:cursor-not-allowed disabled:opacity-50";
const COMBOBOX_INPUT_BASE_CLASS: &str = "flex h-10 w-full rounded-[var(--dxui-radius-control,calc(var(--radius)_-_2px))] bg-transparent px-3 py-2 text-sm focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-[color:var(--dxui-focus,var(--foreground))] placeholder:text-muted-foreground disabled:cursor-not-allowed disabled:opacity-50";
const COMBOBOX_CONTENT_BASE_CLASS: &str = "z-50 flex max-h-[min(24rem,calc(100dvh-16px),var(--dxui-available-height,100dvh))] min-w-[min(calc(100vw-16px),max(8rem,var(--dxui-anchor-width,0px)))] max-w-[calc(100vw-16px)] flex-col overflow-hidden wrap-anywhere rounded-[var(--dxui-radius-control,calc(var(--radius)_-_2px))] border border-[color:var(--dxui-edge,var(--border))] bg-popover p-1 text-popover-foreground shadow-[shadow:var(--dxui-depth-surface,0_0_transparent),var(--shadow-md)]";
const COMBOBOX_LIST_BASE_CLASS: &str =
  "max-h-80 overflow-y-auto overflow-x-hidden overscroll-contain";
const COMBOBOX_EMPTY_BASE_CLASS: &str =
  "overflow-y-auto py-6 text-center text-sm text-muted-foreground";
const COMBOBOX_STATUS_BASE_CLASS: &str = "sr-only";
const COMBOBOX_GROUP_BASE_CLASS: &str = "overflow-hidden p-1 text-foreground";
const COMBOBOX_VALUE_BASE_CLASS: &str = "truncate";
const COMBOBOX_ITEM_BASE_CLASS: &str = "relative flex cursor-default select-none items-center rounded-sm px-2 py-1.5 text-sm data-[active=true]:bg-accent data-[active=true]:text-accent-foreground forced-colors:data-[active=true]:outline-2 data-highlighted:bg-accent forced-colors:data-highlighted:outline-2 forced-colors:-outline-offset-2 data-highlighted:text-accent-foreground data-[disabled=true]:pointer-events-none data-[disabled=true]:opacity-50 pe-8 after:absolute after:end-2 after:size-4 after:bg-current forced-colors:after:[background-color:CanvasText] after:[mask:url(data:image/svg+xml,%3Csvg%20xmlns=%27http://www.w3.org/2000/svg%27%20viewBox=%270%200%2016%2016%27%20fill=%27none%27%20stroke=%27black%27%20stroke-width=%272%27%20stroke-linecap=%27round%27%20stroke-linejoin=%27round%27%3E%3Cpath%20d=%27M3.5%208.5l3%203%206-7%27/%3E%3C/svg%3E)_center/contain_no-repeat]";

fn combobox_density(density: UiDensity) -> &'static str {
  match density {
    UiDensity::Compact => {
      "h-[var(--dxui-compact-height,calc(var(--spacing)*10))] py-[var(--dxui-compact-inset,calc(var(--spacing)*2))]"
    }
    other => density_control_class(other),
  }
}

/// Classes for the trigger: base classes, a destructive border and ring when
/// `invalid`, then `class` merged over them.
pub fn combobox_trigger_class(invalid: bool, class: &str) -> String {
  let invalid_class = if invalid {
    "border-destructive focus-visible:ring-destructive"
  } else {
    "border-[color:var(--dxui-track,var(--input))] focus-visible:ring-[color:var(--dxui-focus,var(--foreground))]"
  };

  merge_classes(classes([Some(COMBOBOX_TRIGGER_BASE_CLASS), Some(invalid_class)]), class)
}

/// Classes for the search input, with `class` merged over them.
pub fn combobox_input_class(class: &str) -> String {
  merge_classes(classes([Some(COMBOBOX_INPUT_BASE_CLASS)]), class)
}

fn combobox_content_class(class: &str) -> String {
  merge_classes(classes([Some(COMBOBOX_CONTENT_BASE_CLASS)]), class)
}

fn combobox_list_class(class: &str) -> String {
  merge_classes(classes([Some(COMBOBOX_LIST_BASE_CLASS)]), class)
}

fn combobox_empty_class(class: &str) -> String {
  merge_classes(classes([Some(COMBOBOX_EMPTY_BASE_CLASS)]), class)
}

fn combobox_status_class(class: &str) -> String {
  merge_classes(classes([Some(COMBOBOX_STATUS_BASE_CLASS)]), class)
}

fn combobox_group_class(class: &str) -> String {
  merge_classes(classes([Some(COMBOBOX_GROUP_BASE_CLASS)]), class)
}

fn combobox_value_class(class: &str) -> String {
  merge_classes(classes([Some(COMBOBOX_VALUE_BASE_CLASS)]), class)
}

/// Classes for an option: base classes, the accent background when `active`,
/// a visible check mark when `selected`, then `class` merged over them.
pub fn combobox_item_class(active: bool, selected: bool, class: &str) -> String {
  let active_class =
    if active { "bg-accent text-accent-foreground forced-colors:outline-2" } else { "" };
  // A selected option shows a check mark, distinct from the highlight
  // (RFC 0062).
  let selected_class = if selected { "after:opacity-100" } else { "after:opacity-0" };

  merge_classes(
    classes([Some(COMBOBOX_ITEM_BASE_CLASS), Some(active_class), Some(selected_class)]),
    class,
  )
}

/// What a `Combobox` shares with its parts (RFC 0077).
#[derive(Clone)]
struct ComboboxContext {
  input_id: String,
  choice: Choice,
  open: Controllable<bool>,
  set_open: Callback<bool>,
  allow_custom_value: bool,
}

impl ComboboxContext {
  fn list_id(&self) -> String {
    format!("{}-list", self.input_id)
  }
}

fn use_combobox(part: &str) -> ComboboxContext {
  use_root_context::<ComboboxContext>(part, "Combobox")
}

/// The root of a combobox: it owns the chosen value, or values with
/// `multiple`, and whether the list is open, and links its parts, as
/// `Select` does. Pass `value` (`values`) or `open` to control them, or
/// `default_value` (`default_values`) and `default_open` to start them; the
/// change callbacks hear every change the user makes either way. Set
/// `allow_custom_value` to commit free-form text typed into `ComboboxInput`
/// on `Enter` when no option is highlighted. The typed text stays with the
/// app, which filters the items it renders. A combobox has one combobox
/// element, its `ComboboxInput`, or else its `ComboboxTrigger`; `id` names it,
/// for a `Label` to point at, and the list anchors to it. Without `id` the ids
/// are generated.
#[component]
pub fn Combobox(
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
  #[props(default)] allow_custom_value: bool,
  children: Element,
) -> Element {
  let generated = use_hook(|| format!("dxui-combobox-{}-input", next_element_id()));
  let input_id = id.unwrap_or(generated);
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
  use_context_provider(|| ComboboxContext { input_id, choice, open, set_open, allow_custom_value });

  rsx! { {children} }
}

/// A button that toggles the list. Up and Down open it. Without a `ComboboxInput` it is the
/// combobox element and takes the root's `id`.
#[component]
pub fn ComboboxTrigger(
  #[props(default)] invalid: bool,
  #[props(default)] disabled: bool,
  #[props(default)] class: String,
  #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
  #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let context = use_combobox("ComboboxTrigger");
  let class =
    combobox_trigger_class(invalid, &with_density(combobox_density(use_density()), &class));
  let open = context.open.get();
  let set_open = context.set_open;
  // A trigger may sit in a combobox without a list, so it names the list
  // only while open.
  let controls =
    default_attribute(&attributes, "aria-controls", context.list_id()).filter(|_| open);
  let id = default_attribute(&attributes, "id", context.input_id.clone());

  rsx! {
    button {
      r#type: "button",
      role: "combobox",
      id,
      class,
      disabled,
      "aria-controls": controls,
      "aria-expanded": open.to_string(),
      "aria-invalid": invalid.to_string(),
      "data-state": if open { "open" } else { "closed" },
      onkeydown: move |event| {
        if !open && !event.is_composing() && matches!(event.key(), Key::ArrowDown | Key::ArrowUp) {
          event.prevent_default();
          set_open.call(true);
        }
      },
      onclick: move |event| {
        set_open.call(!open);
        if let Some(handler) = onclick {
          handler.call(event);
        }
      },
      ..attributes,
      {children}
    }
  }
}

/// Typed text opens the list and reaches the app through `on_value_change`
/// (with the new text, matching [`crate::Input`]) and/or `oninput`; the app
/// filters the items it renders. ArrowDown on a closed input opens the list.
/// When the enclosing [`Combobox`] sets `allow_custom_value`, pressing `Enter`
/// with no highlighted option commits the trimmed input text as the chosen
/// value.
#[component]
pub fn ComboboxInput(
  #[props(default)] value: String,
  #[props(default)] placeholder: String,
  #[props(default)] disabled: bool,
  #[props(default)] on_value_change: Option<EventHandler<String>>,
  #[props(default)] oninput: Option<EventHandler<FormEvent>>,
  #[props(default)] onkeydown: Option<EventHandler<KeyboardEvent>>,
  #[props(default)] onfocus: Option<EventHandler<FocusEvent>>,
  #[props(default)] onblur: Option<EventHandler<FocusEvent>>,
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes, extends = input)] attributes: Vec<Attribute>,
) -> Element {
  let context = use_combobox("ComboboxInput");
  let class = combobox_input_class(&with_density(combobox_density(use_density()), &class));
  let open = context.open.get();
  let set_open = context.set_open;
  let choose = context.choice.choose;
  let allow_custom = context.allow_custom_value;
  let current_value = value.clone();
  let controls = default_attribute(&attributes, "aria-controls", context.list_id());

  rsx! {
    input {
      role: "combobox",
      id: context.input_id,
      class,
      value,
      placeholder,
      disabled,
      autocomplete: "off",
      "aria-autocomplete": "list",
      "aria-controls": controls,
      "aria-expanded": open.to_string(),
      "data-dxui-allow-custom": allow_custom.then_some("true"),
      oninput: move |event: FormEvent| {
        if !open {
          set_open.call(true);
        }
        if let Some(handler) = on_value_change {
          handler.call(event.value());
        }
        if let Some(handler) = oninput {
          handler.call(event);
        }
      },
      onkeydown: move |event: KeyboardEvent| {
        if !open && !event.is_composing() && event.key() == Key::ArrowDown {
          event.prevent_default();
          set_open.call(true);
        } else if !open && !event.is_composing() && allow_custom && event.key() == Key::Enter {
          let trimmed = current_value.trim();
          if !trimmed.is_empty() {
            event.prevent_default();
            choose.call(trimmed.to_string());
          }
        }
        if let Some(handler) = onkeydown {
          handler.call(event);
        }
      },
      onfocus: move |event: FocusEvent| {
        if let Some(handler) = onfocus {
          handler.call(event);
        }
      },
      onblur: move |event: FocusEvent| {
        if let Some(handler) = onblur {
          handler.call(event);
        }
      },
      ..attributes,
    }
  }
}

/// The content is placed next to the input while focus stays in it:
/// ArrowDown and ArrowUp move the highlighted option, and Enter or click
/// choose it, which closes the list unless the combobox takes `multiple`
/// values. Escape and outside interactions close it per `dismiss`.
#[component]
pub fn ComboboxContent(
  #[props(default)] class: String,
  #[props(default = OverlaySide::Bottom)] side: OverlaySide,
  #[props(default = OverlayAlign::Start)] align: OverlayAlign,
  #[props(default = 4)] side_offset: i32,
  #[props(default = DismissBehavior::popover_default())] dismiss: DismissBehavior,
  children: Element,
) -> Element {
  let context = use_combobox("ComboboxContent");
  let class = combobox_content_class(&class);
  let open = context.open.get();
  let anchor_id = Some(context.input_id.clone());
  // With `multiple` a choice leaves the list open; Escape and outside
  // interactions still close it through the anchored overlay.
  let closes_on_choice = (!context.choice.multiple).then_some(context.set_open);
  let listbox = use_listbox(
    open,
    anchor_id.clone(),
    ListboxMode::Combobox,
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
      class,
      hidden: !open,
      "data-state": if open { "open" } else { "closed" },
      "data-dxui-combobox": "",
      "data-dxui-anchored": anchored,
      "data-dxui-listbox": listbox,
      {children}
    }
  }
}

/// The listbox, named by the input, whose `aria-controls` points at it.
#[component]
pub fn ComboboxList(#[props(default)] class: String, children: Element) -> Element {
  let context = use_combobox("ComboboxList");
  let class = combobox_list_class(&class);

  rsx! {
    div {
      role: "listbox",
      // A scrollable list can otherwise become a second Tab stop.
      tabindex: "-1",
      id: context.list_id(),
      class,
      "aria-labelledby": context.input_id,
      "aria-multiselectable": context.choice.multiple.then_some("true"),
      {children}
    }
  }
}

/// Render next to `ComboboxList` inside `ComboboxContent` so only options and
/// groups appear in the listbox.
#[component]
pub fn ComboboxEmpty(#[props(default)] class: String, children: Element) -> Element {
  let class = combobox_empty_class(&class);

  rsx! {
    div {
      tabindex: "-1",
      class,
      {children}
    }
  }
}

/// A visually hidden polite status region for result announcements. Keep it
/// mounted and change only its children; an empty text says nothing.
/// Place it outside `ComboboxContent`, which is hidden while closed.
#[component]
pub fn ComboboxStatus(#[props(default)] class: String, children: Element) -> Element {
  let class = combobox_status_class(&class);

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
pub fn ComboboxGroup(#[props(default)] class: String, children: Element) -> Element {
  let class = combobox_group_class(&class);

  rsx! {
    div {
      role: "group",
      class,
      {children}
    }
  }
}

#[component]
pub fn ComboboxValue(#[props(default)] class: String, children: Element) -> Element {
  let class = combobox_value_class(&class);

  rsx! {
    span {
      class,
      {children}
    }
  }
}

#[component]
pub fn ComboboxItem(
  value: String,
  #[props(default)] disabled: bool,
  #[props(default)] class: String,
  children: Element,
) -> Element {
  let context = use_combobox("ComboboxItem");
  let selected = context.choice.chosen().contains(&value);
  let class = combobox_item_class(
    false,
    selected,
    &with_density(density_control_class(use_density()), &class),
  );

  rsx! {
    div {
      role: "option",
      class,
      "aria-disabled": disabled.to_string(),
      "aria-selected": selected.to_string(),
      "data-disabled": disabled.to_string(),
      "data-selected": selected.to_string(),
      "data-value": value,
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
  fn ssr_trigger_renders_passed_attributes_and_keeps_its_state() {
    fn app() -> Element {
      rsx! {
        Combobox { id: "fruit",
          ComboboxTrigger { "Pick" }
        }
      }
    }
    let html = render(app);

    assert!(html.contains(r#"role="combobox" id="fruit""#), "{html}");
    assert!(!html.contains("aria-controls"), "{html}");
    assert!(html.contains(r#"aria-expanded="false""#));
    assert!(html.contains(r#"role="combobox""#));
  }

  #[test]
  fn ssr_input_controls_the_list_that_takes_its_name() {
    fn app() -> Element {
      rsx! {
        Combobox { id: "fruit", default_open: true, default_value: "apple",
          ComboboxInput {}
          ComboboxContent {
            ComboboxList {
              ComboboxItem { value: "apple", "Apple" }
              ComboboxItem { value: "banana", "Banana" }
            }
          }
        }
      }
    }
    let html = render(app);

    assert!(html.contains(r#"role="combobox" id="fruit""#), "{html}");
    assert!(html.contains(r#"aria-controls="fruit-list" aria-expanded="true""#), "{html}");
    assert!(html.contains(r#"id="fruit-list""#));
    assert!(html.contains(r#"aria-labelledby="fruit""#));
    assert!(html.contains("focus-visible:outline-hidden"));
    assert!(html.contains("focus-visible:ring-[color:var(--dxui-focus,var(--foreground))]"));
    assert!(!html.contains(" hidden"), "{html}");
    assert_eq!(html.matches(r#"aria-selected="true""#).count(), 1);
  }

  #[test]
  fn ssr_passed_aria_controls_replaces_the_derived_one() {
    fn app() -> Element {
      rsx! {
        Combobox { id: "fruit",
          ComboboxInput { "aria-controls": "custom-list" }
        }
      }
    }
    let html = render(app);

    assert!(html.contains(r#"aria-controls="custom-list""#));
    assert!(!html.contains("fruit-list"));
  }

  #[test]
  fn ssr_multiple_list_is_multiselectable() {
    fn app() -> Element {
      rsx! {
        Combobox { multiple: true, default_values: vec!["a".to_string()],
          ComboboxContent {
            ComboboxList {
              ComboboxItem { value: "a", "A" }
              ComboboxItem { value: "b", "B" }
            }
          }
        }
      }
    }
    let html = render(app);

    assert!(html.contains("aria-multiselectable=\"true\""));
    assert_eq!(html.matches("after:opacity-100").count(), 1);
    assert!(html.contains(r#"id="dxui-combobox-0-input-list""#), "{html}");
  }

  #[test]
  fn ssr_combobox_part_outside_its_root_renders_nothing() {
    fn app() -> Element {
      rsx! {
        p { "before" }
        ComboboxItem { value: "a", "Apple" }
      }
    }
    let html = render(app);

    assert!(html.contains("before"));
    assert!(!html.contains("Apple"), "{html}");
  }

  #[test]
  fn panel_bounds_allow_custom_dimensions_and_overflow() {
    let defaults = combobox_content_class("");
    assert!(defaults.contains("100dvh") && defaults.contains("100vw"));
    let custom = combobox_content_class("max-h-40 min-w-0 max-w-xs");
    assert!(!custom.contains("100dvh") && !custom.contains("100vw"));
    assert!(custom.ends_with("max-h-40 min-w-0 max-w-xs"));
    let list = combobox_list_class("max-h-64 overflow-y-scroll");
    assert!(!list.contains("max-h-80") && !list.contains("overflow-y-auto"));
    assert!(list.ends_with("max-h-64 overflow-y-scroll"));
  }

  #[test]
  fn combobox_respects_focus_overrides() {
    let normal = combobox_trigger_class(false, "");
    assert!(normal.contains("focus-visible:ring-[color:var(--dxui-focus,var(--foreground))]"));
    for custom in [
      combobox_trigger_class(false, "focus-visible:ring-primary"),
      combobox_input_class("focus-visible:ring-primary"),
    ] {
      assert!(custom.contains("focus-visible:ring-2"));
      assert!(custom.ends_with("focus-visible:ring-primary"));
      assert!(!custom.contains("--dxui-focus"));
    }
  }

  #[test]
  fn combobox_trigger_class_reflects_invalid_state() {
    let actual = combobox_trigger_class(true, "w-60");

    assert!(actual.contains("focus-visible:outline-hidden"));
    assert!(actual.contains("--dxui-radius-control"));
    assert!(!actual.contains("w-full"));
    assert!(actual.contains("border-destructive focus-visible:ring-destructive"));
    assert!(!actual.contains("--dxui-focus"));
    assert!(actual.ends_with("w-60"));
  }

  #[test]
  fn combobox_item_class_reflects_active_and_selected_state() {
    let actual = combobox_item_class(true, true, "gap-2");

    assert!(actual.contains(COMBOBOX_ITEM_BASE_CLASS));
    assert!(actual.contains("forced-colors:after:[background-color:CanvasText]"));
    assert!(actual.contains("forced-colors:data-highlighted:outline-2"));
    assert!(actual.contains("bg-accent text-accent-foreground"));
    assert!(actual.contains("forced-colors:outline-2"));
    assert!(actual.ends_with("gap-2"));
  }

  #[test]
  fn combobox_primitive_config_is_reexported() {
    let config = PopoverPrimitiveConfig::controlled(true);

    assert!(config.open);
  }

  #[test]
  fn ssr_allow_custom_value_marks_input_for_free_solo_commit() {
    fn app() -> Element {
      rsx! {
        Combobox { id: "model", allow_custom_value: true,
          ComboboxInput { value: "custom-model-v1" }
        }
      }
    }
    let html = render(app);

    assert!(html.contains(r#"data-dxui-allow-custom="true""#), "{html}");
  }
}
