## API 概览

- `HoverCard`
- `HoverCardTrigger`
- `HoverCardContent`
- `HoverCardHeader`
- `HoverCardTitle`
- `HoverCardDescription`
- `HoverCardSide`
- `HoverCardAlign`
- `HoverCardPrimitiveConfig`
- `hover_card_content_class`

该模块还重导出了 `OverlaySide`、`OverlayAlign` 与 `PopoverPrimitiveConfig`，方便直接从 `dioxus_shadcn::hover_card` 导入使用。

## 行为与交互

`HoverCard` 持有悬浮卡片是否打开的状态，内部各子部件均读取该状态，因此必须放置在 `HoverCard` 内部（参见 [RFC 0077](../../../../docs/rfcs/0077-component-owned-state.md)）：

```rust
rsx! {
  HoverCard {
    HoverCardTrigger { href: "/users/dioxus", "@dioxus" }
    HoverCardContent { "Fullstack app framework for Rust." }
  }
}
```

可传入 `open` 与 `on_open_change` 进行受控管理，或传入 `default_open` 默认打开；两种模式下 `on_open_change` 都会接收每一次状态变化。

- 指针悬停在触发器上时，会在等待 `open_delay_ms`（默认 `700` 毫秒）后打开卡片。键盘聚焦触发器时会立即打开。
- 在 `close_delay_ms`（默认 `300` 毫秒）内从触发器移入卡片，就能继续点击卡片里的链接。0.12 版中，只要焦点仍在触发器或卡片内，移走鼠标也能继续阅读。
- 点击触发器会正常跳转链接并保持卡片打开。
- 触控指针（touch）不会触发打开悬浮卡片。
- `HoverCardTrigger` 渲染带有必填 `href` 的 `a` 标签，并透传 `target`、`rel` 等链接属性。
- 内容容器锚定到 `HoverCardTrigger`。
- 内容采用固定定位放置在锚点旁，首选方向空间不足时自动翻转至对侧，偏移以保持在视口内，并跟随窗口缩放与滚动。`side_offset` 默认为 `4` 像素。
- `side` 默认为 `Bottom`，`align` 默认为 `Center`。定位完成后，渲染的 `data-side` 会更新为实际翻转后的方向。
- `Escape`、外部指针按下及焦点移出外部会根据 `dismiss`（默认 `DismissBehavior::popover_default()`）关闭卡片。

Web 渲染器由 `npm run verify:runtime-interactions` 覆盖测试。

## 0.12 版

卡片与视口边缘保留 8 px 间距，长单词可以换行。在链接上方或下方显示时，卡片按较大一侧的可用高度限制自身，内容过长时可在卡片内滚动。面板尺寸变化会触发重新定位，自定义触发器 `id` 也能保留锚点。

如果浏览器允许用 Tab 进入可滚动的卡片，2 px 的轮廓线会标明焦点。此时可用方向键滚动，按 End 到达卡片底部。组件不会额外添加 Tab 停靠点。可设置 `--dxui-focus` 调整轮廓颜色，也可以将自定义的 `focus-visible:ring-primary` 改为 `focus-visible:outline-primary`。触发链接的样式由应用指定。

在卡片内的链接上按 Escape 关闭卡片，焦点会回到触发器。输入法组词期间或事件已被取消时，Escape 不会关闭卡片。用 Tab 移到卡片外，焦点会留在新目标上。

焦点移到外部控件时只请求关闭一次。将 `dismiss.focus_outside` 设为 `false` 可以保留卡片。外部指针按下由 `outside_pointer` 单独控制。

使用源码复制模式时，请同步更新 `hover_card.rs`、`hover_open.rs` 和 `anchored_overlay.rs` 并重新构建 Tailwind。请检查自定义的 `max-w-*`、`max-h-*`、`wrap-*` 和 `overflow-*` 类。

## 立体外观

使用 0.12 版组件及配套样式表，在外层容器设置 `data-dxui-surface="raised"`，增强面板的边框与阴影。
`HoverCardContent` 与 Dialog 使用相同的圆角和立体阴影。

## 无障碍说明

在项目资料卡示例中，点按 `@dioxus` 访问项目网站，展开**项目简介**可在当前页面阅读卡片里的介绍。原生 `details` 元素也支持键盘操作。两处共用同一段文字，只需启用 `hover-card`。

悬浮卡片是为有视觉的指针和键盘用户提供的补充预览；与 Radix Hover Card 一致，触发器不会建立指向卡片的 ARIA 关联，且内容容器不渲染特定角色（参见 [RFC 0055](../../../../docs/rfcs/0055-open-state-accessibility-audit.md)）。移动端交互不应依赖悬停行为；关键操作请改用点击展开，或优先选用 `Popover` / `Sheet`。相邻卡片间的免延迟切换、触控打开以及非链接类型的触发器均未实现（参见 [RFC 0023](../../../../docs/rfcs/0023-hover-card-hover-and-focus-opening.md)）。
