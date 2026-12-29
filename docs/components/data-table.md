# Data Table

Data Table provides controlled composition parts and pure state helpers for
building sortable, selectable, paginated tables. It does not own row data,
fetching, filtering, or virtualization.

## Source Copy

```bash
dxui add data-table
```

The development CLI writes `src/components/ui/data_table.rs`, the shared
class helpers and module declarations. A fresh copy needs only Dioxus.
Adding Data Table again preserves previously copied components.

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["data-table"] }
```

```rust
use dioxus_shadcn::{DataTable, DataTableHeaderCell, DataTableSortDirection};
```

## API Surface

`DataTablePagination` is part of Data Table. Add `pagination` only for
the standalone Pagination component. To reproduce the 0.11.0 bundle,
run `dxui add data-table table pagination checkbox command`.

The release example includes `serde`, `serde_json` and `wasm-bindgen`
in its source setup for the scripts copied by CLI 0.11.0. With the
development CLI, a fresh `dxui add data-table button` needs only Dioxus.

- `DataTable { class, children }`
- `DataTableToolbar { class, children }`
- `DataTableContainer { class, children }`
- `DataTableHeaderCell { sorted, direction, class, children }`
- `DataTableRow { selected, disabled, class, children }`
- `DataTableCell { hidden, class, children }`
- `DataTablePagination { class, children }`
- `DataTableSelectedCount { count, total, class }`
- `DataTableEmpty { class, children }`
- `DataTableLoading { class, children }`

State helpers:

- `data_table_toggle_sort(current, column_id)`
- `data_table_page_count(total_items, page_size)`
- `data_table_page_window(page, page_size, total_items)`
- `data_table_toggle_row(selected_ids, row_id)`
- `data_table_toggle_all_rows(selected_ids, visible_ids)`
- `data_table_toggle_column(hidden_ids, column_id)`
- `data_table_is_column_visible(hidden_ids, column_id)`

## Accessibility Notes

Use semantic `Table` parts or table markup inside `DataTableContainer`.
Sorted headers map to `aria-sort`, selected rows map to `data-selected`, hidden
cells use `hidden`, and loading content uses `role="status"`. Filtering,
keyboard shortcuts, async loading, and virtualization remain app-owned.

`DataTableSelectedCount` displays an English sentence. For a translated
count, render a paragraph with `role="status"` and `text-sm text-muted-foreground`.
Keep selection by row ID. If filtering hides selected rows, count them
against the full dataset, as in the first example.

In the release example the pagination buttons wrap as a group of
separate actions. At large text sizes, Tab to the named table and
use the horizontal arrow keys to reach the last column. The table
scrolls inside `DataTableContainer`.

`DataTableRow` changes color immediately when the system requests reduced
motion or an ancestor sets `data-dxui-motion="off"`.
