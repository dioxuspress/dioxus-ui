## API 概览

- `Navbar`
- `NavbarStart`
- `NavbarCenter`
- `NavbarEnd`
- `navbar_class`
- `navbar_start_class`
- `navbar_center_class`
- `navbar_end_class`

```rust
rsx! {
  Navbar {
    NavbarStart { span { class: "font-semibold", "DioxusPress" } }
    NavbarCenter {
      nav { "aria-label": "指南", class: "flex max-w-full flex-wrap gap-3",
        a { href: "/docs/getting-started", "安装" }
        a { href: "/docs/theming", "主题" }
      }
    }
    NavbarEnd { a { href: "/blocks", "区块" } }
  }
}
```

## 窄容器布局

当前源码中的插槽按文档顺序换行。两侧内容能放进等宽区域时，中间插槽保持居中。
示例里的 `nav` 等嵌套容器也要自行开启换行。弹性输入框可加 `min-w-0`。
仅在内容放得下时，才给对应行或插槽设置 `flex-nowrap`。

使用 0.11.0 时，给 `Navbar` 加上 `flex-wrap py-2 wrap-break-word`，
再给各插槽加上 `max-w-full flex-wrap`。输入框和按钮的用法见页面示例。
已复制源码的项目可更新 `navbar.rs` 并重新构建 Tailwind。

## 无障碍说明

`Navbar` 渲染 `<header>`。用 `nav` 将主要链接编组，并为不同导航区域提供可区分的无障碍名称。
