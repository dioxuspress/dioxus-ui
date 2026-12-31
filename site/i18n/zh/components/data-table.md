## API 概览

数据表格自带 `DataTablePagination`，用到独立的 Pagination 组件时才需要另加 `pagination`。
0.12 版 CLI 只复制数据表格和必要的辅助模块，保留已复制的其他组件。
如需复制 0.11.0 版的整组组件，可运行 `dxui add data-table table pagination checkbox command`。

使用 0.11.0 版 CLI 复制发布记录示例时，额外复制的脚本还需要 `serde`、`serde_json` 和 `wasm-bindgen`。
用 0.12 版 CLI 在空项目中运行 `dxui add data-table button`，只需依赖 Dioxus。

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

状态辅助函数：

- `data_table_toggle_sort(current, column_id)`
- `data_table_page_count(total_items, page_size)`
- `data_table_page_window(page, page_size, total_items)`
- `data_table_toggle_row(selected_ids, row_id)`
- `data_table_toggle_all_rows(selected_ids, visible_ids)`
- `data_table_toggle_column(hidden_ids, column_id)`
- `data_table_is_column_visible(hidden_ids, column_id)`

## 无障碍说明

请在 `DataTableContainer` 内使用语义化的 `Table` 部件或原生表格标记。排序表头映射为 `aria-sort`，选中行映射为 `data-selected`，隐藏单元格使用 `hidden` 属性，加载状态内容使用 `role="status"`。筛选、键盘快捷键、异步数据加载与虚拟滚动仍由应用自行管理。

`DataTableSelectedCount` 默认显示英文。要显示中文计数，可以像第一个示例那样使用带有 `role="status"` 和 `text-sm text-muted-foreground` 样式的段落。按行 ID 保存选择，筛选后仍保留隐藏行的选中状态，并按全部数据统计总行数。

发布记录示例中的分页按钮在空间不足时自动换行。放大文字后，按 Tab 将焦点移到“发布记录”表格，再用左右方向键查看其余列。横向滚动只发生在 `DataTableContainer` 内。

系统开启“减少动态效果”或祖先元素设置 `data-dxui-motion="off"` 时，`DataTableRow` 的颜色变化会立即生效。
