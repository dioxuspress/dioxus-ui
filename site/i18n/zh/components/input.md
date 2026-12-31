## API 概览

- `Input`（`value`、`placeholder`、`size`、`variant`、`disabled`、`invalid`、`class`、`on_value_change`）
- `InputSize`（`Sm`、`Md`、`Lg`）
- `InputVariant`（`Default`、`Ghost`、`Soft`）
- `input_class`
- `input_styled_class`

## 触控密度

0.12 版配合当前令牌样式表使用时，在外层设置 `data-dxui-surface="raised"`，
并将 `DensityProvider` 设为 `UiDensity::Compact`，即可让 Md 输入框降至 32 像素高。
省略尺寸时同样生效。Sm、Lg 仍为 32、48 像素。单独调用类名函数不会读取密度上下文。

## 变更事件

```rust
let mut notes = use_signal(String::new);

rsx! {
  Label { r#for: "notes", "Notes" }
  Input {
    id: "notes",
    value: notes(),
    on_value_change: move |value| notes.set(value),
  }
}
```

`Input` 为受控组件。每次触发 `input` 事件时都会携带最新文本调用 `on_value_change`，再由应用将其回传给 `value`。其他属性（例如 `id`、`name`、`type`、`autocomplete` 与 `aria-describedby`）会透传至底层 `input` 元素。

## 实时邮箱校验示例

Web 示例使用 `type="email"`，并通过 `pattern` 要求域名包含点号。每次编辑后，
示例读取输入框的 `validity.valid`，同步更新提示和 `aria-invalid`。允许留空。
格式校验无法判断邮箱能否收信或归谁所有。

这条示例的 Web 安装清单单独声明了 `web-sys` 和 `wasm-bindgen`，用于读取浏览器事件。
单独使用 `Input` 时无需添加这两项。无法读取浏览器事件时，编辑后仅显示填写说明。

## 无障碍说明

请将输入框与 `Label` 搭配使用，并在字段校验未通过时设置 `invalid`；该属性会同时渲染 `aria-invalid` 和警示色边框。

系统开启“减少动态效果”或祖先元素设置 `data-dxui-motion="off"` 时，`Input` 的颜色变化会立即生效。

0.12 版的 2 像素焦点环默认使用 `--foreground`。要沿用自定义主题的焦点色，
可在字段上设置 `--dxui-focus: var(--ring)`。校验失败时焦点环保留错误色。
强制颜色模式由系统绘制轮廓，请同时提供文字错误提示。

0.11.0 使用 `--ring`。首个示例附带局部样式，增强焦点环对比度，并在强制颜色模式下显示轮廓。
