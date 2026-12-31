## API 概览

- `Megamenu`
- `MegamenuTrigger`
- `MegamenuContent`
- `MegamenuColumn`
- `MegamenuHeading`
- `MegamenuLink`
- `megamenu_class`、`megamenu_trigger_class`、`megamenu_content_class`
- `megamenu_column_class`、`megamenu_heading_class`、`megamenu_link_class`

```rust
rsx! {
  Megamenu { class: "max-w-sm",
    MegamenuTrigger { "组件分类" }
    MegamenuContent {
      MegamenuColumn {
        MegamenuHeading { "布局" }
        MegamenuLink { href: "/components/navbar".to_string(), "Navbar" }
      }
    }
  }
}
```

## 无障碍说明

每个根组件放一个触发按钮和一个面板。按 Enter 或空格切换
`aria-expanded`，用 Tab 和 Shift+Tab 在普通链接间移动。
`MegamenuLink` 通过 `safe_href` 过滤危险协议。

在当前源码中，按 Escape 会关闭面板并将焦点移回按钮。展开时，
按钮通过 `aria-controls` 指向面板。自定义面板 ID 时，请同时设置
按钮的 `aria-controls` 和面板的 `id`。已发布的 0.11.0 使用
`aria-haspopup`，关闭后不会主动恢复焦点。

## 布局

当前源码中的根组件占满可用宽度，上限为 36 rem。在工具栏中请为根组件
分配面板展开所需的空间，宽度不足时各栏会自动换行。给
`MegamenuContent` 设置 `class: "relative top-auto"` 可让后续内容
随面板下移。复制源码的项目请用配套 CLI 更新模块并重新构建 Tailwind。
