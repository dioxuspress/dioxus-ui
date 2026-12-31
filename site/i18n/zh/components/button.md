## API 概览

- `Button`（`variant`、`size`、`disabled`、`loading`、`class`、`onclick`）
- `ButtonVariant`（`Primary`、`Secondary`、`Destructive`、`Outline`、`Ghost`、`Link`、`Soft`、`Dash`）
- `ButtonSize`（`Xs`、`Sm`、`Md`、`Lg`、`Icon`、`IconSm`、`IconLg`）
- `button_class`
- `DensityProvider`, `use_density`, `UiDensity`

`ButtonVariant::Link` 使用前景色渲染文本并在悬停时显示主色下划线。`ButtonVariant::Soft` 与 `ButtonVariant::Dash` 以 `text-foreground` 搭配浅底或虚线边框（参见 [RFC 0057](../../../../docs/rfcs/0057-theme-presets.md)）。
设置 `loading: true` 会自动禁用按钮、添加 `aria-busy="true"` 并在内容前渲染旋转指示器。

0.12 版的 Primary、Secondary 和 Destructive 悬停时保持不透明。默认外观显示内描边，
立体外观加深阴影。Soft 悬停时主色占比从 10% 增至 12%。自定义 `--dxui-fill`、
`--dxui-tint` 或 `hover:bg-*` 后，请复查文字对比度。已复制源码的项目请更新
`button.rs` 并重新构建 Tailwind。

在 0.11.0 中可以给 Primary 传入 `class: "hover:bg-primary hover:underline"`。
Secondary 和 Destructive 保留下划线，将背景类分别换成 `hover:bg-secondary` 和
`hover:bg-destructive`。Soft 使用 `class: "hover:bg-primary/12"`。

需要多行文案时，给 `Sm` 传入 `class: "h-auto py-1.5 wrap-anywhere"`，
给 `Md` 传入 `class: "h-auto py-2.5 wrap-anywhere"`。按钮随文字增高，
同时保留触控模式的最小高度。可在 [Empty 页面](empty.md) 试用清除和恢复筛选的操作。

带描边的小号按钮可以使用 `h-auto py-[calc(0.375rem-1px)] wrap-anywhere`。
上下内边距各减去 1 像素的边框厚度，默认字号下的单行按钮仍高 32 像素。
浮层触发器可将这些样式传给 `button_class` 的最后一个参数。
参见 [Drawer 示例](drawer.md)和[按钮尺寸测试](../../../../docs/rfcs/0150-button-label-reflow.md#button-height)。

## 事件处理

```rust
rsx! {
  Button { onclick: move |_| save(), "Save" }
  Button { r#type: "button", "aria-label": "Close", onclick: move |_| close(), "×" }
}
```

点击、`Enter` 或 `Space` 会携带鼠标事件调用 `onclick`。其他属性（例如 `type`、`name` 与 `aria-label`）会透传至底层按钮元素。在表单内部，按钮默认保留原生的 `submit` 类型；若不希望触发表单提交，请传入 `r#type: "button"`。

## 触控密度

在 0.12 版中，使用当前令牌样式表并在外层设置 `data-dxui-surface="raised"` 后，
Compact 下的 Md 和 Icon 为 32 像素。Touch 下按钮宽高至少为 48 像素，
让圆角图标按钮也能提供 44 像素的点击区域。Xs 在非 Touch 模式下仍高 28 像素。
移除属性即可恢复原有尺寸。

`Button` 从最近的 `DensityProvider` 获取密度配置（参见 [RFC 0078](../../../../docs/rfcs/0078-touch-density.md)），未包裹时默认为 `Comfortable`。在 `Touch` 密度下，按钮高度至少为 48 CSS 像素、宽度至少为 44 CSS 像素，以满足触控目标尺寸要求；在 `Comfortable` 密度下，高度仅由尺寸决定（例如 `Sm` 为 32 像素）：

```rust
rsx! {
  DensityProvider { density: UiDensity::Touch,
    Button { "Save" }
  }
}
```

以按钮样式呈现的其他元素（例如浮层触发器）可以将相同的密度传入 `button_class(variant, size, use_density(), "")`。所有交互式组件均以同样方式遵循该 `DensityProvider`。

## 无障碍说明

0.12 版使用主题前景色绘制 2 像素的键盘焦点环，与按钮之间留出 2 像素的背景色间隔。
强制颜色模式下改用轮廓线。可设置 `--dxui-focus` 和 `--dxui-offset` 调整颜色与间距。
请在按钮周围留出空间，避免父容器裁切焦点环。使用 0.11.0 时，可在 `class` 中添加
`focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background focus-visible:outline-hidden`。

0.12 版的浮起按钮用 135 毫秒过渡阴影。可用 `--dxui-duration-fast` 和
`--dxui-ease` 调整时长与缓动。在祖先元素设置 `data-dxui-motion="off"`
或开启系统减少动态效果后，过渡和图标旋转都会停止。加载时请保留“正在保存”等文字。

对于不可用的操作请使用 `disabled`。仅包含图标的按钮应由业务应用提供无障碍标签（例如 `aria-label`）。
