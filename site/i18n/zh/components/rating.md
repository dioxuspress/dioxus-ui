## API 概览

- `Rating`
- `RatingSize`（`Sm`、`Md`、`Lg`）
- `rating_class`
- `rating_star_class`

```rust
let mut rating = use_signal(|| 0_u8);

rsx! {
  Rating {
    lang: "zh",
    "aria-label": "商品评分",
    value: rating(),
    on_value_change: move |value| rating.set(value),
  }
  Rating { lang: "zh", value: 4, size: RatingSize::Sm, read_only: true }
}
```

`value` 的取值范围为 `0`（未评分）到 `max`（默认为 `5`）；小于等于该值的星标会以警告色填充。评分变更时会以选中的星级调用 `on_value_change`。`size` 支持 `Sm`、`Md`（默认）与 `Lg`；设置 `read_only: true` 可渲染无交互的满对比度静态评分（`role="img"`）。`name` 用于设置单选组的表单字段名；未提供时，每个 `Rating` 会自动获得一个唯一名称。`disabled` 会禁用所有星标。

## 无障碍说明

`Rating` 使用原生单选框组成 `role="radiogroup"`。按 `Tab` 聚焦，用方向键切换星级，评分可随表单提交。每颗星默认命名为 `"{n} of {max}"`。请用 `aria-label` 或 `aria-labelledby` 为整组评分命名。

0.12 版用实心星和空心星区分评分，只读评分也保留这两种形状。实心星取色自 `--warning`，在浅色背景下降低亮度。强制配色下，两种星形都使用系统文字色。焦点轮廓画在星标外层，默认使用 `--foreground`，可用 `--dxui-focus` 覆盖。使用 0.11.0 时，请一并复制示例中的 `focus` 和 `stars` 样式。详见 [RFC 0193](../../../../docs/rfcs/0193-rating-contrast.md)。

0.12 版支持在 `Rating` 上设置 `lang: "zh"`，让每颗星和只读评分使用“4 分，共 5 分”这样的中文名称。只读评分优先采用你指定的 `aria-label` 或 `aria-labelledby`。服务端和客户端渲染都读取组件自身的 `lang`。

空间不足时星标自动换行，触控模式为每颗星单独留出点击区域。宽度足够时可用 `class: "flex-nowrap"` 保持单行。复制源码的项目请更新 `rating.rs` 并重新构建 Tailwind。已发布的 0.11.0 仍使用英文星标名称。该版本可添加 `flex-wrap`，并在触控模式下加上 `[&_label]:after:hidden [&_input]:min-h-11 [&_input]:min-w-11 [&_input]:[mask-size:1.5rem]`，适用于中号星标。小号和大号请将 `1.5rem` 分别改为 `1rem` 和 `2rem`。
