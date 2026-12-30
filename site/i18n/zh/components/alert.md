## API 概览

- `Alert`（`variant`、`style`、`class`）
- `AlertTitle`（`class`）
- `AlertDescription`（`variant`、`class`）
- `AlertVariant`（`Default`、`Destructive`、`Success`、`Warning`、`Info`）
- `AlertStyle`（`Default`、`Soft`、`Outline`、`Dash`、`Solid`）
- `alert_class`
- `alert_styled_class`
- `alert_title_class`
- `alert_description_class`

`AlertVariant` 包含 `Default`、`Destructive` 以及状态变体 `Success`、`Warning` 和 `Info`。状态色用于背景和边框，正文保留前景色，以保证对比度（参见 [RFC 0058](../../../../docs/rfcs/0058-status-variants.md)）。通过 `AlertStyle` 可切换默认、柔和（`Soft`）、描边（`Outline`）、虚线（`Dash`）和实心高对比度（`Solid`）样式。

使用默认样式时，为 `AlertDescription` 和 `Alert` 传入相同的 `variant`，让浅色背景上的正文更易读。其他样式下，`AlertDescription` 会根据 `Alert` 的样式自动选择文字颜色。在窄栏中，可以给 `AlertTitle` 设置 `class: "leading-tight"`，增加多行标题的行距。

## 无障碍说明

`Alert` 始终渲染 `role="alert"`，因此仅用于需要立即播报的重要消息；对于无需打断用户的静态辅助说明，请改用普通的 `div`。

与 shadcn/ui v4 一致，`AlertTitle` 渲染为 `div`，以避免跳过页面的标题层级。当页面大纲确实需要标题语义时，请在其中包裹合适层级的标题元素（参见 [RFC 0054](../../../../docs/rfcs/0054-automated-accessibility-audit.md)）。
