## API 概览

- `NativeSelect { size, invalid, disabled, class, on_value_change, children }`
- `NativeSelectSize`（`Sm`、`Md`、`Lg`）
- `NativeSelectGroup { label, class, children }`
- `NativeSelectOption { value, disabled, selected, class, children }`

样式类名辅助函数：

- `native_select_class(invalid, class)`
- `native_select_sized_class(size, invalid, class)`
- `native_select_group_class(class)`
- `native_select_option_class(class)`

## 变更事件

```rust
let mut size = use_signal(|| "md".to_string());

rsx! {
  Label { r#for: "size", "Size" }
  NativeSelect {
    id: "size",
    name: "size",
    on_value_change: move |value| size.set(value),
    NativeSelectOption { value: "sm", selected: size() == "sm", "Small" }
    NativeSelectOption { value: "md", selected: size() == "md", "Medium" }
  }
}
```

选项变更时会携带所选选项的 `value` 调用 `on_value_change`。请将对应选项标记为 `selected` 以保持下拉框处于受控状态。其他属性（例如 `id`、`name`、`required` 与 `aria-describedby`）会透传至底层 `select` 元素。

在示例中选择圣保罗再切换站点语言。分组和城市名称会更新，表单字段 `timezone` 保留示例城市标识 `sao-paulo`。

## 立体外观

使用 0.12 版组件及配套样式表，在外层容器设置 `data-dxui-surface="raised"`。
在 `UiDensity::Compact` 下，中号 NativeSelect 和 Input 均高 32 像素。选项菜单仍由系统绘制。
WebKit 也可能沿用系统圆角。如需精确控制触发器的圆角，请使用 Select。

## 无障碍说明

`NativeSelect` 完整保留了浏览器与操作系统的原生键盘、焦点及表单提交行为。建议尽可能为其配对可见的 `Label`，使用 `invalid` 渲染 `aria-invalid`，并在选项不可用时在下拉框或单个选项上设置 `disabled`。

对于少量选项、简单设置项以及移动端表单，建议优先选用 `NativeSelect` 而非自定义 `Select` 或 `Combobox`；当用户在选择前需要搜索或过滤选项时，则优先选用 `Combobox`。

WebKit 可能会隐藏原生下拉框的阴影。0.12 版在键盘聚焦时立即显示 2 像素的轮廓，默认使用前景色，在强制颜色模式下还会留出间距。设置 `--dxui-focus: var(--ring)` 可沿用原来的颜色。校验失败时，轮廓保持错误色，请同时提供文字提示。

如需自定义颜色，请将 `focus-visible:ring-primary` 改为 `focus-visible:outline-primary` 并重新构建 Tailwind。
