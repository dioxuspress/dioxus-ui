## API 概览

- `Popover`
- `PopoverTrigger`
- `PopoverContent`
- `PopoverHeader`
- `PopoverTitle`
- `PopoverDescription`
- `PopoverPrimitiveConfig`
- `PopoverDismissBehavior`, `OverlaySide`, `OverlayAlign`
- `popover_content_class`

## 行为与交互

`Popover` 持有弹出框是否打开的状态，内部各子部件均读取该状态，因此必须放置在 `Popover` 内部（参见 [RFC 0077](../../../../docs/rfcs/0077-component-owned-state.md)）。`PopoverTrigger` 用于切换展开状态并作为内容容器的锚点；它渲染一个无默认样式的 `button`，请通过 `class` 添加样式：

```rust
rsx! {
  Popover {
    PopoverTrigger {
      class: button_class(ButtonVariant::Outline, ButtonSize::Md, use_density(), ""),
      "Share"
    }
    PopoverContent { PopoverTitle { "Share link" } }
  }
}
```

可传入 `open` 与 `on_open_change` 进行受控管理，或传入 `default_open` 默认打开；两种模式下 `on_open_change` 都会接收每一次状态变化。触发器会设置 `aria-expanded` 并将 `aria-controls` 指向内容容器。

- 内容采用固定定位放置在触发器旁的 `side`（默认 `Bottom`）方向，配合 `align`（默认 `Center`）对齐与 `side_offset`（默认 `4`）像素偏移。首选方向空间不足时会自动翻转至对侧，并沿交叉轴偏移以保持距离视口边缘至少 8 像素。打开期间会跟随窗口缩放与滚动更新位置。
- `Escape`、在内容与触发器之外按下指针，以及焦点移出外部时，会根据 `dismiss`（默认 `DismissBehavior::popover_default()`）关闭弹出框。在触发器上按下指针视为内部交互，因此点击触发器可持续正常切换开关。
- 打开时焦点保持原位。按 Tab 可进入弹出框编辑字段。

## 何时生效

栏宽示例会立即应用有效输入。输入 45，再清空输入框并按 Escape，栏宽仍为 45%。

筛选示例会暂存面板内的修改。勾选“已暂停”后按 Escape 可放弃修改。
如果只想看已暂停的活动，先点“重置”，再勾选“已暂停”并点击“应用”。
不勾选任何状态直接应用即可查看全部活动。

## 0.12 版

使用当前组件和样式表时，长单词可以换行，内容超出视口时可在面板内滚动。
面板大小变化时会重新定位。可通过 `class` 覆盖宽度、最大高度或溢出处理。
可指定触发器的 `id`。如果还为 `PopoverContent` 指定了 `id`，请将同一个值传给
触发器的 `aria-controls`。源码安装需同步 `popover.rs`、`overlay_root.rs` 和
`anchored_overlay.rs`，再重新构建 Tailwind。

在面板内按 Escape 或完成操作并关闭时，焦点回到触发器。点击面板外部或将焦点
移到其他控件时，焦点保留在新位置。使用 `anchor_rect` 指定虚拟矩形
`(左边距, 上边距, 宽度, 高度)` 时没有可聚焦的锚点。受控模式下，
只有面板真正关闭时才会恢复焦点。

Web 渲染器由 `npm run verify:runtime-interactions` 覆盖测试，Desktop 渲染器由 `npm run verify:desktop-interactions` 覆盖，iOS 模拟器由 `npm run verify:mobile-interactions` 覆盖，Android 模拟器由 `npm run verify:android-interactions` 覆盖。

## 立体外观

使用 0.12 版组件及配套样式表，在外层容器设置 `data-dxui-surface="raised"`，增强面板的边框与阴影。
`PopoverContent` 与 Dialog 使用相同的圆角和立体阴影。

## 无障碍说明

请将弹出框用于补充性的可交互内容。请合理配置关闭行为，确保键盘与指针用户都能以符合预期的方式关闭浮层。

`PopoverContent` 会自动从内部的 `PopoverTitle` 获取无障碍名称，并从 `PopoverDescription` 获取描述：这两个子部件会自动生成唯一 ID，内容容器会将 `aria-labelledby` 和 `aria-describedby` 指向当前已挂载的对应部件。在 `PopoverContent` 上显式传入 `aria-label`、`aria-labelledby` 或 `aria-describedby` 会覆盖自动生成的值；因此当不包含标题部件时，请直接传入 `aria-label`（参见 [RFC 0039](../../../../docs/rfcs/0039-dialog-names.md)）。
