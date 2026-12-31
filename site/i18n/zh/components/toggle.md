## API 概览

- `Toggle`
- `ToggleSize`
- `ToggleVariant`
- `toggle_class`

## 变更事件

```rust
let mut bold = use_signal(|| false);

rsx! {
  Toggle {
    "aria-label": "Bold",
    pressed: bold(),
    on_pressed_change: move |pressed| bold.set(pressed),
    "B"
  }
}
```

`Toggle` 为受控组件。点击、`Enter` 或 `Space` 会以目标状态 `!pressed` 调用 `on_pressed_change`，再由应用将其回传给 `pressed`。禁用状态下的 `Toggle` 不会触发该回调。其他属性（例如 `aria-label`）会透传至底层按钮元素。

## 无障碍说明

在强制颜色模式下，0.12 版用轮廓线标出键盘焦点，用 `::before` 在已按下的文字或图标下方画一条短线。0.11.0 的这两种提示可能消失。

`Toggle` 渲染带有 `aria-pressed` 的按钮。请将其用于按下状态本身即代表开关状态的二元命令，而不要用于视图之间的导航切换。

按钮写着“加粗”时，可直接用这段文字作为无障碍名称。只显示字母或图标时，像上面的示例一样提供稳定的名称。

在 0.12 版的触控模式下，按钮用 `::after` 保留居中的 44×44px 点击区域。自定义装饰请放在子元素上。使用 0.11.0 时，可以给短标签按钮多留一些宽度，避免圆角缩小点击区域。
