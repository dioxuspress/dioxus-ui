## API 概览

- `Empty`
- `EmptyHeader`
- `EmptyTitle`
- `EmptyDescription`
- `EmptyContent`
- `EmptyActions`
- 各组成部分的样式类辅助函数

## 窄容器

0.12 版上下各留 2 rem，左右各留容器宽度的 6%，最多 2 rem。长单词放不下时
可以在词内换行。在 0.11.0 中给 `Empty` 传入
`class: "px-[min(6%,2rem)] wrap-anywhere"` 即可使用相同布局。
可用 `px-4` 固定水平内边距，或用 `wrap-normal` 恢复常规断词规则。

小号 `Button` 的操作文案较长时，传入 `class: "h-auto py-1.5"`，中号按钮
改用 `py-2.5`。按钮会随文字行数增高，触控模式的最小高度仍然生效。
展示筛选条件时，也要允许搜索词换行。

## 无障碍说明

- Empty 不会隐式添加 `alert` 或 `status` 语义。
- 请在 `EmptyTitle` 和 `EmptyDescription` 中提供清晰的文本说明，确保用户无需依赖图标即可理解为空的原因。
- 操作按钮仍由应用作为常规控件自行管理。
- 对于可以撤销的操作，保留同一按钮并更新文案，避免键盘焦点丢失。在 `EmptyDescription` 内保留一个带 `role="status"` 的元素来播报结果。这些示例仅更新本地状态。
