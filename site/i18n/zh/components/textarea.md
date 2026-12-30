## API 概览

- `Textarea`
- `TextareaSize`（`Sm`、`Md`、`Lg`）
- `TextareaVariant`（`Default`、`Ghost`、`Soft`）
- `textarea_class`
- `textarea_styled_class`

## 变更事件

```rust
let mut notes = use_signal(String::new);

rsx! {
  Label { r#for: "notes", "Notes" }
  Textarea {
    id: "notes",
    value: notes(),
    on_value_change: move |value| notes.set(value),
  }
}
```

`Textarea` 是受控组件。每次触发 `input` 事件时，都会以最新文本调用 `on_value_change`，由应用将其回传给 `value`。其他属性（如 `id`、`name`、`rows` 和 `aria-describedby`）会透传至底层 `textarea` 元素。

计数器和反馈表单都用 `chars().count()` 计数。每个 Unicode 标量值计为一个字符，
组合附加符号也会单独计数。反馈表单去掉首尾空白后检查是否达到 12 个字符。
提交结果只在本地显示，不会发送到服务器。

## 立体外观

使用开发版组件及配套样式表，在外层容器设置 `data-dxui-surface="raised"`。
Textarea 的圆角、边框和焦点色与 Input 一致，校验失败时仍显示错误色。
无论外观和密度如何，Sm、Md、Lg 的最小高度分别为 64、96 和 128 像素。
如需恢复之前触控模式的 44 像素最小高度，设置 `class: "min-h-11"`。

## 无障碍说明

请将 `Textarea` 与 `Label` 搭配使用，并在字段校验不通过时设置 `invalid`；该属性会同时渲染 `aria-invalid` 与警示色边框。

键盘聚焦时，`Textarea` 显示主题焦点环。开启强制颜色模式后，会显示系统配色的轮廓。校验失败时请同时提供错误提示，方便用户在边框颜色改变后仍能识别问题。
