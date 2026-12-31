## API 概览

- `DateTimePicker { id, open, default_open, on_open_change, children }`
- `DateTimePickerTrigger { invalid, disabled, class, children }`
- `DateTimePickerValue { placeholder, class, children }`
- `DateTimePickerContent { side, align, side_offset, dismiss, class, children }`
- `DateTimePickerInput { value, include_seconds, placeholder, invalid, disabled, on_value_change, class }`
- `TimePicker { value, include_seconds, minute_step, hour_label, minute_label, second_label, on_value_change, class }`
- `DateTimeWheel { value, min_year, max_year, include_seconds, minute_step, year_label, month_label, day_label, hour_label, minute_label, second_label, on_value_change, class }`
- `CalendarDateTime`, `CalendarTime`, `format_date_time(dt, include_seconds)`, `parse_date_time(text)`, `format_time(t, include_seconds)`, `parse_time(text)`

样式辅助函数：

- `date_time_picker_trigger_class(invalid, class)`
- `date_time_picker_value_class(class)`
- `date_time_picker_content_class(class)`
- `date_time_picker_input_class(invalid, class)`
- `time_picker_class(class)`
- `date_time_wheel_class(class)`

## 行为与交互

会议示例选中日期或调整时间后立即更新，点击“完成”关闭面板。“重置”会恢复到 2026 年 10 月 15 日 14:30。切换年份和月份只移动焦点，选中某一天才改变日期。两种语言下分钟步长均为 5 分钟。

输入示例允许 2020 至 2035 年。年份超出范围时会显示错误并隐藏滚轮，避免输入框和滚轮显示不同年份。清空输入会取消选择，滚轮回到初始日期等待下一次操作。旁边的时间控件可以选择秒，数值独立保存。

输入 `2028-02-29 18:07`，再把年份改成 2027。滚轮仍显示上次有效的日期和时间。点击高亮的 29 日即可恢复该值。重新选择相同值时，示例只切换输入框的 `key` 来替换无效草稿。

`DateTimePicker` 负责管理浮层开关状态并关联触发器与内容区，实际的 `CalendarDateTime`（或 `CalendarTime`）值由应用受控管理。开发者可根据业务场景选用三种形态：

1. **桌面日历 + 时间滚轮组合版**：在 `DateTimePickerContent` 中将 `Calendar`（可搭配 `CalendarSelect` 年/月下拉快选）与 `TimePicker` 并排组合。
2. **全滚轮版（`DateTimeWheel`）**：年 / 月 / 日 / 时 / 分（/ 秒）多列滚轮联动选择，切换年份或月份时自动按闰年与大小月天数裁剪日期。
3. **键盘输入 + 浮层联动版（`DateTimePickerInput`）**：支持直接输入 `YYYY-MM-DD HH:MM[:SS]` 或 `YYYY-MM-DDTHH:MM[:SS]`，非法文本自动标记 `aria-invalid`，并与浮层选择双向同步。

每个滚轮列（`CalendarWheelColumn`）均支持鼠标滚轮滚动、触摸/指针滑动、点击选项以及 `ArrowUp` / `ArrowDown` / `PageUp` / `PageDown` / `Home` / `End` 键盘步进。

0.12 版的 `DateTimeWheel` 将年月日放在同一行，宽度不足时把时间移到下一行。`TimePicker` 会将时、分和可选的秒放在同一行。在窄栏网格中可以使用 `grid-cols-1` 让列宽随容器收窄。源码安装时请更新 `calendar.rs` 和 `date_time_picker.rs`，再重新构建 Tailwind。

## 立体外观

使用 0.12 版组件及配套样式表，在外层容器设置 `data-dxui-surface="raised"`，增强面板的边框与阴影。
`DateTimePickerContent` 使用控件圆角。

## 无障碍说明

0.12 版中，按 Escape 关闭面板后，实线焦点框会回到会议时间按钮。输入不存在的日期 `2027-02-29 18:07` 或超出示例范围的 `2040-10-15 18:07`，强制配色下会出现虚线边框，焦点框仍为实线。可在父元素上设置 `--dxui-focus` 调整焦点框颜色。示例为 0.11.0 的输入框和触发按钮补上了这些样式。

0.12 版在较矮的屏幕上允许在面板内滚动。使用 0.11.0 时，可给 `DateTimePickerContent` 传入 `w-max max-h-[calc(100dvh-16px)] max-w-[calc(100vw-16px)] overflow-auto`，以便滚动到“重置”和“完成”按钮。

`DateTimePickerTrigger` 暴露 `aria-expanded` 与 `aria-haspopup="dialog"` 属性。`DateTimePickerContent` 渲染 `role="dialog"`，通过 `aria-labelledby` 关联触发器，并在打开时捕获 `Tab` 焦点循环。每个滚轮列均暴露 `role="listbox"` 与 `aria-label`，内部选项暴露 `role="option"` 与 `aria-selected`。
