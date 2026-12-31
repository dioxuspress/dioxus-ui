## API 概览

- `Spinner`
- `SpinnerSize`
- `spinner_class`

使用默认间距时，`Sm`、`Md`、`Lg` 的直径分别为 1、1.25 和 1.5 rem。

```rust
rsx! {
  span { class: "inline-flex items-center gap-2 motion-reduce:**:animate-none in-[[data-dxui-motion=off]]:**:animate-none",
    Spinner { label: "保存中" }
    span { aria_hidden: "true", "保存中" }
  }
}
```

## 无障碍说明

Spinner 带有 `role="status"` 和无障碍标签，默认名称为英文 `Loading`。请按页面语言传入具体的任务名称。
上例让辅助技术跳过与标签重复的可见文字。使用 0.11.0 时，请保留外层的两个动效类。
0.12 版已内置对系统减少动态效果设置和 `data-dxui-motion="off"` 的支持。
