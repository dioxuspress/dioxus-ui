## API 概览

- `ContextMenu`
- `ContextMenuTrigger`
- `ContextMenuContent`
- `ContextMenuGroup`
- `ContextMenuLabel`
- `ContextMenuItem`
- `ContextMenuCheckboxItem`
- `ContextMenuRadioGroup`
- `ContextMenuRadioItem`
- `ContextMenuSeparator`
- `ContextMenuShortcut`
- `ContextMenuSub`, `ContextMenuSubTrigger`, `ContextMenuSubContent`
- `ContextMenuPrimitiveConfig`
- `ContextMenuDismissBehavior`, `ContextMenuSide`, `ContextMenuAlign`
- `context_menu_content_class`
- `context_menu_item_class`
- `context_menu_checkbox_item_class`
- `context_menu_radio_item_class`
- `context_menu_sub_trigger_class`

该模块还重导出了 `DropdownPrimitiveConfig`，方便直接从 `dioxus_shadcn::context_menu` 导入使用。

## 行为与交互

右键点击文件或风景画，也可以点按右侧的菜单按钮，或聚焦按钮后按 Enter 或空格。
焦点在文件按钮上时，按 S 切换星标。示例只允许创建一份副本，删除副本会保留原件。
在画布的「光线」子菜单中选择「暮色」，再切换缩放比例。切换语言会保留这些操作。
两个示例都不会访问你的文件。

示例通过 `open` 和 `anchor_point` 在按钮旁打开菜单。`side_offset` 取按钮高度的一半再加 12 像素，
让菜单向上或向下展开时都留出按钮的位置。在 `on_open_change` 中清空
指定坐标，下一次右键或 Shift+F10 就能使用自己的位置。展开时按钮会让指针事件落到
外层触发区，这样再点一次就能关闭菜单。

在 0.12 版中，菜单打开后再次右键点击同一文件，面板会直接移到新位置。
即使外层的标签页面板可以获得焦点，菜单也会保持打开。更新坐标时会同时
更新 `side_offset`。更新源码副本时请一并刷新 `context_menu.rs` 和 `anchored_overlay.rs`。

0.12 版的菜单和子菜单默认在视口四边各保留 8 像素。长标签会换行。
用方向键、Home 或 End 移动焦点时，菜单会滚动到对应项。自定义尺寸或溢出样式会影响这一行为。
从右向左排版时，标记在右，快捷键在左。更新源码副本后请检查 `pl-8` 和 `ml-auto` 的覆盖样式。

`ContextMenu` 持有上下文菜单是否打开的状态，内部各子部件均读取该状态，因此必须放置在 `ContextMenu` 内部（参见 [RFC 0077](../../../../docs/rfcs/0077-component-owned-state.md)）。`ContextMenuTrigger` 是触发打开菜单的区域：在区域内单击右键会在指针位置打开菜单；当区域内的可聚焦元素获得焦点时，按下 `Shift+F10` 或 `ContextMenu` 键会在该元素位置打开菜单。可传入 `open` 与 `on_open_change` 进行受控管理，或传入 `default_open` 默认打开。`ContextMenuRadioGroup` 通过 `value`、`default_value` 与 `on_value_change` 管理单选值，其子项接收 `value`；复选菜单项接收 `checked`，由应用在 `onclick` 中翻转状态。选中的复选菜单项会在行首内缩区显示勾选图标，选中的单选菜单项则显示圆点：

```rust
rsx! {
  ContextMenu {
    ContextMenuTrigger {
      textarea { "aria-label": "笔记", placeholder: "写一条笔记" }
    }
    ContextMenuContent {
      ContextMenuItem { onclick: move |_| copy_note(), "复制笔记" }
    }
  }
}
```

- 菜单左上角对齐在指针位置弹出（`side` 为 `Bottom`、`align` 为 `Start`、`side_offset` 为 `0`），并自动翻转与偏移以保持距离视口边缘至少 8 像素。
- `Shift+F10` 在当前聚焦元素的中心派发 `contextmenu` 事件。0.12 版在输入法组字期间会忽略该快捷键，包括键码 229。`ContextMenu` 键使用浏览器原生事件。触发区域默认不参与 Tab 导航，请在内部放置可聚焦元素。
- 打开菜单时会自动聚焦第一个可用项。`ArrowDown` 与 `ArrowUp` 移动焦点并在首尾循环（跳过禁用项）；`Home` 与 `End` 跳转到首项与末项；输入字符前缀会聚焦下一个匹配项。
- 在可用菜单项（包括复选和单选菜单项）上按下 `Enter`、`Space` 或点击时，会调用该项的 `onclick` 并随后关闭菜单。禁用项不会调用 `onclick`。
- `Escape`、外部指针按下及焦点移出外部会根据 `dismiss`（默认 `DismissBehavior::popover_default()`）关闭菜单。关闭时焦点会恢复到打开前聚焦的元素，除非焦点已移至其他控件。

目前仅 Web 渲染器由 `npm run verify:runtime-interactions` 覆盖测试。

### 子菜单

`ContextMenuSub` 承载嵌套子菜单（[RFC 0067](../../../../docs/rfcs/0067-menu-submenus.md)）并持有其展开状态；可传入 `open` 与 `on_open_change` 进行受控管理：

```rust
rsx! {
  ContextMenuSub {
    ContextMenuSubTrigger { "Share" }
    ContextMenuSubContent {
      ContextMenuItem { onclick: move |_| copy_link(), "Copy link" }
    }
  }
}
```

- 在子菜单触发项上按下 `ArrowRight`（RTL 布局下为 `ArrowLeft`）、`Enter`、`Space` 或点击，会打开子菜单并聚焦其第一项；指针悬停在触发项上也会打开子菜单，但不会移动焦点。
- 在子菜单内按下 `ArrowLeft`（RTL 布局下为 `ArrowRight`）或 `Escape` 会关闭当前层级，并将焦点返回给该子菜单的触发项。
- 选中子菜单内的任意项会关闭所有层级的菜单。高亮外层菜单的其他项或关闭外层菜单时，子菜单也会随之关闭。
- 子菜单在触发项的行内末尾弹出，空间不足时自动翻转。当指针斜向划过同级兄弟菜单项时会立即关闭子菜单（未设置指针宽限过渡区）。

## 立体外观

使用 0.12 版组件及配套样式表，在外层容器设置 `data-dxui-surface="raised"`，增强面板的边框与阴影。
`ContextMenuContent` 使用控件圆角。

## 无障碍说明

内容容器使用 `role="menu"`。菜单项分别使用 `menuitem`、`menuitemcheckbox` 或 `menuitemradio` 角色，且菜单会在各项之间直接移动 DOM 焦点。子菜单触发项使用 `aria-haspopup="menu"`、`aria-expanded` 与 `aria-controls`，且每个子菜单位于 `group` 中并从其触发项继承无障碍名称。
