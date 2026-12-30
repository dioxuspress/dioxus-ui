## API 概览

- `Status`
- `StatusVariant`
- `StatusSize`
- `status_class`

```rust
rsx! {
  Status { variant: StatusVariant::Success, label: "在线" }
  span { class: "flex items-center gap-2", Status { variant: StatusVariant::Warning }, "性能下降" }
}
```

`StatusVariant` 支持 `Neutral`（默认）、`Primary`、`Success`、`Warning`、`Info` 和 `Destructive`。
使用默认间距时，`Sm`、`Md`（默认）和 `Lg` 的直径分别为 0.375、0.5 和 0.75 rem，随根字号缩放。

## 无障碍说明

传入 `label` 时，Status 渲染为带有对应 `aria-label` 的 `role="img"`。省略 `label` 时，辅助技术会跳过圆点。
请在圆点旁写明状态，方便用户在无法分辨颜色时阅读。如果文字与圆点标签完全相同，可对重复文字设置
`aria-hidden="true"`，避免重复朗读（参见 [RFC 0059](../../../../docs/rfcs/0059-display-components.md)）。

Status 默认静止。添加脉冲效果时，可传入
`class: "animate-pulse motion-reduce:animate-none in-[[data-dxui-motion=off]]:animate-none"`。
系统要求减少动态效果或祖先元素设置 `data-dxui-motion="off"` 时，圆点都会停止闪烁。
