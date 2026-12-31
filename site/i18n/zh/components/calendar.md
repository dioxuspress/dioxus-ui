## API 概览

- `Calendar { class, children }`
- `CalendarHeader { class, children }`
- `CalendarCaption { class, children }`
- `CalendarNav { class, children }`
- `CalendarNavButton { direction, disabled, onclick, class, children }`
- `CalendarGrid { class, children }`
- `CalendarHead { class, children }`
- `CalendarHeadCell { class, children }`
- `CalendarBody { class, children }`
- `CalendarRow { class, children }`
- `CalendarDay { date, selected, today, outside_month, disabled, range_state, focused, on_key_move, on_select, class, children }`
- `CalendarSelect { value, disabled, onchange, class, children }`（放在 `CalendarHeader` 内的紧凑型原生 `<select>`，用于年份与月份快速跳转）
- `CalendarWheelColumn { label, items, selected_index, on_select, class }`（支持鼠标滚轮、触摸/拖拽滑动、点击与键盘上下键的单列滚轮）
- `CalendarWheel { value, min_year, max_year, year_label, month_label, day_label, on_value_change, class }`（年/月/日三列联动滚轮选择器，自动按闰年与大小月裁剪天数）

属性与辅助函数使用的类型：

- `CalendarNavDirection`（`CalendarNavButton` 的 `direction` 属性类型）
- `CalendarKeyMove`（`on_key_move` 回调载荷）
- `CalendarMonth`, `CalendarWeekday`, `CalendarMonthGrid`, `CalendarPrimitiveDay`
- `CalendarTime`, `CalendarDateTime`

原语辅助函数：

- `calendar_month_grid(...)`
- `calendar_move_date(...)`
- `calendar_clamp_date(year, month, day)`
- `calendar_key_move(key, shift)`
- `calendar_range_state(...)`
- `days_in_month(year, month)`
- `is_leap_year(year)`

## 键盘交互

在 0.12 版中，从 10 月 15 日按右方向键移到 16 日，焦点框会跟着移动。按下回车或空格前，选中的仍是 15 日。日期下方的短线标记当前选择，强制配色下或焦点回到同一天时也能看见。翻月按钮、年月下拉框和滚轮列共用 2 px 焦点框。默认颜色取自 `--foreground`，可在日历上设置 `--dxui-focus` 调整。请在控件四周保留 2 px 空间。两个示例为 0.11.0 补上了这些样式。

0.12 版的 `CalendarWheelColumn` 允许竖向滑动选择日期。拖动两格后松手会保留结果，下一次轻触仍可直接选中一项。需要滚动页面时，请从滚轮外侧起滑。

仓库版调整字号、Tailwind 间距或列高后，选中项仍然居中。请保持同一列中所有选项等高。系统开启减少动态效果或祖先元素设置 `data-dxui-motion="off"` 时，选中项直接切换。此行为适用于 `CalendarWheel`、`TimePicker` 和 `DateTimeWheel`。已发布的 0.11.0 按 32 px 行高和 192 px 列高计算位置。

0.12 版的 `CalendarWheel` 可以随容器变窄，年份列至少保留 2.5rem。放入单列网格时，使用 `grid-cols-1` 让网格列也能收窄。源码安装需同步 `calendar.rs` 并重新构建 Tailwind。

当前可见月份、聚焦日期和选中日期均由应用受控管理。为每个日期单元格传入 `on_key_move` 即可启用网格的键盘导航管理：

```rust
let mut focused = use_signal(|| CalendarDate::unchecked(2026, 10, 15));
let mut selected = use_signal(|| None::<CalendarDate>);
let month = CalendarMonth::unchecked(focused().year, focused().month);

// Inside the week loop over `calendar_month_grid(month, ...)`:
rsx! {
  CalendarDay {
    date: day.date,
    selected: day.selected,
    outside_month: day.outside_month,
    focused: day.date == focused(),
    on_key_move: move |key_move| {
      focused.set(calendar_move_date(day.date, key_move, CalendarWeekday::Sunday));
    },
    on_select: move |date| {
      selected.set(Some(date));
      focused.set(date);
    },
    "{day.date.day}"
  }
}
```

- 仅有 `focused` 为真的日期单元格拥有 `tabindex="0"`，因此整个日历网格只占一个 `Tab` 停靠点。
- `ArrowLeft` 和 `ArrowRight` 按天移动，`ArrowUp` 和 `ArrowDown` 按周移动，`Page Up` 和 `Page Down` 按月移动（配合 `Shift` 按年移动），`Home` 和 `End` 跳转到当周的起始日和结束日。`calendar_key_move` 公开了这一按键映射逻辑。
- 按下导航键后，新变为 `focused` 的日期单元格会自动获取 DOM 焦点——无论 Dioxus 是复用了原有元素还是挂载了新元素（按日期设置 `key`）。在没有按键操作的情况下由应用代码直接修改 `focused` 不会移动 DOM 焦点，从而确保日历在渲染时绝不会抢占焦点。
- 点击、`Enter` 和 `Space` 会携带当天日期调用 `on_select`。
- 0.12 版的每个 `CalendarGrid` 各自处理键盘请求。在周首或周末重复按 `Home` 或 `End`，随后操作下拉框或滚轮时，焦点会保留在该控件上。脱离网格使用的日期按钮在同一应用内共享焦点请求。
- `CalendarNavButton` 接收 `onclick` 以处理月份切换导航。
- 从 `focused` 推导月份可保留一个 Tab 停靠点。用 `focused().add_months(1)` 或 `focused().add_months(-1)` 更新焦点日期，即可浏览相邻月份并保留原有选择。CLI 源码副本也包含日期运算函数。
- 移动到禁用日期上会导致目标变为无法接收焦点的禁用按钮；若有需要，请在应用逻辑中跳过禁用日期。

## 无障碍说明

0.12 版在默认根字号下，触控模式的日期按钮高 44px。含边框、内边距和六个间隔的日历需要 358px 才能放下七个 44px 宽的按钮。空间不足时，按钮随列宽收窄。当网格放不下七个 1.125rem 宽的日期和六个 4px 间隔时，星期标题和日期一起横向滚动。日期获得焦点时，网格会滚动到能看全按钮的位置。自定义类名时请保留网格滚动。年月下拉框可用 `flex flex-wrap` 包裹，分别加上 `flex-auto`，空间不足时就能分行显示。

换月时，0.12 版的 `CalendarRow` 会保留日期按钮的默认高度，让下方的滚轮留在原位。若自定义了日期按钮的高度，请同时调整行的最小高度。

使用 0.11.0 时，可在触控模式下给 `CalendarDay` 传入 `w-11 min-w-0 max-w-full justify-self-center`，给 `CalendarHeadCell` 传入 `max-w-full justify-self-center`。更新源码副本后请重新构建 Tailwind。

`Calendar` 暴露了 `grid`、`row`、`columnheader` 和 `gridcell` 角色。选中与禁用状态分别渲染 `aria-selected` 和 `aria-disabled`；今日、非当月日期以及区间状态仅渲染 `data-today`、`data-outside-month` 和 `data-range`。启用键盘管理的日期单元格采用漫游 `tabindex`（roving tabindex），并使 DOM 焦点跟随聚焦日期同步移动。左右方向键遵循视觉上的左右方向，暂未实现从右到左（RTL）镜像翻转。

`CalendarGrid` 和 `CalendarCaption` 均支持属性透传，请为标题设置 `id` 并将网格的 `aria-labelledby` 指向该 `id`（参见 [RFC 0040](../../../../docs/rfcs/0040-composite-widget-names.md)）。
