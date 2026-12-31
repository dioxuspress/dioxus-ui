## API 概览

- `Loading`
- `LoadingVariant`（`Spinner`、`Dots`、`Ring`、`Ball`、`Bars`、`Infinity`）
- `LoadingSize`（`Xs`、`Sm`、`Md`、`Lg`、`Xl`）
- `loading_class`

```rust
rsx! {
  span { class: "inline-flex items-center gap-2 motion-reduce:**:animate-none in-[[data-dxui-motion=off]]:**:animate-none",
    Loading { variant: LoadingVariant::Dots, size: LoadingSize::Lg, label: "正在保存" }
    span { aria_hidden: "true", "正在保存" }
  }
}
```

## 无障碍说明

使用 0.11.0 时，请保留外层的两个动效类。0.12 版的六种样式、Spinner、Skeleton 和 Sonner 加载圆点都遵循系统减少动态效果设置。
也可在祖先元素设置 `data-dxui-motion="off"`。静止时仍可读取状态标签，建议在指示器
旁保留“正在保存”等可见文字。

`Loading` 容器带有 `role="status"` 与 `aria-label`（默认为 `"Loading"`），内部动画装饰节点均标记为 `aria-hidden="true"`。
