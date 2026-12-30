## API 概览

- `Dock`
- `DockItem`
- `DockLabel`
- `dock_class`
- `dock_item_class`
- `dock_label_class`

```rust
rsx! {
  Dock { "aria-label": "Main",
    DockItem { href: "/", active: true, HomeIcon {}, DockLabel { "Home" } }
    DockItem { href: "/search", SearchIcon {}, DockLabel { "Search" } }
    DockItem { href: "/profile", UserIcon {}, DockLabel { "Profile" } }
  }
}
```

`Dock` 默认固定在视口底部。请在页面内容下方预留
`calc(4rem + env(safe-area-inset-bottom))`。当前源码把安全区加到
导航栏高度上，避免系统手势条挤压图标。使用 0.11.0 时，可给 `Dock`
传入 `class: "h-[calc(4rem_+_env(safe-area-inset-bottom))]"` 获得相同高度。
设置 `fixed: false` 可让导航栏留在普通文档流中。

`DockItem` 有 `href` 时渲染链接，省略时渲染按钮。`active` 用图标上方的短条
标记当前页。按 Tab 键只移动内侧焦点框，当前页保持不变。搭配路由器时，
可给 `Link` 添加 `dock_item_class(active, "")` 返回的样式，并给当前链接设置
`aria-current="page"`。

在窄面板中可用 `fixed: false`，并给面板加上 `@container`。
手机示例给 Dock 设置 `grid h-auto grid-cols-2 @[12em]:grid-cols-4`，
给每项设置 `min-h-16`。面板宽度达到 12 em 时四项并排，放大文字后
空间不足就排成两行。选择断点时请用最长的译文确认标签都能读全。

## 无障碍说明

`Dock` 是一个 `nav` 导航地标（landmark），请通过 `aria-label` 为其命名。当前激活项会设置 `aria-current="page"`，且每一项的 `DockLabel` 为其提供可见名称——即便图标含义已足够常见，也建议保留可见标签（参见 [RFC 0061](../../../../docs/rfcs/0061-mobile-navigation.md)）。
