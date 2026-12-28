use dioxus::prelude::*;
use dioxus_shadcn::{
  ButtonSize, ButtonVariant, Input, Label, OverlaySide, Popover, PopoverContent,
  PopoverDescription, PopoverHeader, PopoverTitle, PopoverTrigger, button_class, use_density,
};

#[component]
pub fn PopoverBasicDemo(#[props(default)] zh: bool) -> Element {
  let mut width = use_signal(|| 72_u8);
  let mut invalid = use_signal(|| None::<String>);

  rsx! {
    div { class: "mx-auto grid max-w-sm gap-4 text-sm",
      div { class: "flex flex-wrap items-center justify-between gap-2",
        p { role: "status", class: "font-medium tabular-nums",
          if zh { "栏宽 " } else { "Column " }
          "{width}%"
        }
        Popover { on_open_change: move |_| invalid.set(None),
          PopoverTrigger {
            class: button_class(ButtonVariant::Outline, ButtonSize::Sm, use_density(), ""),
            if zh { "调整宽度" } else { "Edit width" }
          }
          PopoverContent {
            side: OverlaySide::Top,
            class: "max-w-[calc(100vw-16px)] max-h-[calc(100dvh-16px)] overflow-auto",
            PopoverHeader {
              PopoverTitle { if zh { "栏宽" } else { "Column width" } }
              PopoverDescription {
                if invalid().is_some() {
                  span { role: "alert", class: "font-medium text-foreground",
                    if zh { "请输入 1 到 100 的整数。" } else { "Enter an integer, 1–100." }
                  }
                } else if zh {
                  "范围为 1 到 100 的整数。"
                } else {
                  "Whole numbers from 1 to 100."
                }
              }
            }
            Label { class: "mt-4 grid gap-2",
              if zh { "宽度（%）" } else { "Width (%)" }
              Input {
                class: "min-w-0",
                inputmode: "numeric",
                value: invalid().unwrap_or_else(|| width().to_string()),
                invalid: invalid().is_some(),
                on_value_change: move |text: String| {
                  match text.parse::<u8>() {
                    Ok(percent @ 1..=100) => {
                      width.set(percent);
                      invalid.set(None);
                    }
                    _ => invalid.set(Some(text)),
                  }
                },
              }
            }
          }
        }
      }
      div { class: "rounded-md bg-muted p-3",
        div {
          "aria-hidden": "true", style: "width: {width}%",
          class: "grid gap-2 text-primary",
          div { class: "mb-1 flex h-2 items-center border-x-2 border-current before:w-full before:border-t before:border-current" }
          div { class: "h-2 rounded-sm bg-current" }
          div { class: "h-2 rounded-sm bg-current opacity-60" }
          div { class: "h-2 w-2/3 rounded-sm bg-current opacity-60" }
        }
      }
    }
  }
}
