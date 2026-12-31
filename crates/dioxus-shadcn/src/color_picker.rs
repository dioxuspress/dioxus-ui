//! Color picker and swatch controls: a compact hex input paired with a native
//! color picker trigger and optional preset swatches.

use crate::density::{
  density_control_class, density_field_row_class, density_hit_area_class, use_density, with_density,
};
use dioxus::prelude::*;
use dioxus_shadcn_core::{UiDensity, classes, merge_classes};

/// Height and text scale of a [`ColorPicker`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ColorPickerSize {
  /// Compact 32-pixel control aligned with `InputSize::Sm` and `NumberInputSize::Sm`.
  Sm,
  /// Standard 40-pixel control (default).
  #[default]
  Md,
}

impl ColorPickerSize {
  /// The field wrapper height and text-size classes.
  pub const fn class(self) -> &'static str {
    match self {
      Self::Sm => "h-8 text-xs",
      Self::Md => "h-10 text-sm",
    }
  }

  /// The native color swatch trigger dimensions.
  pub const fn trigger_class(self) -> &'static str {
    match self {
      Self::Sm => "h-6 w-6",
      Self::Md => "h-7 w-7",
    }
  }
}

/// A labeled preset color choice rendered by [`ColorPicker`] or [`ColorSwatch`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ColorSwatchOption {
  /// Accessible label and optional visible caption for the swatch.
  pub label: String,
  /// CSS hex color value (for example `"#2563EB"`).
  pub value: String,
}

impl ColorSwatchOption {
  /// Creates a preset swatch option from a label and hex color string.
  pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
    Self { label: label.into(), value: value.into() }
  }
}

/// Normalizes a 3- or 6-digit CSS hex color (`#RGB` or `#RRGGBB`) to canonical
/// uppercase `#RRGGBB`. Returns `None` for invalid or empty inputs.
pub fn normalize_hex_color(raw: &str) -> Option<String> {
  let trimmed = raw.trim();
  let hex = trimmed.strip_prefix('#')?;
  if !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
    return None;
  }
  match hex.len() {
    3 => {
      let mut out = String::with_capacity(7);
      out.push('#');
      for ch in hex.chars() {
        let up = ch.to_ascii_uppercase();
        out.push(up);
        out.push(up);
      }
      Some(out)
    }
    6 => Some(format!("#{}", hex.to_ascii_uppercase())),
    _ => None,
  }
}

const COLOR_PICKER_ROOT_CLASS: &str = "flex min-w-0 flex-col gap-2";
const COLOR_PICKER_ROW_BASE_CLASS: &str = "flex w-full items-center gap-[min(3%,0.5rem)] rounded-md border bg-background px-[min(3%,0.5rem)] transition-colors motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none focus-within:outline-hidden focus-within:ring-2 has-[input:disabled]:cursor-not-allowed has-[input:disabled]:opacity-50";
const COLOR_PICKER_INPUT_CLASS: &str = "min-w-0 flex-1 bg-transparent font-mono uppercase outline-none placeholder:normal-case placeholder:text-muted-foreground disabled:cursor-not-allowed";
const COLOR_PICKER_NATIVE_CLASS: &str = "max-w-1/4 shrink-0 cursor-pointer rounded border border-border bg-transparent p-0.5 disabled:cursor-not-allowed";
const COLOR_PICKER_SWATCH_GRID_CLASS: &str = "flex flex-wrap items-center gap-1.5";
const COLOR_SWATCH_BASE_CLASS: &str = "inline-flex min-h-7 items-center justify-center gap-1.5 rounded-md border px-2 py-1 text-xs font-medium transition-colors motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-[color:var(--dxui-focus,var(--foreground))] disabled:pointer-events-none disabled:opacity-50";

/// Classes for the [`ColorPicker`] input row: base layout, size, invalid border,
/// then `class` merged over them.
pub fn color_picker_class(size: ColorPickerSize, invalid: bool, class: &str) -> String {
  let border_class = if invalid {
    "border-destructive focus-within:ring-destructive"
  } else {
    "border-input focus-within:ring-[color:var(--dxui-focus,var(--foreground))]"
  };

  merge_classes(
    classes([Some(COLOR_PICKER_ROW_BASE_CLASS), Some(size.class()), Some(border_class)]),
    class,
  )
}

/// Classes for a [`ColorSwatch`] button: base styling, selected highlight, then
/// `class` merged over them.
pub fn color_swatch_class(selected: bool, class: &str) -> String {
  let state_class = if selected {
    "border-primary bg-accent text-accent-foreground"
  } else {
    "border-border bg-background text-foreground hover:bg-accent hover:text-accent-foreground"
  };

  merge_classes(classes([Some(COLOR_SWATCH_BASE_CLASS), Some(state_class)]), class)
}

/// A selectable color swatch button with an optional visible caption and
/// `aria-pressed` state.
#[component]
pub fn ColorSwatch(
  color: String,
  #[props(default)] label: Option<String>,
  #[props(default)] selected: bool,
  #[props(default)] disabled: bool,
  #[props(default)] class: String,
  #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
  #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
) -> Element {
  let density = use_density();
  let swatch_color = normalize_hex_color(&color).unwrap_or_else(|| "#000000".to_string());
  // A standalone dot can be just 44 px wide. Keep its rounded corners tappable.
  let target =
    classes([Some(density_control_class(density)), Some(density_hit_area_class(density))]);
  let class = color_swatch_class(selected, &merge_classes(target, &class));

  rsx! {
    button {
      r#type: "button",
      class,
      disabled,
      "aria-pressed": selected.to_string(),
      "data-state": if selected { "selected" } else { "unselected" },
      "data-color": swatch_color.clone(),
      onclick: move |event| {
        if let Some(handler) = onclick {
          handler.call(event);
        }
      },
      ..attributes,
      span {
        class: "size-3 shrink-0 rounded-full border border-border forced-color-adjust-none forced-colors:border-[ButtonText]",
        class: if selected { "outline-2 outline-offset-1 forced-colors:outline-[ButtonText]" } else { "" },
        style: "background-color: {swatch_color};",
        "aria-hidden": "true",
      }
      if let Some(text) = label {
        span { "{text}" }
      }
    }
  }
}

struct ColorDraft {
  text: String,
  // Keep the last preview across incomplete edits, e.g. #abc followed by #abcd.
  preview: Option<String>,
  dirty: bool,
}

impl ColorDraft {
  fn new(text: String) -> Self {
    Self { text, preview: None, dirty: false }
  }
}

fn commit_color_value(
  mut draft: Signal<ColorDraft>,
  next: String,
  on_value_change: Option<EventHandler<String>>,
  on_value_commit: Option<EventHandler<String>>,
) {
  let previewed = draft.peek().preview.as_ref() == Some(&next);
  draft.set(ColorDraft::new(next.clone()));
  if let Some(handler) = on_value_change.filter(|_| !previewed) {
    handler.call(next.clone());
  }
  if let Some(handler) = on_value_commit {
    handler.call(next);
  }
}

fn commit_color_draft(
  mut draft: Signal<ColorDraft>,
  fallback: &str,
  allow_empty: bool,
  on_value_change: Option<EventHandler<String>>,
  on_value_commit: Option<EventHandler<String>>,
) {
  if !draft.peek().dirty {
    return;
  }
  let current = draft.peek().text.clone();
  let trimmed = current.trim();
  if trimmed.is_empty() {
    if allow_empty {
      commit_color_value(draft, String::new(), on_value_change, on_value_commit);
    } else {
      draft.set(ColorDraft::new(fallback.to_string()));
    }
    return;
  }
  if let Some(normalized) = normalize_hex_color(trimmed) {
    commit_color_value(draft, normalized, on_value_change, on_value_commit);
  }
}

/// A compact color picker combining a native color swatch input, a validated
/// `#RRGGBB` text field, and optional preset [`ColorSwatchOption`] buttons.
///
/// Typing keeps incomplete hex drafts in place without losing cursor progress.
/// Valid changes call `on_value_change` for live preview, while discrete
/// selections (native picker change, swatch clicks, Enter, and blur) call
/// `on_value_commit` so apps can record a single undo/history entry. Extra
/// attributes such as `id`, `name`, and `aria-label` forward to the hex text
/// input. Set `lang: "zh"` for the Chinese preset group name.
#[component]
pub fn ColorPicker(
  value: String,
  #[props(default = "#2563EB".to_string())] placeholder: String,
  #[props(default)] size: ColorPickerSize,
  #[props(default)] swatches: Vec<ColorSwatchOption>,
  #[props(default)] allow_empty: bool,
  #[props(default)] disabled: bool,
  #[props(default)] invalid: bool,
  #[props(default = "Pick color".to_string())] picker_label: String,
  #[props(default)] class: String,
  #[props(default)] on_value_change: Option<EventHandler<String>>,
  #[props(default)] on_value_commit: Option<EventHandler<String>>,
  #[props(extends = GlobalAttributes, extends = input)] attributes: Vec<Attribute>,
) -> Element {
  let density = use_density();
  let zh = attributes.iter().any(|attr| {
    attr.name == "lang"
      && matches!(&attr.value, dioxus::dioxus_core::AttributeValue::Text(lang)
        if lang.split('-').next().is_some_and(|tag| tag.eq_ignore_ascii_case("zh")))
  });
  let mut draft = use_signal(|| ColorDraft::new(value.clone()));

  use_effect(use_reactive((&value,), move |(value,)| {
    // A controlled parent may echo #AABBCC before the user finishes #abcdef.
    if draft.peek().preview.as_ref() != Some(&value) && draft.peek().text != value {
      draft.set(ColorDraft::new(value));
    }
  }));

  let current_text = draft.read().text.clone();
  let trimmed = current_text.trim();
  let draft_invalid = if trimmed.is_empty() {
    !allow_empty && !value.trim().is_empty()
  } else {
    normalize_hex_color(trimmed).is_none()
  };
  let effective_invalid = invalid || draft_invalid;
  let active_hex = normalize_hex_color(trimmed).or_else(|| normalize_hex_color(&value));
  let native_hex = active_hex.clone().unwrap_or_else(|| "#000000".to_string());
  let row_class = color_picker_class(
    size,
    effective_invalid,
    &with_density(density_field_row_class(density), &class),
  );
  let trigger_class = if density == UiDensity::Touch {
    merge_classes(
      COLOR_PICKER_NATIVE_CLASS.to_string(),
      "size-[44px] min-w-[44px] rounded-[2px] p-[8px]",
    )
  } else {
    classes([Some(COLOR_PICKER_NATIVE_CLASS), Some(size.trigger_class())])
  };
  let input_class =
    merge_classes(COLOR_PICKER_INPUT_CLASS.to_string(), density_control_class(density));

  let key_fallback = value.clone();
  let blur_fallback = value;

  rsx! {
    div { class: COLOR_PICKER_ROOT_CLASS,
      if !swatches.is_empty() {
        div {
          class: COLOR_PICKER_SWATCH_GRID_CLASS,
          role: "group",
          "aria-label": if zh { "预设颜色" } else { "Preset colors" },
          for swatch in swatches {
            {
              let normalized = normalize_hex_color(&swatch.value).unwrap_or_else(|| "#000000".to_string());
              let is_selected = active_hex.as_deref() == Some(normalized.as_str());
              let click_hex = normalized.clone();
              let swatch_title = swatch.label.clone();
              rsx! {
                ColorSwatch {
                  key: "{swatch.label}-{normalized}",
                  color: normalized,
                  label: Some(swatch.label),
                  selected: is_selected,
                  disabled,
                  title: "{swatch_title}",
                  onclick: move |_| commit_color_value(draft, click_hex.clone(), on_value_change, on_value_commit),
                }
              }
            }
          }
        }
      }
      div { class: row_class,
        input {
          r#type: "color",
          class: trigger_class,
          disabled,
          value: native_hex,
          "aria-label": picker_label,
          oninput: move |event: FormEvent| {
            if let Some(normalized) = normalize_hex_color(&event.value()) {
              draft.set(ColorDraft {
                text: normalized.clone(),
                preview: Some(normalized.clone()),
                dirty: false,
              });
              if let Some(handler) = on_value_change {
                handler.call(normalized);
              }
            }
          },
          onchange: move |event: FormEvent| {
            if let Some(normalized) = normalize_hex_color(&event.value()) {
              commit_color_value(draft, normalized, on_value_change, on_value_commit);
            }
          },
        }
        input {
          r#type: "text",
          class: input_class,
          disabled,
          placeholder,
          value: "{current_text}",
          spellcheck: "false",
          "aria-invalid": effective_invalid.to_string(),
          oninput: move |event: FormEvent| {
            let text = event.value();
            let preview = if text.trim().is_empty() && allow_empty {
              Some(String::new())
            } else {
              normalize_hex_color(&text)
            };
            draft.with_mut(|draft| {
              draft.text = text;
              draft.dirty = true;
              if preview.is_some() {
                draft.preview.clone_from(&preview);
              }
            });
            if let (Some(handler), Some(next)) = (on_value_change, preview) {
              handler.call(next);
            }
          },
          onkeydown: move |event: KeyboardEvent| {
            if !event.is_composing() && event.key() == Key::Enter {
              event.prevent_default();
              commit_color_draft(draft, &key_fallback, allow_empty, on_value_change, on_value_commit);
            }
          },
          onblur: move |_| {
            commit_color_draft(draft, &blur_fallback, allow_empty, on_value_change, on_value_commit);
          },
          ..attributes,
        }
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
  fn normalize_hex_color_handles_short_full_and_invalid_values() {
    assert_eq!(normalize_hex_color("#2563eb"), Some("#2563EB".to_string()));
    assert_eq!(normalize_hex_color(" #0fA "), Some("#00FFAA".to_string()));
    assert_eq!(normalize_hex_color("#12345"), None);
    assert_eq!(normalize_hex_color("2563EB"), None);
    assert_eq!(normalize_hex_color("#GGGGGG"), None);
    assert_eq!(normalize_hex_color(""), None);
  }

  #[test]
  fn class_helpers_cover_sizes_invalid_and_selected_states() {
    let sm = color_picker_class(ColorPickerSize::Sm, false, "w-48");
    assert!(sm.contains("h-8") && sm.contains("text-xs") && sm.contains("border-input"));
    assert!(sm.contains("w-48"));

    let bad = color_picker_class(ColorPickerSize::Md, true, "");
    assert!(bad.contains("h-10") && bad.contains("border-destructive"));

    let selected = color_swatch_class(true, "");
    assert!(selected.contains("border-primary") && selected.contains("bg-accent"));
    let idle = color_swatch_class(false, "");
    assert!(idle.contains("border-border") && idle.contains("bg-background"));
  }

  #[test]
  fn focus_keeps_invalid_colors_and_class_overrides() {
    for size in [ColorPickerSize::Sm, ColorPickerSize::Md] {
      let row = color_picker_class(size, false, "");
      let invalid = color_picker_class(size, true, "");
      let custom = color_picker_class(size, false, "focus-within:ring-destructive");
      assert!(row.contains("focus-within:outline-hidden") && row.contains("var(--dxui-focus"));
      for field in [invalid, custom] {
        assert!(field.contains("focus-within:ring-destructive") && !field.contains("--dxui-focus"));
        assert!(
          field.contains("focus-within:outline-hidden") && field.contains("focus-within:ring-2")
        );
      }
    }
    for selected in [false, true] {
      let swatch = color_swatch_class(selected, "");
      assert!(
        swatch.contains("focus-visible:outline-hidden") && swatch.contains("var(--dxui-focus")
      );
      let custom = color_swatch_class(selected, "focus-visible:ring-ring");
      assert!(!custom.contains("--dxui-focus") && custom.contains("focus-visible:ring-2"));
    }
  }

  #[test]
  fn touch_adds_a_square_hit_area_only_to_touch_swatches() {
    fn app() -> Element {
      rsx! {
        ColorSwatch { color: "#000", "aria-label": "Black" }
        crate::DensityProvider { density: UiDensity::Touch,
          ColorSwatch { color: "#FFF", "aria-label": "White", class: "rounded-full" }
        }
      }
    }
    let html = render(app);
    assert_eq!(html.matches("after:size-11").count(), 1);
    assert_eq!(html.matches("rounded-md").count(), 1);
    assert_eq!(html.matches("rounded-full").count(), 3);
  }

  #[test]
  fn ssr_renders_color_picker_swatches_and_forwards_attributes() {
    fn app() -> Element {
      let swatches =
        vec![ColorSwatchOption::new("Blue", "#2563EB"), ColorSwatchOption::new("Green", "#059669")];
      rsx! {
        ColorPicker {
          value: "#2563eb".to_string(),
          size: ColorPickerSize::Sm,
          swatches,
          "aria-label": "Accent color",
          "data-testid": "accent-picker",
        }
      }
    }

    let html = render(app);
    assert!(html.contains(r#"type="color""#));
    assert!(html.contains(r##"value="#2563EB""##));
    assert!(html.contains(r#"aria-label="Accent color""#));
    assert!(html.contains(r#"data-testid="accent-picker""#));
    assert!(html.contains(r#"aria-pressed="true""#));
    assert!(html.contains(r#"aria-pressed="false""#));
    assert!(html.contains("h-8") && html.contains("text-xs"));
  }

  #[test]
  fn ssr_presets_follow_explicit_language_and_keep_field_overrides() {
    fn app() -> Element {
      let swatches = vec![ColorSwatchOption::new("蓝色", "#00F")];
      rsx! {
        ColorPicker { value: "#00F", lang: "ZH-CN", swatches: swatches.clone(), class: "px-0 gap-1" }
        ColorPicker { value: "#00F", lang: "zha", swatches }
      }
    }

    let html = render(app);
    assert_eq!(html.matches(r#"aria-label="预设颜色""#).count(), 1);
    assert_eq!(html.matches(r#"aria-label="Preset colors""#).count(), 1);
    assert!(html.contains(r#"lang="ZH-CN""#));
    assert!(html.contains("px-0 gap-1"));
  }

  #[test]
  fn ssr_marks_invalid_hex_and_renders_standalone_swatch() {
    fn app() -> Element {
      rsx! {
        ColorPicker {
          value: "not-a-color".to_string(),
          "aria-label": "Broken color",
        }
        ColorSwatch {
          color: "#0f8".to_string(),
          label: Some("Mint".to_string()),
          selected: true,
          "data-testid": "mint-swatch",
        }
      }
    }

    let html = render(app);
    assert!(html.contains(r#"aria-invalid="true""#));
    assert!(html.contains("border-destructive"));
    assert!(html.contains(r#"data-testid="mint-swatch""#));
    assert!(html.contains(r##"data-color="#00FF88""##));
    assert!(html.contains("Mint"));
  }
}
