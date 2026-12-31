use dioxus::prelude::*;
use dioxus_shadcn::{
  Checkbox, DataTable, DataTableCell, DataTableContainer, DataTableHeaderCell, DataTableRow,
  DataTableSortDirection, DataTableToolbar, Input, data_table_toggle_row,
};

const USERS: [(&str, &str, u32); 4] = [
  ("ada", "Ada Lovelace", 36),
  ("alan", "Alan Turing", 41),
  ("grace", "Grace Hopper", 85),
  ("linus", "Linus Torvalds", 54),
];

#[component]
pub fn DataTableUsersDemo(#[props(default)] zh: bool) -> Element {
  let mut query = use_signal(String::new);
  let mut selected = use_signal(Vec::<String>::new);
  let mut ascending = use_signal(|| true);
  let filter = query.read().to_lowercase();
  let mut rows = USERS
    .iter()
    .filter(|(_, name, _)| name.to_lowercase().contains(&filter))
    .copied()
    .collect::<Vec<_>>();
  rows.sort_by_key(|(_, _, age)| *age);
  if !ascending() {
    rows.reverse();
  }
  let no_matches = rows.is_empty();
  let count = selected.read().len();
  let total = USERS.len();
  let direction = if ascending() {
    DataTableSortDirection::Ascending
  } else {
    DataTableSortDirection::Descending
  };

  rsx! {
    DataTable {
      DataTableToolbar {
        Input {
          class: "max-w-xs",
          "aria-label": if zh { "按姓名筛选" } else { "Filter names" },
          placeholder: if zh { "按姓名筛选…" } else { "Filter names…" },
          value: query(),
          on_value_change: move |value| query.set(value),
        }
      }
      DataTableContainer {
        table { class: "w-full text-sm whitespace-nowrap",
          thead {
            tr {
              DataTableHeaderCell { class: "px-2", span { class: "sr-only", if zh { "选择" } else { "Select" } } }
              DataTableHeaderCell { class: "px-2", if zh { "姓名" } else { "Name" } }
              DataTableHeaderCell { class: "px-2", sorted: true, direction,
                button {
                  r#type: "button",
                  class: "inline-flex min-h-10 items-center gap-1 font-medium",
                  onclick: move |_| ascending.toggle(),
                  if zh { "年龄" } else { "Age" }
                  span { "aria-hidden": "true", if ascending() { "↑" } else { "↓" } }
                }
              }
            }
          }
          tbody {
            for (id, name, age) in rows {
              DataTableRow { key: "{id}", selected: selected.read().iter().any(|row| row == id),
                DataTableCell { class: "px-2",
                  Checkbox {
                    "aria-label": if zh { "选择 {name}" } else { "Select {name}" },
                    checked: selected.read().iter().any(|row| row == id),
                    on_checked_change: move |_| selected.set(data_table_toggle_row(&selected(), id)),
                  }
                }
                DataTableCell { class: "px-2", "{name}" }
                DataTableCell { class: "px-2", "{age}" }
              }
            }
          }
        }
      }
      p { role: "status", class: "text-sm text-muted-foreground",
        if no_matches {
          if zh { "没有匹配的用户。" } else { "No matching users. " }
        }
        if zh { "已选 {count} 行，共 {total} 行" } else { "{count} of {total} rows selected" }
      }
    }
  }
}
