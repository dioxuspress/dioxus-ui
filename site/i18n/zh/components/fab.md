## API 概览

- `Fab`
- `FabAction`
- `fab_class`
- `fab_action_class`

```rust
let mut result = use_signal(|| "尚未创建");

rsx! {
  p { role: "status", "{result}" }
  Fab {
    fixed: false,
    "aria-label": "新建",
    icon: rsx! { span { aria_hidden: "true", "+" } },
    FabAction {
      label: "照片",
      onclick: move |_| result.set("已创建照片"),
      "图"
    }
    FabAction {
      label: "笔记",
      onclick: move |_| result.set("已创建笔记"),
      "记"
    }
  }
}
```

默认情况下，主按钮固定在屏幕底部，在从左到右的布局中靠右，在从右到左的布局中靠左。示例传入 `fixed: false`，让按钮留在文档流里。`icon` 是主按钮的内容。

只需要一个操作时，省略子元素，直接在 `Fab` 上设置 `onclick`。添加 `FabAction` 后，主按钮会展开或收起上方的操作列表。选中一项会先执行该项的 `onclick`，再请求收起列表。

菜单默认收起。用 `default_open` 设置初始状态，或用 `open` 和 `on_open_change` 控制展开状态。两种方式都会触发 `on_open_change`。详见 [RFC 0077](../../../../docs/rfcs/0077-component-owned-state.md)。

## 无障碍说明

用 `aria-label` 为主按钮命名，并为装饰图标设置 `aria-hidden="true"`。主按钮会设置 `aria-expanded` 和 `aria-controls`。按回车或空格展开菜单，再按 Tab 按源码顺序访问操作项。每个操作项以可见的 `label` 作为无障碍名称。按 Escape 收起菜单，收起后操作项会退出 Tab 顺序。

在 0.12 版中，如果收起时焦点仍在操作项上，焦点会回到主按钮。操作项也可以主动把焦点移到笔记编辑框等其他控件。受控菜单若保持展开，焦点仍在原操作项上。0.11.0 版按 Escape 可以返回主按钮，选中操作项后焦点则可能落到页面正文。为兼容该版本，上方交互示例会在选中操作项后主动聚焦主按钮。
