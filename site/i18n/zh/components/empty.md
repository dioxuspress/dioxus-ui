## API 概览

- `Empty`
- `EmptyHeader`
- `EmptyTitle`
- `EmptyDescription`
- `EmptyContent`
- `EmptyActions`
- 各组成部分的样式类辅助函数

## 无障碍说明

- Empty 不会隐式添加 `alert` 或 `status` 语义。
- 请在 `EmptyTitle` 和 `EmptyDescription` 中提供清晰的文本说明，确保用户无需依赖图标即可理解为空的原因。
- 操作按钮仍由应用作为常规控件自行管理。
- 对于可以撤销的操作，保留同一按钮并更新文案，避免键盘焦点丢失。在 `EmptyDescription` 内保留一个带 `role="status"` 的元素来播报结果。这些示例仅更新本地状态。
