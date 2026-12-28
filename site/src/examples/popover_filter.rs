use dioxus::prelude::*;
use dioxus_shadcn::{
  Badge, BadgeSize, BadgeStyle, BadgeVariant, Button, ButtonSize, ButtonVariant, Checkbox, Label,
  Popover, PopoverContent, PopoverDescription, PopoverHeader, PopoverTitle, PopoverTrigger,
  button_class, use_density,
};

#[component]
pub fn PopoverFilterDemo(#[props(default)] zh: bool) -> Element {
  let mut open = use_signal(|| false);
  let initial = || [true, false, true];
  let mut applied = use_signal(initial);
  let mut draft = use_signal(initial);
  let count = applied().into_iter().filter(|&selected| selected).count();
  let statuses =
    if zh { ["投放中", "已暂停", "草稿"] } else { ["Active", "Paused", "Draft"] };
  let campaigns = if zh {
    ["春季上新", "夏日特惠", "秋季预告"]
  } else {
    ["Spring launch", "Summer sale", "Fall preview"]
  };

  rsx! {
    div { class: "mx-auto max-w-sm text-sm",
      div { class: "flex flex-wrap items-center justify-between gap-2",
        p { class: "font-medium", if zh { "推广活动" } else { "Campaigns" } }
        Popover {
          open: open(),
          on_open_change: move |next| {
            draft.set(applied());
            open.set(next);
          },
          PopoverTrigger {
            class: button_class(ButtonVariant::Outline, ButtonSize::Sm, use_density(), "gap-2"),
            if zh { "筛选" } else { "Filter" }
            Badge { variant: BadgeVariant::Secondary, style: BadgeStyle::Soft, size: BadgeSize::Xs,
              if count == 0 {
                if zh { "全部" } else { "All" }
              } else {
                "{count}"
              }
            }
          }
          PopoverContent { class: "w-64 max-w-[calc(100vw-16px)] max-h-[calc(100dvh-16px)] overflow-auto",
            PopoverHeader {
              PopoverTitle { if zh { "按状态筛选" } else { "Filter by status" } }
              PopoverDescription {
                if zh { "不勾选时显示全部活动。" } else { "Clear all to show every campaign." }
              }
            }
            div { class: "mt-2",
              for (index, label) in statuses.into_iter().enumerate() {
                Label { key: "{index}", class: "flex min-h-11 cursor-pointer items-center gap-4 rounded-md ps-3.5 hover:bg-muted",
                  Checkbox {
                    checked: draft()[index],
                    on_checked_change: move |next| draft.with_mut(|items| items[index] = next),
                  }
                  "{label}"
                }
              }
            }
            div { class: "mt-2 flex flex-wrap justify-between gap-2 border-t border-border pt-3",
              Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                onclick: move |_| draft.set([false; 3]),
                if zh { "重置" } else { "Reset" }
              }
              Button {
                size: ButtonSize::Sm,
                onclick: move |_| {
                  applied.set(draft());
                  open.set(false);
                },
                if zh { "应用" } else { "Apply" }
              }
            }
          }
        }
      }
      ul { "aria-live": "polite", class: "mt-3 border-t border-border",
        for (index, name) in campaigns.into_iter().enumerate() {
          if count == 0 || applied()[index] {
            li { key: "{index}", class: "flex flex-wrap items-center justify-between gap-2 border-b border-border py-2.5",
              "{name}"
              span { class: "text-xs text-muted-foreground", "{statuses[index]}" }
            }
          }
        }
      }
    }
  }
}
