use dioxus::prelude::*;
use dioxus_shadcn::{
  Button, ButtonSize, ButtonVariant, Pagination, PaginationContent, PaginationEllipsis,
  PaginationItem, PaginationLink, PaginationRangeItem, UiDensity, pagination_range, use_density,
};

const TOTAL_ITEMS: u32 = 128;
const PAGE_SIZES: [u32; 3] = [10, 25, 50];

#[component]
pub fn PaginationSummaryDemo(#[props(default)] zh: bool) -> Element {
  let mut page = use_signal(|| 2_u32);
  let mut per_page = use_signal(|| 10_u32);
  let total_pages = TOTAL_ITEMS.div_ceil(per_page());
  let current = page().clamp(1, total_pages);
  let start = (current - 1) * per_page() + 1;
  let end = (current * per_page()).min(TOTAL_ITEMS);
  let entries = pagination_range(current, total_pages, 1);
  let rows = if zh { "每页条数" } else { "Rows per page" };
  let columns = "@max-[32em]:grid @max-[32em]:w-full @max-[32em]:max-w-56 @max-[32em]:grid-cols-3";
  let compact = "@max-[32em]:w-[min(3rem,28cqi)] @max-[32em]:min-w-0 @max-[32em]:px-0";
  // Keep the Touch targets large enough with 0.11.0 as well.
  let targets = if use_density() == UiDensity::Touch {
    "[&_button]:min-w-[48px] [&_button]:min-h-[max(2.5rem,48px)] [&_button]:rounded-[4px]"
  } else {
    ""
  };

  rsx! {
    div { class: "@container grid w-full grid-cols-1 gap-4 p-1 tabular-nums wrap-anywhere",
      lang: if zh { "zh" } else { "en" },
      div { class: "flex flex-wrap items-center justify-between gap-3 text-sm",
        p { role: "status", class: "text-muted-foreground",
          if zh { "第 {start}–{end} 条，共 {TOTAL_ITEMS} 条" } else { "{start}–{end} of {TOTAL_ITEMS} results" }
        }
        div { role: "group", "aria-label": rows, class: "flex flex-wrap items-center gap-2 @max-[32em]:w-full",
          span { class: "text-muted-foreground", "{rows}" }
          div { class: "flex gap-1 {columns}",
            for size in PAGE_SIZES {
              Button {
                key: "{size}",
                r#type: "button",
                class: "min-w-[48px] rounded-[4px] px-1 tabular-nums",
                variant: if per_page() == size { ButtonVariant::Primary } else { ButtonVariant::Outline },
                size: ButtonSize::Xs,
                "aria-pressed": (per_page() == size).to_string(),
                onclick: move |_| {
                  if per_page() != size {
                    per_page.set(size);
                    page.set(1);
                  }
                },
                "{size}"
              }
            }
          }
        }
      }
      Pagination {
        "aria-label": if zh { "结果分页" } else { "Result pages" },
        class: "mx-0 justify-start {targets}",
        PaginationContent {
          class: "justify-start @max-[32em]:justify-items-center {columns}",
          PaginationItem {
            PaginationLink {
              class: compact,
              disabled: current == 1,
              "aria-label": if zh { "上一页" } else { "Previous" },
              onclick: move |_| page.set(current.saturating_sub(1).max(1)),
              span { class: "@max-[32em]:hidden", if zh { "上一页" } else { "Previous" } }
              span { class: "@[32em]:hidden rtl:-scale-x-100", "aria-hidden": "true", "←" }
            }
          }
          // Key each page by number so keyboard focus follows it as the gaps move.
          {entries.into_iter().enumerate().map(|(index, entry)| match entry {
            PaginationRangeItem::Page(number) => rsx! {
              PaginationItem { key: "page-{number}",
                PaginationLink {
                  class: compact,
                  active: current == number,
                  "aria-label": if zh { "第 {number} 页" } else { "Page {number}" },
                  onclick: move |_| page.set(number),
                  "{number}"
                }
              }
            },
            PaginationRangeItem::Ellipsis => rsx! {
              PaginationItem { key: "gap-{index}", PaginationEllipsis { class: "@max-[32em]:w-[min(3rem,28cqi)]" } }
            },
          })}
          PaginationItem {
            PaginationLink {
              class: compact,
              disabled: current == total_pages,
              "aria-label": if zh { "下一页" } else { "Next" },
              onclick: move |_| page.set((current + 1).min(total_pages)),
              span { class: "@max-[32em]:hidden", if zh { "下一页" } else { "Next" } }
              span { class: "@[32em]:hidden rtl:-scale-x-100", "aria-hidden": "true", "→" }
            }
          }
        }
      }
    }
  }
}
