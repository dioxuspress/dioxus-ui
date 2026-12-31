## API 概览

- `NumberInput`
- `NumberInputSize`
- `number_input_class`
- `number_input_sized_class`

```rust
let mut quantity = use_signal(|| 1.0);

rsx! {
  NumberInput {
    "aria-label": "数量",
    size: NumberInputSize::Sm,
    decrement_label: "减少数量",
    increment_label: "增加数量",
    min: 1.0,
    max: 99.0,
    value: quantity(),
    on_value_change: move |value| quantity.set(value),
  }
}
```

用 `value` 传入当前值，用 `step` 设置步长（默认为 1）。两者都是 `f64`。`min` 和 `max` 分别设置可选的上下界。`size` 支持 `NumberInputSize::Xs`（28 px）、`NumberInputSize::Sm`（32 px）和默认的 `NumberInputSize::Md`（40 px）。

输入框保留正在编辑的文本，如 `-` 或 `1.`。每次能解析出完整数值时，组件调用 `on_value_change`。点击加减按钮、使用步进或边界快捷键、按回车或离开输入框时，组件会按步长的小数位数四舍五入，将结果限制在上下界内，再调用 `on_value_commit`。到达边界时，对应按钮会禁用。

用 `decrement_label` 和 `increment_label` 分别为减号和加号按钮命名，默认值为 “Decrease” 和 “Increase”。同一页面有多个数字输入框时，建议在按钮名称中带上字段名。`id`、`name` 等其他属性会透传给输入框。

## 无障碍说明

在“数量”中输入 9，点击加号。达到上限 10 时，加号禁用，焦点仍在输入框内。按 ↓ 可回到 9，按 Tab 可跳到“单件重量”。编辑中点击一次加减按钮只提交一次。离开字段时仍会触发失焦提交。直接使用加减按钮时，输入框不会主动获取焦点。

强制颜色模式下，焦点轮廓围住整行。普通模式的焦点环优先使用 `--dxui-focus`，未设置时使用 `--foreground`。无效字段保留错误色。输入行和按钮都遵循系统的减少动态效果设置和 `data-dxui-motion="off"`。这些改动和触控模式下默认圆角的 4 px 上限将在 0.11.0 之后提供。

在 `UiDensity::Touch` 下，所有尺寸的输入行高度至少为 48 px。加减按钮和数字输入框各自保留至少 44 px 的触控区域。在满足这个下限的前提下，两个按钮各占用最多四分之一的行内宽度。输入法选词期间，方向键和回车键交给输入法处理。使用源码副本时请同步更新 `number_input.rs` 和 `density.rs`，再重新构建 Tailwind。

底层输入框是一个带有 `role="spinbutton"`、`inputmode="decimal"` 以及 `aria-valuenow`、`aria-valuemin` 和 `aria-valuemax` 的文本字段。`ArrowUp` 和 `ArrowDown` 按步长增减，`Home` 和 `End` 直接跳转到最小或最大边界。由于方向键已提供相同操作，两侧按钮设置了 `tabindex="-1"`，但仍保留无障碍名称以供触屏屏幕阅读器使用。组件刻意未使用原生的 `type="number"` 输入框，因为原生数字输入框在文本尚未输入完整时会返回空值（参见 [RFC 0060](../../../../docs/rfcs/0060-input-components.md)）。
