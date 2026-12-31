## API 概览

- `Swap`
- `SwapEffect`
- `swap_class`
- `swap_layer_class`

```rust
let mut open = use_signal(|| false);

rsx! {
  Swap {
    "aria-label": "Menu",
    effect: SwapEffect::Rotate,
    active: open(),
    on_active_change: move |active| open.set(active),
    on: rsx! { CloseIcon {} },
    off: rsx! { MenuIcon {} },
  }
}
```

处于 `active` 状态时显示 `on`，否则显示 `off`。按下按钮会携带新状态调用 `on_active_change`。`SwapEffect` 支持 `Fade`（默认）、`Rotate` 或 `Flip`。可通过 `class` 自定义按钮的尺寸与样式。

## 无障碍说明

0.12 版支持在祖先元素设置 `data-dxui-motion="off"`，三种效果都会立即切换图层。

`Swap` 用原生按钮的 `aria-pressed` 表示开关状态，隐藏层带有 `aria-hidden`。可用 `aria-label` 给按钮一个固定名称，例如“声音”，让辅助技术通过按下状态区分开关。开启 `prefers-reduced-motion` 时会停用过渡动画（参见 [RFC 0060](../../../../docs/rfcs/0060-input-components.md)）。

0.12 版的圆角按钮在触控模式下保留方形点击区域，在强制颜色模式下显示键盘焦点轮廓。长标签可换行，建议用最小高度给两个图层留出空间。
