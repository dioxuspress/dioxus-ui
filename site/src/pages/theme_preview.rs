//! Preview a local palette without persisting it through the header controller.
use dioxus::prelude::*;
use dioxus_shadcn::{
  Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Card, ColorPicker, DensityProvider,
  Drawer, DrawerContent, DrawerOverlay, DrawerTrigger, Dropdown, DropdownAlign, DropdownContent,
  DropdownRadioGroup, DropdownRadioItem, DropdownTrigger, Input, Label, NativeSelect,
  NativeSelectOption, Sheet, SheetContent, SheetOverlay, SheetTrigger, Switch, Textarea,
  TextareaSize, UiDensity, button_class, use_density,
};

use super::{CodeBlock, InstallMode, InstallPicker};
use crate::themes::THEMES;

const TOKENS: [&str; 4] = ["background", "foreground", "primary", "primary-foreground"];

#[derive(Clone)]
pub(super) struct Palette {
  preset: &'static str,
  colors: [Option<String>; 4],
}

impl Palette {
  pub(super) fn new(preset: &'static str) -> Self {
    Self { preset, colors: Default::default() }
  }

  fn css(&self, shadow: &str, raised: bool, radius: Option<u8>) -> String {
    let mut rules = Vec::new();
    for (token, value) in TOKENS.iter().zip(&self.colors) {
      if let Some(hex) = value {
        rules.push(format!("--{token}: {hex}"));
      }
    }
    if let Some(px) = radius {
      if raised {
        rules.push(format!("--dxui-radius-control: {px}px"));
        rules.push(format!("--dxui-radius-surface: {}px", px * 2));
      } else {
        // The medium corner subtracts 2 px from the palette radius.
        rules.push(format!("--radius: {}px", px + 2));
      }
    }
    let shadows = match shadow {
      "flat" => Some(("0 0 transparent", "0 0 transparent")),
      "soft" => Some(("0 1px 3px #0002", "0 4px 12px -3px #0002")),
      "deep" => Some(("0 3px 0 #0003, 0 6px 10px -3px #0003", "0 16px 36px -10px #0005")),
      _ => None,
    };
    if let Some((action, surface)) = shadows {
      rules.push(format!("--dxui-depth-action: {action}"));
      rules.push(format!("--dxui-depth-surface: {surface}"));
    }
    if rules.is_empty() {
      return String::new();
    }
    format!(
      "[data-dxui-project][data-theme=\"{}\"] {{\n  {};\n}}",
      self.preset,
      rules.join(";\n  ")
    )
  }
}

// Both catalog values and ColorPicker changes are canonical #RRGGBB.
fn luminance(hex: &str) -> f64 {
  let Some(rgb) = hex.strip_prefix('#').and_then(|s| u32::from_str_radix(s, 16).ok()) else {
    unreachable!("only normalized colors reach the theme preview");
  };
  let linear = |shift: u32| {
    let c = f64::from((rgb >> shift) & 255) / 255.0;
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
  };
  0.2126 * linear(16) + 0.7152 * linear(8) + 0.0722 * linear(0)
}

#[component]
fn ColorEdits(zh: bool, mut palette: Signal<Palette>, reset: u32) -> Element {
  let draft = palette.read();
  let Some(theme) = THEMES.iter().find(|theme| theme.name == draft.preset) else {
    unreachable!("the preview selects a preset from the generated catalog");
  };
  let labels = if zh {
    ["页面背景", "页面文字", "主按钮背景", "主按钮文字"]
  } else {
    ["Page background", "Page text", "Button background", "Button text"]
  };
  let value = |i: usize| draft.colors[i].as_deref().unwrap_or(theme.colors[i]);

  rsx! {
    for start in [0, 2] {
      fieldset { class: "grid min-w-0 grid-cols-1 gap-3 border-t border-border pt-3",
        for i in start..start + 2 {
          div { key: "{theme.name}-{reset}-{i}", class: "grid min-w-0 gap-1.5",
            Label { r#for: "preview-{TOKENS[i]}", "{labels[i]}" }
            ColorPicker {
              id: "preview-{TOKENS[i]}", value: value(i),
              picker_label: if zh { format!("选择{}颜色", labels[i]) } else { format!("Pick {}", labels[i].to_lowercase()) },
              on_value_change: move |color: String| {
                palette.write().colors[i] = (color != theme.colors[i]).then_some(color);
              },
            }
          }
        }
        {
          let a = luminance(value(start));
          let b = luminance(value(start + 1));
          let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
          let status = match (zh, ratio >= 4.5) {
            (true, true) => "通过",
            (true, false) => "对比度低",
            (false, true) => "Pass",
            (false, false) => "Low contrast",
          };
          rsx! {
            p {
              role: "status", class: "flex flex-wrap items-center gap-2 text-xs font-medium tabular-nums wrap-anywhere",
              span {
                class: "rounded-md border border-border px-2 py-1 text-sm",
                style: "background: {value(start)}; color: {value(start + 1)}",
                "aria-hidden": "true", "Aa"
              }
              span { class: "sr-only", "{labels[start + 1]} " }
              "{ratio:.2}∶1 · {status}"
            }
          }
        }
      }
    }
  }
}

#[component]
pub(super) fn ThemePreview(zh: bool, mut palette: Signal<Palette>) -> Element {
  let local = use_context::<Signal<InstallMode>>()() == InstallMode::Source;
  let preset = palette.read().preset;
  let mut reset = use_signal(|| 0_u32);
  let mut shadow = use_signal(|| "auto");
  let mut density = use_signal(|| UiDensity::Comfortable);
  let mut raised = use_signal(|| true);
  let mut reduce = use_signal(|| false);
  let mut sheet = use_signal(|| false);
  let mut radius = use_signal(|| None::<u8>);
  // Dioxus 0.7 merges style attributes, which would retain a cleared color
  // while a shadow is still set. Replacing the rule drops stale overrides.
  let rule = palette.read().css(shadow(), raised(), radius());
  let wrapper = theme_wrapper(preset, density(), raised(), reduce(), !rule.is_empty(), local);
  rsx! {
    div { class: "@container/appearance mt-6",
      style { "{rule}" }
      div { class: "grid items-center gap-5 @[42rem]/appearance:grid-cols-[14rem_1fr] @[42rem]/appearance:gap-8",
        div { class: "grid min-w-0 grid-cols-1 items-end gap-4 @[17rem]/appearance:grid-cols-2 @[42rem]/appearance:grid-cols-1 @[42rem]/appearance:gap-6",
          div { class: "grid min-w-0 gap-2",
            Label { r#for: "preview-preset", if zh { "预设主题" } else { "Preset" } }
            NativeSelect {
              id: "preview-preset", class: "scroll-mt-32",
              on_value_change: move |value: String| {
                if let Some(theme) = THEMES.iter().find(|theme| theme.name == value) {
                  palette.set(Palette::new(theme.name));
                }
              },
              for theme in THEMES {
                NativeSelectOption { key: "{theme.name}", value: theme.name, selected: preset == theme.name,
                  "{theme.title}"
                }
              }
            }
          }
          div { class: "grid min-w-0 gap-2",
            Label { r#for: "preview-density", if zh { "密度" } else { "Density" } }
            NativeSelect {
              id: "preview-density",
              on_value_change: move |value: String| density.set(match value.as_str() {
                "compact" => UiDensity::Compact,
                "touch" => UiDensity::Touch,
                _ => UiDensity::Comfortable,
              }),
              NativeSelectOption { value: "compact", selected: density() == UiDensity::Compact,
                if zh { "紧凑" } else { "Compact" }
              }
              NativeSelectOption { value: "comfortable", selected: density() == UiDensity::Comfortable,
                if zh { "默认" } else { "Default" }
              }
              NativeSelectOption { value: "touch", selected: density() == UiDensity::Touch,
                if zh { "触控" } else { "Touch" }
              }
            }
          }
          fieldset { class: "col-span-full min-w-0",
            legend { class: "mb-2 text-sm font-medium", if zh { "控件圆角" } else { "Control radius" } }
            div { class: "grid grid-cols-4 rounded-lg bg-muted p-0.5",
              for value in [None, Some(0), Some(6), Some(14)] {
                button {
                  r#type: "button",
                  class: "min-h-10 rounded-md text-xs font-medium text-muted-foreground hover:text-foreground aria-pressed:bg-background aria-pressed:text-foreground aria-pressed:shadow-sm",
                  "aria-pressed": if radius() == value { "true" } else { "false" },
                  onclick: move |_| radius.set(value),
                  if let Some(px) = value { "{px} px" } else if zh { "自动" } else { "Auto" }
                }
              }
            }
          }
          div { class: "flex min-h-10 items-center justify-between gap-2",
            Label { r#for: "preview-raised", if zh { "立体外观" } else { "Raised" } }
            Switch { id: "preview-raised", checked: raised(), on_checked_change: move |on| raised.set(on) }
          }
          div { class: "flex min-h-10 items-center justify-between gap-2",
            Label { r#for: "preview-reduce", if zh { "减少动效" } else { "Reduce motion" } }
            Switch { id: "preview-reduce", checked: reduce(), on_checked_change: move |on| reduce.set(on) }
          }
          details {
            class: "col-span-full min-w-0 rounded-lg border border-border px-3 text-sm", "data-theme-edits": "",
            summary { class: "cursor-pointer py-3 font-medium wrap-anywhere",
              if zh { "颜色与阴影" } else { "Colors and shadows" }
            }
            div { class: "grid min-w-0 grid-cols-1 gap-4 pb-4",
              p { class: "text-xs leading-5 text-muted-foreground wrap-anywhere",
                if zh { "输入十六进制颜色。正文对比度至少为 4.5∶1。切换预设将还原配色。" }
                else { "Enter hex colors. Aim for 4.5∶1 or higher for text. Switching presets resets colors." }
              }
              ColorEdits { zh, palette, reset: reset() }
              div { class: "grid min-w-0 gap-2",
                Label { r#for: "preview-shadow", if zh { "阴影" } else { "Shadow" } }
                NativeSelect {
                  id: "preview-shadow",
                  on_value_change: move |value: String| match value.as_str() {
                    "auto" => shadow.set("auto"),
                    "flat" => shadow.set("flat"),
                    "soft" => shadow.set("soft"),
                    "deep" => shadow.set("deep"),
                    _ => {}
                  },
                  for (value, en, cn) in [("auto", "Auto", "自动"), ("flat", "Flat", "平面"), ("soft", "Soft", "柔和"), ("deep", "Deep", "深邃")] {
                    NativeSelectOption { value, selected: shadow() == value,
                      if zh { "{cn}" } else { "{en}" }
                    }
                  }
                }
              }
            }
          }
          Button {
            variant: ButtonVariant::Outline,
            class: "col-span-full",
            onclick: move |_| {
              palette.set(Palette::new("nord"));
              reset += 1;
              shadow.set("auto");
              density.set(UiDensity::Comfortable);
              raised.set(true);
              reduce.set(false);
              sheet.set(false);
              radius.set(None);
            },
            if zh { "重置外观" } else { "Reset appearance" }
          }
        }
        div {
          class: "min-w-0 rounded-2xl border border-border bg-background px-3 pt-4 pb-6 text-foreground @[30rem]/appearance:px-8 @[30rem]/appearance:pb-9",
          "data-site-theme-preview": "",
          "data-dxui-project": (!rule.is_empty()).then_some(""),
          "data-theme": preset,
          "data-dxui-surface": raised().then_some("raised"),
          "data-dxui-motion": reduce().then_some("off"),
          div { class: "mb-4 flex flex-wrap items-center justify-between gap-2",
            h2 { class: "text-lg font-semibold capitalize", "{preset}" }
            div { class: "flex max-w-full gap-1", "aria-hidden": "true",
              for color in ["bg-primary", "bg-secondary", "bg-chart-3", "bg-success", "bg-warning", "bg-destructive"] {
                span { class: "aspect-square w-5 rounded-full border border-border {color}" }
              }
            }
          }
          DensityProvider { density: density(), ProjectForm { zh, sheet } }
        }
      }
      p { class: "mt-3 text-sm text-muted-foreground",
        if zh { "部分浏览器会为原生选择框保留系统圆角。" }
        else { "Some browsers keep their own corners on native selects." }
      }
      div { class: "mt-8 flex flex-wrap items-center justify-between gap-3",
        h2 { class: "text-xl font-semibold", if zh { "在项目中使用" } else { "Use in your project" } }
        InstallPicker {}
      }
      p { class: "mt-3 leading-7",
        if zh {
          "在已初始化的项目中添加预设。将 Rust 代码保存到 "
          code { class: super::INLINE_CODE, "src/theme.rs" }
          "，在入口声明 "
          code { class: super::INLINE_CODE, "mod theme;" }
          "，用 "
          code { class: super::INLINE_CODE, "theme::ProjectTheme" }
          " 包裹需要应用主题的内容，最后重新构建 Tailwind CSS。"
          if local { "源码模式需要已拷贝支持密度的组件，例如 Input。" }
        } else {
          "Add the preset to an initialized project. Save the Rust code as "
          code { class: super::INLINE_CODE, "src/theme.rs" }
          ", declare "
          code { class: super::INLINE_CODE, "mod theme;" }
          " and wrap your content in "
          code { class: super::INLINE_CODE, "theme::ProjectTheme" }
          ". Rebuild Tailwind after saving the files."
          if local { " Copy a component with density support, such as Input, first." }
        }
      }
      if raised() || reduce() {
        p { class: "mt-2 text-sm font-medium",
          if zh { "立体外观和局部减少动效需要 0.12 或更高版本的组件和配套样式表。使用 0.11.0 时，请关闭这两个选项。" }
          else { "Raised and local motion control require version 0.12 or later and a matching stylesheet. Turn both off for 0.11.0." }
        }
      }
      CodeBlock {
        code: format!("dxui theme add {preset}"),
        copy_label: if zh { "复制主题命令" } else { "Copy theme command" },
        "data-theme-command": "",
      }
      if !rule.is_empty() {
        p { key: "{rule}", class: "mt-4 text-sm leading-6",
          if zh { "将下面的规则放到 " } else { "Place this rule at the end of " }
          code { class: super::INLINE_CODE, "assets/dioxus-shadcn.css" }
          if zh { " 末尾。再次调整时替换同名规则。" } else { ". Replace the previous rule when updating this preset." }
        }
        CodeBlock {
          code: rule.clone(), lang: "css",
          copy_label: if zh { "复制主题 CSS" } else { "Copy theme CSS" },
          "data-theme-css": "",
        }
      }
      CodeBlock {
        key: "{wrapper}", code: wrapper.clone(), lang: "rust".to_string(),
        copy_label: if zh { "复制主题组件" } else { "Copy theme component" },
        "data-theme-wrapper": "",
      }
    }
  }
}

fn theme_wrapper(
  preset: &str,
  density: UiDensity,
  raised: bool,
  reduce: bool,
  custom: bool,
  local: bool,
) -> String {
  let imports = if local {
    "use crate::components::ui::{density::DensityProvider, utils::UiDensity};"
  } else {
    "use dioxus_shadcn::{DensityProvider, UiDensity};"
  };
  let surface = if raised { "\n      \"data-dxui-surface\": \"raised\"," } else { "" };
  let motion = if reduce { "\n      \"data-dxui-motion\": \"off\"," } else { "" };
  let scope = if custom { "\n      \"data-dxui-project\": \"\"," } else { "" };
  format!(
    r#"use dioxus::prelude::*;
{imports}

#[component]
pub fn ProjectTheme(children: Element) -> Element {{
  rsx! {{
    div {{
      class: "bg-background text-foreground",
      "data-theme": "{preset}",{scope}{surface}{motion}
      DensityProvider {{ density: UiDensity::{density:?}, {{children}} }}
    }}
  }}
}}"#
  )
}

#[component]
fn ProjectForm(zh: bool, mut sheet: Signal<bool>) -> Element {
  let mut name = use_signal(|| "Dioxus UI".to_string());
  let mut public = use_signal(|| false);
  let mut notes = use_signal(String::new);
  let mut open = use_signal(|| false);
  let visible = if zh { "公开" } else { "Public" };
  let private = if zh { "私有" } else { "Private" };
  let bottom = if zh { "底部抽屉" } else { "Drawer" };
  let side = if zh { "侧边面板" } else { "Sheet" };
  let preview = if zh { "预览项目" } else { "Preview project" };
  let disabled = name().trim().is_empty();
  let density = use_density();
  let trigger = button_class(ButtonVariant::Primary, ButtonSize::Md, density, "px-2 sm:px-3");
  let summary = rsx! {
    div {
      class: "min-h-0 overflow-y-auto text-foreground [overflow-wrap:anywhere]",
      role: "region", tabindex: "0", "aria-label": if zh { "项目详情" } else { "Project details" },
      svg {
        class: "mb-5 h-28 w-full rounded-lg bg-muted", view_box: "0 0 360 120",
        preserve_aspect_ratio: "xMidYMid slice", "aria-hidden": "true",
        circle { class: "fill-chart-3", cx: "268", cy: "48", r: "20" }
        path { class: "fill-chart-2", d: "M0 100 102 29 208 97 281 67 360 106V120H0Z" }
        path { class: "fill-primary", d: "M0 68 44 43 123 102 195 53 328 120H0Z" }
        path { class: "fill-foreground", opacity: "0.8", d: "M130 120 273 76 300 88 360 58V120Z" }
      }
      Badge { variant: BadgeVariant::Secondary, if public() { "{visible}" } else { "{private}" } }
      h2 { id: "project-preview-title", class: "mt-3 text-2xl font-semibold tracking-tight", "{name}" }
      p { class: "mt-2 whitespace-pre-wrap text-sm leading-6", "{notes}" }
    }
    Button {
      "data-dxui-autofocus": "", onclick: move |_| open.set(false),
      if zh { "编辑项目" } else { "Edit project" }
    }
  };

  rsx! {
    Card { class: "mx-auto grid w-full max-w-md grid-cols-1 gap-4 p-4 @[30rem]/appearance:p-6",
      h3 { class: "text-xl font-semibold", if zh { "项目设置" } else { "Project settings" } }
      div { class: "grid gap-2",
        Label { r#for: "project-name", if zh { "项目名称" } else { "Project name" } }
        Input { id: "project-name", value: name(), on_value_change: move |value| name.set(value) }
      }
      div { class: "grid gap-2",
        Label { r#for: "project-visibility", if zh { "可见范围" } else { "Visibility" } }
        NativeSelect {
          id: "project-visibility",
          on_value_change: move |value: String| public.set(value == "public"),
          NativeSelectOption { value: "private", selected: !public(), "{private}" }
          NativeSelectOption { value: "public", selected: public(), "{visible}" }
        }
      }
      div { class: "grid gap-2",
        Label { r#for: "project-notes", if zh { "简介" } else { "Description" } }
        Textarea {
          id: "project-notes", size: TextareaSize::Sm, value: notes(),
          placeholder: if zh { "介绍一下这个项目" } else { "What are you building?" },
          on_value_change: move |value| notes.set(value),
        }
      }
      div { class: "flex flex-wrap items-center justify-between gap-2",
        Dropdown {
          DropdownTrigger {
            class: button_class(ButtonVariant::Outline, ButtonSize::Md, density, "gap-1 px-2 sm:gap-2 sm:px-3"),
            span { class: "sr-only", if zh { "预览面板 " } else { "Preview panel " } }
            if sheet() { "{side}" } else { "{bottom}" }
            svg { class: "size-4", view_box: "0 0 16 16", fill: "none", stroke: "currentColor",
              stroke_width: "1.5", "aria-hidden": "true", path { d: "m4 6 4 4 4-4" }
            }
          }
          DropdownContent { align: DropdownAlign::Start,
            DropdownRadioGroup {
              value: if sheet() { "sheet" } else { "drawer" },
              on_value_change: move |value: String| sheet.set(value == "sheet"),
              DropdownRadioItem { value: "drawer", "{bottom}" }
              DropdownRadioItem { value: "sheet", "{side}" }
            }
          }
        }
        if sheet() {
          Sheet { open: open(), on_open_change: move |next| open.set(next),
            SheetTrigger { class: trigger, disabled, "{preview}" }
            SheetOverlay {}
            SheetContent {
              class: "flex w-[90%] flex-col sm:max-w-sm", "aria-labelledby": "project-preview-title",
              {summary}
            }
          }
        } else {
          Drawer { open: open(), on_open_change: move |next| open.set(next),
            DrawerTrigger { class: trigger, disabled, "{preview}" }
            DrawerOverlay {}
            DrawerContent {
              class: "mx-auto flex max-w-xl flex-col", "aria-labelledby": "project-preview-title",
              {summary}
            }
          }
        }
      }
    }
  }
}
