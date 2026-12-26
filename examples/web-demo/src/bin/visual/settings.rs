use dioxus::prelude::*;
use dioxus_shadcn::{
  Badge, BadgeStyle, BadgeVariant, Button, ButtonSize, ButtonVariant, Card, Dialog, DialogContent,
  DialogDescription, DialogOverlay, DialogTitle, DialogTrigger, Switch, button_class, use_density,
};

#[component]
pub fn NotificationSettings(zh: bool) -> Element {
  let mut saved = use_signal(|| [true, false]);
  let mut draft = use_signal(|| *saved.peek());
  let mut open = use_signal(|| false);
  let changed = draft() != saved();
  let rows = if zh {
    [("提及我的消息", "有人在评论中提到我时立即通知。"), ("每周摘要", "每周一发送项目动态汇总。")]
  } else {
    [
      ("Mentions", "When someone tags you in a comment."),
      ("Weekly digest", "A project roundup every Monday."),
    ]
  };
  let status = match (zh, changed) {
    (true, true) => "未保存",
    (true, false) => "已保存",
    (false, true) => "Unsaved",
    (false, false) => "Saved",
  };
  rsx! {
    Card { class: "settings p-5 sm:p-7 rounded-[var(--dxui-radius-surface,calc(var(--radius)_-_2px))] border-[color:var(--dxui-edge,var(--border))] shadow-[shadow:var(--dxui-depth-surface,var(--shadow-sm))]",
      div { class: "flex flex-wrap items-center justify-between gap-2",
        h3 { class: "text-xl font-semibold tracking-tight", if zh { "邮件通知" } else { "Email alerts" } }
        Badge {
          role: "status",
          variant: if changed { BadgeVariant::Warning } else { BadgeVariant::Success },
          style: BadgeStyle::Soft,
          "{status}"
        }
      }
      div { class: "my-5 divide-y divide-border border-y border-border",
        for (index, (name, detail)) in rows.into_iter().enumerate() {
          div { class: "flex items-center justify-between gap-4 py-[var(--dxui-row-space,1rem)]",
            div {
              p { class: "font-medium", "{name}" }
              p { class: "mt-1 text-sm text-muted-foreground", "{detail}" }
            }
            Switch {
              "aria-label": name,
              checked: draft()[index],
              on_checked_change: move |value| draft.write()[index] = value,
            }
          }
        }
      }
      div { class: "flex flex-wrap justify-end gap-3",
        Button { variant: ButtonVariant::Outline, class: "rounded-[var(--dxui-radius-control,calc(var(--radius)_-_2px))]", onclick: move |_| draft.set(saved()),
          if zh { "重置" } else { "Reset" }
        }
        Dialog { open: open(), on_open_change: move |value| open.set(value),
          DialogTrigger {
            class: button_class(ButtonVariant::Primary, ButtonSize::Md, use_density(), "min-w-24 rounded-[var(--dxui-radius-control,calc(var(--radius)_-_2px))] shadow-[shadow:var(--dxui-depth-action,0_0_transparent)]"),
            if zh { "保存" } else { "Save" }
          }
          DialogOverlay {}
          DialogContent { class: "w-[calc(100%-2rem)] max-w-sm max-h-[90dvh] overflow-y-auto rounded-[var(--dxui-radius-surface,calc(var(--radius)_-_2px))] border-[color:var(--dxui-edge,var(--border))]",
            DialogTitle { if zh { "保存更改？" } else { "Save changes?" } }
            DialogDescription {
              if zh { "仅保存在当前预览中。" } else { "These preferences apply only to this preview." }
            }
            dl { class: "grid grid-cols-[1fr_auto] gap-3 border-y border-border py-4 text-sm",
              for (index, (name, _)) in rows.into_iter().enumerate() {
                dt { "{name}" }
                dd { class: "text-end font-semibold",
                  if draft()[index] {
                    if zh { "开启" } else { "On" }
                  } else if zh { "关闭" } else { "Off" }
                }
              }
            }
            div { class: "flex flex-wrap justify-end gap-3",
              Button { variant: ButtonVariant::Outline, onclick: move |_| open.set(false),
                if zh { "取消" } else { "Cancel" }
              }
              Button { onclick: move |_| { saved.set(draft()); open.set(false); },
                if zh { "确认" } else { "Confirm" }
              }
            }
          }
        }
      }
    }
  }
}
