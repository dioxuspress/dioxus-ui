//! Number input: a field for a number, such as a quantity, with buttons and arrow keys
//! that step it within optional bounds.

use crate::density::{density_control_class, density_field_row_class, use_density, with_density};
use dioxus::prelude::*;
use dioxus_shadcn_core::{UiDensity, classes, merge_classes};

/// Height, text scale, and step-button width of a [`NumberInput`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum NumberInputSize {
  /// Extra-small 28-pixel field for dense inspector sidebars.
  Xs,
  /// Compact 32-pixel field aligned with `InputSize::Sm` and `NativeSelectSize::Sm`.
  Sm,
  /// Standard 40-pixel field (default).
  #[default]
  Md,
}

impl NumberInputSize {
  /// The field wrapper height and text-size classes.
  pub const fn class(self) -> &'static str {
    match self {
      Self::Xs => "h-7 text-xs",
      Self::Sm => "h-8 text-xs",
      Self::Md => "h-10 text-sm",
    }
  }

  /// The decrement and increment button width class.
  pub const fn button_class(self) -> &'static str {
    match self {
      Self::Xs => "w-7",
      Self::Sm => "w-8",
      Self::Md => "w-10",
    }
  }
}

// Dim the field only when the input is disabled, not when a button is at a
// bound.
const NUMBER_INPUT_BASE_CLASS: &str = "flex w-full items-stretch overflow-hidden rounded-md border bg-background transition-colors motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none focus-within:outline-hidden focus-within:ring-2 has-[input:disabled]:cursor-not-allowed has-[input:disabled]:opacity-50";
const NUMBER_INPUT_FIELD_CLASS: &str = "min-w-0 flex-1 bg-transparent px-2 text-center tabular-nums outline-none disabled:cursor-not-allowed";
const NUMBER_INPUT_BUTTON_CLASS: &str = "flex max-w-1/4 shrink-0 items-center justify-center text-muted-foreground transition-colors motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none hover:bg-accent hover:text-accent-foreground disabled:pointer-events-none disabled:opacity-50";

/// Classes for the field: base classes, the invalid or normal border and focus ring,
/// then `class` merged over them.
pub fn number_input_class(invalid: bool, class: &str) -> String {
  number_input_sized_class(NumberInputSize::Md, invalid, class)
}

/// Classes for a [`NumberInput`] with an explicit [`NumberInputSize`] and `invalid` state.
pub fn number_input_sized_class(size: NumberInputSize, invalid: bool, class: &str) -> String {
  let invalid_class = if invalid {
    "border-destructive focus-within:ring-destructive"
  } else {
    "border-input focus-within:ring-[color:var(--dxui-focus,var(--foreground))]"
  };

  merge_classes(
    classes([Some(NUMBER_INPUT_BASE_CLASS), Some(size.class()), Some(invalid_class)]),
    class,
  )
}

/// The value kept within the optional bounds.
fn number_input_clamp(value: f64, min: Option<f64>, max: Option<f64>) -> f64 {
  let value = min.map_or(value, |min| value.max(min));
  max.map_or(value, |max| value.min(max))
}

/// Rounds to the step's decimals, so 0.1 + 0.2 reads 0.3.
fn number_input_round(value: f64, step: f64) -> f64 {
  let step_text = step.to_string();
  let decimals = step_text.split_once('.').map_or(0, |(_, fraction)| fraction.len()).min(12);
  let scale = 10_f64.powi(decimals as i32);
  (value * scale).round() / scale
}

/// One step up (`direction` 1) or down (-1), rounded and clamped.
fn number_input_step(
  value: f64,
  step: f64,
  direction: f64,
  min: Option<f64>,
  max: Option<f64>,
) -> f64 {
  number_input_clamp(number_input_round(value + step * direction, step), min, max)
}

/// The text for a value: no trailing `.0`.
fn number_input_format(value: f64) -> String {
  value.to_string()
}

/// A number from typed text, if it is a complete, finite number.
fn number_input_parse(text: &str) -> Option<f64> {
  text.trim().parse::<f64>().ok().filter(|value| value.is_finite())
}

/// A number field with decrement and increment buttons. The input keeps the
/// text being typed and calls `on_value_change` with each complete number;
/// discrete step actions (button clicks, ArrowUp/ArrowDown/Home/End, Enter,
/// and blur) clamp to `min` and `max`, round to `step`, and invoke
/// `on_value_commit` so apps can record single undo/history entries. Other
/// attributes, such as `id`, `name`, and `aria-label`, go to the input.
#[component]
pub fn NumberInput(
  value: f64,
  #[props(default)] min: Option<f64>,
  #[props(default)] max: Option<f64>,
  #[props(default = 1.0)] step: f64,
  #[props(default)] size: NumberInputSize,
  #[props(default)] disabled: bool,
  #[props(default)] invalid: bool,
  #[props(default = "Decrease".to_string())] decrement_label: String,
  #[props(default = "Increase".to_string())] increment_label: String,
  #[props(default)] class: String,
  #[props(default)] on_value_change: Option<EventHandler<f64>>,
  #[props(default)] on_value_commit: Option<EventHandler<f64>>,
  #[props(extends = GlobalAttributes, extends = input)] attributes: Vec<Attribute>,
) -> Element {
  let density = use_density();
  let class = with_density(density_field_row_class(density), &class);
  // Large radii clip the corners of a 44 px target. Keep the app's radius if supplied.
  let (class, width) = if density == UiDensity::Touch {
    (with_density("rounded-[min(var(--radius-md),4px)]", &class), "w-11 min-w-[44px]")
  } else {
    (class, size.button_class())
  };
  let class = number_input_sized_class(size, invalid, &class);
  let button_class = classes([Some(NUMBER_INPUT_BUTTON_CLASS), Some(width)]);
  let mut editing = use_signal(|| false);
  let mut text = use_signal(|| number_input_format(value));

  // Follow a new value from the app unless the text already means it, so
  // "1." stays while the value is 1.
  use_effect(use_reactive((&value,), move |(value,)| {
    if number_input_parse(&text.peek()) != Some(value) {
      text.set(number_input_format(value));
    }
  }));

  let mut commit = move |next: f64| {
    text.set(number_input_format(next));
    if next != value {
      if let Some(handler) = on_value_change {
        handler.call(next);
      }
    }
    if let Some(handler) = on_value_commit {
      handler.call(next);
    }
  };
  let draft = move || {
    let typed = number_input_parse(&text.peek()).unwrap_or(value);
    number_input_clamp(number_input_round(typed, step), min, max)
  };
  // Blurring on press would commit twice and lose focus when the button disables.
  // Let a press from a different field blur that field normally.
  let keep_focus = move |event: MouseEvent| {
    if *editing.peek() {
      event.prevent_default();
    }
  };
  let mut click_step = move |direction| {
    let start = if *editing.peek() { draft() } else { value };
    commit(number_input_step(start, step, direction, min, max));
  };
  let at_min = min.is_some_and(|min| value <= min);
  let at_max = max.is_some_and(|max| value >= max);

  rsx! {
    div { class,
      button {
        class: button_class.clone(),
        r#type: "button",
        tabindex: "-1",
        "aria-label": decrement_label,
        disabled: disabled || at_min,
        onmousedown: keep_focus,
        onclick: move |_| click_step(-1.0),
        "−"
      }
      input {
        class: merge_classes(NUMBER_INPUT_FIELD_CLASS.to_string(), density_control_class(density)),
        r#type: "text",
        inputmode: "decimal",
        role: "spinbutton",
        autocomplete: "off",
        value: text(),
        disabled,
        "aria-valuenow": "{value}",
        "aria-valuemin": min.map(|min| min.to_string()),
        "aria-valuemax": max.map(|max| max.to_string()),
        "aria-invalid": invalid.then_some("true"),
        onfocus: move |_| editing.set(true),
        oninput: move |event| {
          let typed = event.value();
          if let (Some(handler), Some(number)) = (on_value_change, number_input_parse(&typed)) {
            handler.call(number);
          }
          text.set(typed);
        },
        onblur: move |_| {
          editing.set(false);
          commit(draft());
        },
        onkeydown: move |event| {
          if event.is_composing() {
            return;
          }
          if event.key() == Key::Enter {
            event.prevent_default();
            commit(draft());
            return;
          }
          let next = match event.key() {
            Key::ArrowUp => Some(number_input_step(value, step, 1.0, min, max)),
            Key::ArrowDown => Some(number_input_step(value, step, -1.0, min, max)),
            Key::Home => min,
            Key::End => max,
            _ => None,
          };
          if let Some(next) = next {
            event.prevent_default();
            commit(next);
          }
        },
        ..attributes,
      }
      button {
        class: button_class,
        r#type: "button",
        tabindex: "-1",
        "aria-label": increment_label,
        disabled: disabled || at_max,
        onmousedown: keep_focus,
        onclick: move |_| click_step(1.0),
        "+"
      }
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
  fn ssr_number_input_is_a_spinbutton_between_buttons() {
    fn app() -> Element {
      rsx! { NumberInput { value: 0.0, min: 0.0, max: 10.0, "aria-label": "Quantity" } }
    }
    let html = render(app);

    assert!(html.contains("role=\"spinbutton\""));
    assert!(html.contains("inputmode=\"decimal\""));
    assert!(html.contains("aria-valuenow=\"0\""));
    assert!(html.contains("aria-valuemin=\"0\""));
    assert!(html.contains("aria-valuemax=\"10\""));
    assert!(html.contains("aria-label=\"Quantity\""));
    assert!(html.contains("aria-label=\"Decrease\""));
    assert!(html.contains("aria-label=\"Increase\""));
    assert_eq!(html.matches("tabindex=\"-1\"").count(), 2);
    // At the minimum, only the decrement button is disabled.
    assert_eq!(html.matches("disabled=true").count(), 1);
  }

  #[test]
  fn all_sizes_share_the_focus_ring_and_respect_overrides() {
    let ring = "focus-within:ring-[color:var(--dxui-focus,var(--foreground))]";
    assert_eq!(
      number_input_class(false, ""),
      number_input_sized_class(NumberInputSize::Md, false, "")
    );
    for size in [NumberInputSize::Xs, NumberInputSize::Sm, NumberInputSize::Md] {
      let normal = number_input_sized_class(size, false, "");
      assert!(normal.contains(ring) && normal.contains("focus-within:outline-hidden"));
      let invalid = number_input_sized_class(size, true, "");
      assert!(invalid.contains("focus-within:ring-destructive") && !invalid.contains(ring));
      assert!(invalid.contains("focus-within:outline-hidden"));
      let custom = number_input_sized_class(size, false, "focus-within:ring-destructive");
      assert!(!custom.contains(ring) && custom.contains("focus-within:ring-2"));
      assert!(custom.contains("focus-within:ring-destructive"));
    }
  }

  #[test]
  fn touch_limits_the_default_radius_but_keeps_explicit_classes() {
    fn app() -> Element {
      rsx! {
        NumberInput { value: 1.0 }
        crate::DensityProvider { density: UiDensity::Touch,
          NumberInput { value: 1.0 }
          NumberInput { value: 1.0, size: NumberInputSize::Xs, class: "rounded-none" }
        }
      }
    }
    let html = render(app);
    assert_eq!(html.matches("rounded-md").count(), 1);
    assert_eq!(html.matches("rounded-[min(var(--radius-md),4px)]").count(), 1);
    assert_eq!(html.matches("rounded-none").count(), 1);
    assert_eq!(html.matches("min-h-12").count(), 2);
  }

  #[test]
  fn stepping_rounds_and_clamps() {
    assert_eq!(number_input_step(0.2, 0.1, 1.0, None, None), 0.3);
    assert_eq!(number_input_step(9.5, 1.0, 1.0, None, Some(10.0)), 10.0);
    assert_eq!(number_input_step(0.0, 1.0, -1.0, Some(0.0), None), 0.0);
    assert_eq!(number_input_step(-1.0, 2.5, 1.0, None, None), 1.5);
  }

  #[test]
  fn parsing_accepts_only_complete_numbers() {
    assert_eq!(number_input_parse(" 1.5 "), Some(1.5));
    assert_eq!(number_input_parse("-"), None);
    assert_eq!(number_input_parse("abc"), None);
    assert_eq!(number_input_parse("inf"), None);
    assert_eq!(number_input_format(3.0), "3");
    assert_eq!(number_input_clamp(5.0, Some(6.0), Some(8.0)), 6.0);
  }

  #[test]
  fn sized_helpers_and_ssr_apply_compact_scales_and_commit_prop() {
    let xs = number_input_sized_class(NumberInputSize::Xs, false, "");
    let sm = number_input_sized_class(NumberInputSize::Sm, true, "w-32");
    assert!(xs.contains("h-7 text-xs") && !xs.contains("h-10"), "{xs}");
    assert!(
      sm.contains("h-8 text-xs") && sm.contains("border-destructive") && sm.ends_with("w-32"),
      "{sm}"
    );

    fn app() -> Element {
      rsx! {
        NumberInput {
          value: 16.0,
          step: 8.0,
          size: NumberInputSize::Sm,
          on_value_commit: move |_| {},
          "aria-label": "Offset X",
        }
      }
    }
    let html = render(app);
    assert!(html.contains("h-8 text-xs"), "{html}");
    assert!(html.contains("w-8"), "{html}");
    assert!(!html.contains("h-10"), "{html}");
    assert!(!html.contains("w-10"), "{html}");
  }
}
