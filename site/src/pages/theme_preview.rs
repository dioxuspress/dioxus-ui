//! Preview a local palette without persisting it through the header controller.
use dioxus::prelude::*;
use dioxus_shadcn::{
  Badge, BadgeVariant, Button, ButtonVariant, Card, DensityProvider, Input, Label, NativeSelect,
  NativeSelectOption, Switch, Textarea, TextareaSize, UiDensity,
};

use crate::themes::THEMES;

#[component]
pub(super) fn ThemePreview(zh: bool, mut preset: Signal<&'static str>) -> Element {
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
    }
  }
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
