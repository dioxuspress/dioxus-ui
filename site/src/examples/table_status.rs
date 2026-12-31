use dioxus::prelude::*;
use dioxus_shadcn::{
  Avatar, AvatarFallback, Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Table, TableBody,
  TableCaption, TableCell, TableHead, TableHeader, TableRow,
};

#[component]
pub fn TableStatusDemo(#[props(default)] zh: bool) -> Element {
  let mut selected = use_signal(|| None);
  let members = [
    (
      "AL",
      "Ada Lovelace",
      ("Core Maintainer", "核心维护者"),
      ("Active", "活跃"),
      BadgeVariant::Success,
    ),
    (
      "GH",
      "Grace Hopper",
      ("Compiler Lead", "编译器负责人"),
      ("Reviewing", "审核中"),
      BadgeVariant::Info,
    ),
    (
      "MH",
      "Margaret Hamilton",
      ("Release Ops", "发布运维"),
      ("Invited", "已邀请"),
      BadgeVariant::Warning,
    ),
  ];

  rsx! {
    div { class: "grid min-w-0 gap-3",
      div { class: "min-w-0 overflow-hidden rounded-md border border-border",
        Table { class: "max-sm:[&_:is(th,td)]:px-1",
          TableCaption { class: "sr-only", if zh { "团队成员" } else { "Team members" } }
          TableHeader {
            TableRow {
              TableHead { if zh { "成员" } else { "Member" } }
              TableHead { class: "hidden sm:table-cell", if zh { "职责" } else { "Role" } }
              TableHead { if zh { "状态" } else { "Status" } }
              TableHead { class: "text-right", if zh { "操作" } else { "Action" } }
            }
          }
          TableBody {
            for (initials, name, (role, role_zh), (status, status_zh), variant) in members {
              TableRow { key: "{name}",
                TableCell {
                  div { class: "flex items-center gap-1.5 sm:gap-2.5",
                    Avatar { class: "h-8 w-8", AvatarFallback { class: "text-xs", "{initials}" } }
                    div {
                      span { class: "font-medium", "{name}" }
                      span { class: "block text-xs text-muted-foreground sm:hidden",
                        if zh { "{role_zh}" } else { "{role}" }
                      }
                    }
                  }
                }
                TableCell { class: "hidden text-muted-foreground sm:table-cell",
                  if zh { "{role_zh}" } else { "{role}" }
                }
                TableCell { class: "whitespace-nowrap",
                  Badge { variant, if zh { "{status_zh}" } else { "{status}" } }
                }
                TableCell { class: "text-right",
                  Button {
                    class: "whitespace-nowrap max-sm:px-1",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    "aria-label": if zh { "查看 {name}" } else { "Inspect {name}" },
                    onclick: move |_| selected.set(Some(name)),
                    if zh { "查看" } else { "Inspect" }
                  }
                }
              }
            }
          }
        }
      }
      if let Some(member) = selected() {
        p { class: "text-xs text-muted-foreground transition-opacity duration-[var(--dxui-duration-fast,135ms)] ease-[var(--dxui-ease,ease-out)] starting:opacity-0 motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none", role: "status",
          if zh { "已选成员：{member}" } else { "Selected member: {member}" }
        }
      }
    }
  }
}
