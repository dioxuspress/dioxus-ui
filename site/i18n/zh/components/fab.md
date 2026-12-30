## API 概览

- `Fab`
- `FabAction`
- `fab_class`
- `fab_action_class`

```rust
rsx! {
  // A plain button.
  Fab { "aria-label": "Compose", icon: rsx! { PlusIcon {} }, onclick: move |_| compose() }

  // A speed dial.
  Fab {
    "aria-label": "Create",
    icon: rsx! { PlusIcon {} },
    FabAction { label: "Photo", onclick: move |_| take_photo(), CameraIcon {} }
    FabAction { label: "Note", onclick: move |_| new_note(), NoteIcon {} }
  }
}
```

按钮默认固定在屏幕底部的内联末端（inline-end）角落、主屏幕指示条上方；传入 `fixed: false` 可使其保留在常规文档流中。不包含子元素时，它表现为普通按钮并直接执行 `onclick`。包含 `FabAction` 子元素时，它会作为快捷拨号菜单（speed dial）自行管理展开状态（参见 [RFC 0077](../../../../docs/rfcs/0077-component-owned-state.md)）：按下主按钮会切换展开与收起，展开时操作项垂直堆叠在主按钮上方，按下某个操作项会执行其 `onclick` 并收起菜单。可传入 `open` 和 `on_open_change` 进行受控管理，或传入 `default_open` 使其初始展开；每次状态变化都会通知 `on_open_change`。`icon` 用于指定主按钮的内容。

## 无障碍说明

用 `aria-label` 为主按钮命名，并为装饰图标设置 `aria-hidden="true"`。主按钮会设置 `aria-expanded` 和 `aria-controls`。按回车或空格展开菜单，再按 Tab 按源码顺序访问操作项。每个操作项以可见的 `label` 作为无障碍名称。按 Escape 收起菜单，收起后操作项会退出 Tab 顺序。

在开发版中，如果收起时焦点仍在操作项上，焦点会回到主按钮。操作项也可以主动把焦点移到笔记编辑框等其他控件。受控菜单若保持展开，焦点仍在原操作项上。0.11.0 版按 Escape 可以返回主按钮，选中操作项后焦点则可能落到页面正文。
