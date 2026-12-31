## API 概览

- `Countdown`
- `CountdownParts`
- `countdown_parts`
- `countdown_class`

```rust
rsx! {
  Countdown { remaining: remaining(), "aria-label": "距活动结束" }
}
```

`remaining` 以秒为单位；达到一天及以上时会显示天数。时钟由应用自身维护并每秒传入新值（例如通过 `use_future` 循环驱动），因为 Dioxus 在不引入平台相关 crate 的情况下没有跨所有渲染器通用的定时器。`countdown_parts` 可将秒数拆分为天、时、分、秒，便于应用按自身语言定制带单位标签的布局。

促销示例在 Web 端用 `gloo-timers` 的 `futures` 特性驱动倒计时。离开页面时会取消等待中的计时器。
其他平台显示初始值，由应用提供时钟。真实促销活动应在后台标签页恢复后按截止时间重新计算剩余秒数。

在从右到左排版的页面中，可传入 `dir: "ltr"` 保持时间顺序。0.12 版默认按这个顺序显示，显式传入的 `dir` 优先。更新源码时，请一并引入配套 CLI 提供的 `default_attribute` 模块。

## 无障碍说明

Countdown 使用 `role="timer"`，该角色不属于实时播报区域（live region），因此屏幕阅读器不会每秒重复播报；用户仅在焦点到达该组件时听到当前剩余时间。请使用 `aria-label` 为其提供无障碍名称（参见 [RFC 0059](../../../../docs/rfcs/0059-display-components.md)）。
