## API 概览

- `Link`
- `LinkVariant`（`Default`、`Primary`、`Secondary`、`Accent`、`Neutral`、`Muted`、`Success`、`Warning`、`Destructive`）
- `LinkUnderline`（`Always`、`Hover`、`None`）
- `link_class`

## 选择下划线

正文中的链接建议保留默认的 `Always`。按 Tab 键将焦点移到示例中的**徽标样式**。
`Hover` 模式在键盘聚焦和鼠标悬停时都会显示下划线。
**状态指示器**采用 `None`，用箭头提示读者可以点击。
链接上方标注的是 Rust 枚举值。

八个组件指南链接都使用绝对地址，复制到自己的项目后仍可访问，并保留所选语言。
使用时可换成自己的网址。如果链接会在新标签页打开，请在文字里提前说明。

```rust
rsx! {
  Link {
    href: "https://dioxuspress.dev",
    variant: LinkVariant::Primary,
    external: true,
    "DioxusPress（新标签页）"
  }
}
```

## 无障碍说明

`Link` 渲染原生 `<a>` 元素。遇到 `javascript:`、`data:` 等被拦截的协议时，
组件会省略 `href`。设置 `external: true` 后，组件会添加 `target="_blank"`
和 `rel="noopener noreferrer"`。

当前源码会在链接文字中混入页面前景色，并为键盘焦点绘制轮廓。
示例额外提供了适用于 0.11.0 的配色和焦点样式。如果自定义颜色或更换背景，
请在实际背景上检查常态和悬停时的文字对比度。
