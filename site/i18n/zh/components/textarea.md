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

## 立体外观

使用开发版组件及配套样式表，在外层容器设置 `data-dxui-surface="raised"`。
Textarea 的圆角、边框和焦点色与 Input 一致。紧凑模式保留多行编辑空间，校验失败时仍显示错误色。

## 无障碍说明

请将 `Textarea` 与 `Label` 搭配使用，并在字段校验不通过时设置 `invalid`；该属性会同时渲染 `aria-invalid` 与警示色边框。
