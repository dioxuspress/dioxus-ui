use dioxus::prelude::*;
use dioxus_shadcn::{
  Button, ButtonSize, ButtonVariant, DataTable, DataTableCell, DataTableContainer, DataTableEmpty,
  DataTableHeaderCell, DataTableLoading, DataTablePagination, DataTableRow, DataTableToolbar,
  data_table_is_column_visible, data_table_page_count, data_table_toggle_column,
};

const PAGE_SIZE: usize = 2;

#[component]
pub fn DataTableStatesDemo(#[props(default)] zh: bool) -> Element {
  let stable = if zh { "稳定版" } else { "Stable" };
  let archived = if zh { "已归档" } else { "Archived" };
  let releases = [
    ("v0.7.0", stable, "2026-11-24", "142 KB"),
    ("v0.6.8", stable, "2026-11-18", "138 KB"),
    ("v0.6.7", archived, "2026-11-09", "134 KB"),
    ("v0.6.6", archived, "2026-10-28", "131 KB"),
    ("v0.6.5", archived, "2026-10-14", "129 KB"),
  ];
  let mut page = use_signal(|| 1_usize);
  let mut hidden_cols = use_signal(Vec::<String>::new);
  let mut mode = use_signal(|| "data");
  let show_date = data_table_is_column_visible(&hidden_cols(), "date");
  let show_size = data_table_is_column_visible(&hidden_cols(), "size");
  let page_count = data_table_page_count(releases.len(), PAGE_SIZE);
  let start = (page() - 1) * PAGE_SIZE;
  let visible_rows = &releases[start..(start + PAGE_SIZE).min(releases.len())];

  rsx! {
    DataTable {
      DataTableToolbar {
        div { class: "flex flex-wrap gap-2",
          for (key, en, cn) in [("data", "Data", "数据"), ("loading", "Loading", "加载中"), ("empty", "Empty", "空状态")] {
            Button {
              key: "{key}",
              "aria-pressed": (mode() == key).to_string(),
              size: ButtonSize::Xs,
              variant: if mode() == key { ButtonVariant::Primary } else { ButtonVariant::Outline },
              onclick: move |_| mode.set(key),
              if zh { "{cn}" } else { "{en}" }
            }
          }
        }
        if mode() == "data" {
          div { class: "flex flex-wrap gap-2",
            Button {
              size: ButtonSize::Xs,
              variant: if show_date { ButtonVariant::Soft } else { ButtonVariant::Outline },
              onclick: move |_| hidden_cols.set(data_table_toggle_column(&hidden_cols(), "date")),
              if show_date {
                if zh { "隐藏日期" } else { "Hide date" }
              } else {
                if zh { "显示日期" } else { "Show date" }
              }
            }
            Button {
              size: ButtonSize::Xs,
              variant: if show_size { ButtonVariant::Soft } else { ButtonVariant::Outline },
              onclick: move |_| hidden_cols.set(data_table_toggle_column(&hidden_cols(), "size")),
              if show_size {
                if zh { "隐藏大小" } else { "Hide size" }
              } else {
                if zh { "显示大小" } else { "Show size" }
              }
            }
          }
        }
      }
      DataTableContainer {
        if mode() == "loading" {
          DataTableLoading { if zh { "正在加载发布文件…" } else { "Fetching release artifacts..." } }
        } else if mode() == "empty" {
          DataTableEmpty { span { role: "status", if zh { "暂无发布记录" } else { "No releases yet" } } }
        } else {
          table {
            "aria-label": if zh { "发布记录" } else { "Releases" },
            tabindex: "0",
            class: "w-full text-sm whitespace-nowrap focus-visible:outline-2 focus-visible:-outline-offset-2 max-sm:[&_:is(th,td)]:px-1",
            thead {
              tr {
                DataTableHeaderCell { if zh { "版本" } else { "Version" } }
                DataTableHeaderCell { if zh { "状态" } else { "Status" } }
                if show_date {
                  DataTableHeaderCell { if zh { "发布日期" } else { "Published" } }
                }
                if show_size {
                  DataTableHeaderCell { if zh { "大小" } else { "Size" } }
                }
              }
            }
            tbody {
              for (version, channel, published, bundle) in visible_rows {
                DataTableRow { key: "{version}",
                  DataTableCell { class: "font-medium", "{version}" }
                  DataTableCell { "{channel}" }
                  DataTableCell { hidden: !show_date, "{published}" }
                  DataTableCell { hidden: !show_size, "{bundle}" }
                }
              }
            }
          }
        }
      }
      if mode() == "data" {
        DataTablePagination {
          p { class: "text-sm text-muted-foreground", role: "status",
            if zh { "第 {page} 页，共 {page_count} 页" } else { "Page {page} of {page_count}" }
          }
          div { class: "flex flex-wrap gap-2",
            Button {
              size: ButtonSize::Sm,
              variant: ButtonVariant::Outline,
              disabled: page() <= 1,
              onclick: move |_| page.set(page().saturating_sub(1).max(1)),
              if zh { "上一页" } else { "Previous" }
            }
            Button {
              size: ButtonSize::Sm,
              variant: ButtonVariant::Outline,
              disabled: page() >= page_count,
              onclick: move |_| page.set((page() + 1).min(page_count)),
              if zh { "下一页" } else { "Next" }
            }
          }
        }
      }
    }
  }
}
