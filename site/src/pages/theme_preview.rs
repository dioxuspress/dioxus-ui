//! Preview a local palette without persisting it through the header controller.
use dioxus::prelude::*;
use dioxus_shadcn::{
  Badge, BadgeVariant, Button, ButtonVariant, Card, DensityProvider, Input, Label, NativeSelect,
  NativeSelectOption, Switch, Textarea, TextareaSize, UiDensity,
};

use super::{CodeBlock, InstallMode, InstallPicker};
use crate::themes::THEMES;

#[component]
pub(super) fn ThemePreview(zh: bool, mut preset: Signal<&'static str>) -> Element {
  let local = use_context::<Signal<InstallMode>>()() == InstallMode::Source;
  let mut density = use_signal(|| UiDensity::Comfortable);
  let mut raised = use_signal(|| true);
  let mut radius = use_signal(|| None::<u8>);
  let corners = radius().map(|px| {
    if raised() {
      format!("--dxui-radius-control: {px}px; --dxui-radius-surface: {}px", px * 2)
    } else {
      // The standard medium corner subtracts 2 px from the palette radius.
      format!("--radius: {}px", px + 2)
    }
  });

  let wrapper = theme_wrapper(preset(), density(), raised(), corners.as_deref(), local);
  rsx! {
    div { class: "@container/appearance mt-6",
      div { class: "grid items-center gap-5 @[42rem]/appearance:grid-cols-[14rem_1fr] @[42rem]/appearance:gap-8",
        div { class: "grid min-w-0 grid-cols-2 items-end gap-4 @[42rem]/appearance:grid-cols-1 @[42rem]/appearance:gap-6",
          div { class: "grid min-w-0 gap-2",
            Label { r#for: "preview-preset", if zh { "预设主题" } else { "Preset" } }
            NativeSelect {
              id: "preview-preset", class: "scroll-mt-32",
              on_value_change: move |value: String| {
                if let Some(theme) = THEMES.iter().find(|theme| theme.name == value) {
                  preset.set(theme.name);
                }
              },
              for theme in THEMES {
                NativeSelectOption { key: "{theme.name}", value: theme.name, selected: preset() == theme.name,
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
          Button {
            variant: ButtonVariant::Outline,
            class: "px-1 text-xs sm:px-2 sm:text-sm",
            onclick: move |_| {
              preset.set("nord");
              density.set(UiDensity::Comfortable);
              raised.set(true);
              radius.set(None);
            },
            if zh { "重置外观" } else { "Reset appearance" }
          }
        }
        div {
          class: "min-w-0 rounded-2xl border border-border bg-background px-3 pt-4 pb-6 text-foreground @[30rem]/appearance:px-8 @[30rem]/appearance:pb-9",
          "data-site-theme-preview": "",
          "data-theme": preset(),
          "data-dxui-surface": raised().then_some("raised"),
          style: corners,
          div { class: "mb-4 flex items-center justify-between gap-3",
            h2 { class: "text-lg font-semibold capitalize", "{preset}" }
            div { class: "flex gap-1", "aria-hidden": "true",
              for color in ["bg-primary", "bg-secondary", "bg-chart-3", "bg-success", "bg-warning", "bg-destructive"] {
                span { class: "size-5 rounded-full border border-border {color}" }
              }
            }
          }
          DensityProvider { density: density(), ProjectForm { zh } }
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
          "在已初始化的项目中添加预设，重新构建 Tailwind CSS。将 Rust 代码保存到 "
          code { class: super::INLINE_CODE, "src/theme.rs" }
          "，在入口声明 "
          code { class: super::INLINE_CODE, "mod theme;" }
          "，用 "
          code { class: super::INLINE_CODE, "theme::ProjectTheme" }
          " 包裹需要应用主题的内容。"
          if local { "源码模式需要已拷贝支持密度的组件，例如 Input。" }
        } else {
          "Add the preset to an initialized project and rebuild Tailwind. Save the Rust code as "
          code { class: super::INLINE_CODE, "src/theme.rs" }
          ", declare "
          code { class: super::INLINE_CODE, "mod theme;" }
          " and wrap your content in "
          code { class: super::INLINE_CODE, "theme::ProjectTheme" }
          "."
          if local { " Copy a component with density support, such as Input, first." }
        }
      }
      if raised() {
        p { class: "mt-2 text-sm font-medium",
          if zh { "立体外观需要开发版组件和配套样式表。使用 0.11.0 时，请先关闭立体外观。" }
          else { "Raised requires the development components and matching stylesheet. Turn it off for 0.11.0." }
        }
      }
      CodeBlock {
        code: format!("dxui theme add {preset}"),
        copy_label: if zh { "复制主题命令" } else { "Copy theme command" },
        "data-theme-command": "",
      }
      CodeBlock {
        code: wrapper, lang: "rust".to_string(),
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
  corners: Option<&str>,
  local: bool,
) -> String {
  let imports = if local {
    "use crate::components::ui::{density::DensityProvider, utils::UiDensity};"
  } else {
    "use dioxus_shadcn::{DensityProvider, UiDensity};"
  };
  let surface = if raised { "\n      \"data-dxui-surface\": \"raised\"," } else { "" };
  let style = corners.map(|css| format!("\n      style: \"{css}\",")).unwrap_or_default();
  format!(
    r#"use dioxus::prelude::*;
{imports}

#[component]
pub fn ProjectTheme(children: Element) -> Element {{
  rsx! {{
    div {{
      class: "bg-background text-foreground",
      "data-theme": "{preset}",{surface}{style}
      DensityProvider {{ density: UiDensity::{density:?}, {{children}} }}
    }}
  }}
}}"#
  )
}

#[component]
fn ProjectForm(zh: bool) -> Element {
  let mut name = use_signal(|| "Dioxus UI".to_string());
  let mut public = use_signal(|| false);
  let mut notes = use_signal(String::new);
  let mut preview = use_signal(|| false);
  let visible = if zh { "公开" } else { "Public" };
  let private = if zh { "私有" } else { "Private" };

  rsx! {
    Card { class: "mx-auto grid w-full max-w-md grid-cols-1 gap-4 p-4 @[30rem]/appearance:p-6",
      if preview() {
        div { class: "grid justify-items-start gap-3 [overflow-wrap:anywhere]", role: "status",
          Badge { variant: BadgeVariant::Secondary, if public() { "{visible}" } else { "{private}" } }
          h3 { class: "text-xl font-semibold", "{name}" }
          p { class: "whitespace-pre-wrap text-sm", "{notes}" }
        }
      } else {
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
      }
      Button {
        class: "justify-self-end", disabled: name().trim().is_empty(), onclick: move |_| preview.toggle(),
        if preview() {
          if zh { "编辑项目" } else { "Edit project" }
        } else if zh { "预览项目" } else { "Preview project" }
      }
    }
  }
}
