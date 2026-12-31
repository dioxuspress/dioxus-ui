## API 概览

- `Sheet`
- `SheetTrigger`
- `SheetOverlay`
- `SheetContent`
- `SheetHeader`
- `SheetFooter`
- `SheetTitle`
- `SheetDescription`
- `SheetClose`
- `SheetSide`
- `SheetSize`
- `SheetPrimitiveConfig`
- `SheetDismissBehavior`, `SheetFocusReturn`, `SheetFocusStrategy`,
  `SheetPortalTarget`
- `sheet_overlay_class`
- `sheet_content_class`
- `sheet_content_sized_class`

该模块还重导出了 `DialogPrimitiveConfig`、`DismissBehavior`、`FocusReturn`、`FocusStrategy` 与 `PortalTarget`，方便直接从 `dioxus_shadcn::sheet` 导入使用。

## 行为与交互

在 `Sheet` 根组件上传入 `open` 和 `on_open_change` 来控制开关，或用 `default_open` 设置初始状态。各子组件从根组件读取状态。

0.12 版中，把 `SheetTitle` 和 `SheetClose` 分别放在 `SheetContent` 的开头和末尾，两者会在首行并排显示。紧跟标题的说明可以占满整行。把关闭按钮放在源码末尾，打开表单时就能先聚焦第一个输入框。只有图标的按钮请用 `sr-only` 补上“关闭”文字。

如需行内按钮，可将 `SheetClose` 放入 `SheetFooter` 或自定义页头。显式使用 flex 布局时，按钮也按文档顺序排列。四个方向的面板都能在内容过高时内部滚动。

打开期间，侧边抽屉面板会锁定页面滚动，并为隐藏滚动条后的根元素补充内边距以防止布局抖动；嵌套模态层共享同一把滚动锁，当最后一个模态层关闭时恢复页面滚动（参见 [RFC 0068](../../../../docs/rfcs/0068-modal-scroll-lock.md)）。

- 当启用了 `dismiss.escape_key` 时，在内容区域按下 `Escape` 会请求关闭。
- 当启用了 `dismiss.outside_pointer` 时，点击遮罩层（overlay）会请求关闭。默认值 `DismissBehavior::dialog_default()` 将该项保持关闭。
- `SheetClose` 在未设置 `disabled` 时始终会请求关闭。
- 打开期间若焦点已移入面板，会保留当前位置。否则优先聚焦标记了 `data-dxui-autofocus` 的元素（例如由键盘管理的 `Calendar` 日期格），否则聚焦第一个可聚焦元素，若均不存在则聚焦内容容器本身。
- 打开期间，`Tab` 与 `Shift+Tab` 会在内容区域内部循环移动焦点，并跳过 `tabindex="-1"` 的元素。
- 关闭面板或将内容从组件树中移除时，焦点会恢复到打开前聚焦的元素，除非焦点已经主动移到了内容区域之外的其他控件。

## 立体外观

使用 0.12 版组件及配套样式表，在外层容器设置 `data-dxui-surface="raised"`，增强面板的边框与阴影。
`SheetContent` 保留直角，与屏幕边缘贴合。

0.12 版面板和遮罩默认淡入 200 毫秒、淡出 135 毫秒。关闭时立即释放焦点和滚动锁，退场期间不接收点击。系统减少动态效果设置或祖先元素上的 `data-dxui-motion="off"` 均可关闭过渡。关闭时保留当前的 `side`，避免面板在淡出期间换边。

## 无障碍说明

内容容器使用 `role="dialog"` 与 `aria-modal="true"`，并暴露 `data-side` 和 `data-state` 样式钩子。由应用自行管理 Portal 挂载。

`SheetContent` 会自动从内部的 `SheetTitle` 获取无障碍名称，并从 `SheetDescription` 获取描述：这两个子部件会自动生成唯一 ID，内容容器会将 `aria-labelledby` 和 `aria-describedby` 指向当前已挂载的对应部件。在 `SheetContent` 上显式传入 `aria-label`、`aria-labelledby` 或 `aria-describedby` 会覆盖自动生成的值；因此当不包含标题部件时，请直接传入 `aria-label`（参见 [RFC 0039](../../../../docs/rfcs/0039-dialog-names.md)）。
