## API 概览

- `RadialProgress`
- `RadialProgressSize`
- `RadialProgressVariant`（`Default`、`Success`、`Warning`、`Destructive`、`Info`）
- `radial_progress_class`
- `radial_progress_indicator_class`

```rust
rsx! {
  RadialProgress { value: 72.0, "aria-label": "Storage used" }
  RadialProgress {
    value: 3.0 / 5.0 * 100.0,
    variant: RadialProgressVariant::Success,
    "aria-label": "Tasks done",
    "3/5"
  }
}
```

`value` 会被限制在 `0` 到 `100` 之间。传入子元素会替换居中的百分比文本。`RadialProgressSize` 支持 `Sm`、`Md`（默认）和 `Lg`。`RadialProgressVariant` 支持 `Default`、`Success`、`Warning`、`Destructive` 和 `Info` 语义圆环色调。

## 尺寸与动效

当前源码中的圆环随容器等比缩小。请使用简短的标签并为它留足空间。如需固定直径，可指定 `size-16`。默认过渡为 300 毫秒。系统开启减少动态效果或祖先元素设置 `data-dxui-motion="off"` 后，进度会立即更新。

在 0.11.0 中可给圆环添加 `class: "max-w-full h-fit aspect-square"`，并允许所在行换行。源码复制项目可更新 `radial_progress.rs` 并重新编译 Tailwind 以获得新的动效设置。

## 无障碍说明

组件渲染为 `role="progressbar"`，并带有 `aria-valuemin="0"`、`aria-valuemax="100"` 以及四舍五入后的 `aria-valuenow`；圆环图形本身标记为 `aria-hidden`。请通过 `aria-label` 或 `aria-labelledby` 为其提供无障碍名称（参见 [RFC 0059](../../../../docs/rfcs/0059-display-components.md)）。
