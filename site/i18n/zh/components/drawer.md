## API 概览

- `Drawer`
- `DrawerTrigger`
- `DrawerOverlay`
- `DrawerContent`
- `DrawerHeader`
- `DrawerFooter`
- `DrawerTitle`
- `DrawerDescription`
- `DrawerClose`
- `DrawerPrimitiveConfig`
- `drawer_overlay_class`
- `drawer_content_class`

该模块还重导出了 `DialogPrimitiveConfig`，方便直接从 `dioxus_shadcn::drawer` 导入使用。

## 行为与交互

在 `Drawer` 根组件上传入 `open` 和 `on_open_change` 来控制开关，或用 `default_open` 设置初始状态。各子组件从根组件读取状态。

在 0.12 版中，将 `DrawerClose` 放进 `DrawerFooter`，即可让“取消”与其他操作一起排列。若希望关闭按钮位于顶角，将 `DrawerTitle` 和 `DrawerClose` 分别作为 `DrawerContent` 的第一个和最后一个直接子元素。它们共用首行，下方的描述占满整行。纯图标按钮需加上带 `sr-only` 的文字标签。

抽屉最高占动态视口高度的 85%，内容过长时可在面板内滚动。Touch 密度下关闭按钮的默认点击区域至少为 44 × 44 CSS 像素。更新源码副本时，请引入 `density` 模块，更新 `drawer.rs` 并重新构建 Tailwind。

使用 0.11.0 时，请保留示例中的滚动和焦点样式，以及“取消”按钮上的 `static opacity-100`，让它留在页脚。

打开期间，抽屉会锁定页面滚动，并为隐藏滚动条后的根元素补充内边距以防止布局抖动；嵌套模态层共享同一把滚动锁，当最后一个模态层关闭时恢复页面滚动（参见 [RFC 0068](../../../../docs/rfcs/0068-modal-scroll-lock.md)）。

- 当启用了 `dismiss.escape_key` 时，在内容区域按下 `Escape` 会请求关闭。
- 当启用了 `dismiss.outside_pointer` 时，点击遮罩层（overlay）会请求关闭。默认值 `DismissBehavior::dialog_default()` 将该项保持关闭。
- `DrawerClose` 在未禁用时请求关闭。
- 打开期间若焦点已移入面板，会保留当前位置。否则优先聚焦标记了 `data-dxui-autofocus` 的元素（例如由键盘管理的 `Calendar` 日期格），否则聚焦第一个可聚焦元素，若均不存在则聚焦内容容器本身。
- 打开期间，`Tab` 与 `Shift+Tab` 会在内容区域内部循环移动焦点，并跳过 `tabindex="-1"` 的元素。
- 关闭抽屉或将内容从组件树中移除时，焦点会恢复到打开前聚焦的元素，除非焦点已经主动移到了内容区域之外的其他控件。

## 立体外观

使用 0.12 版组件及配套样式表，在外层容器设置 `data-dxui-surface="raised"`，增强面板的边框与阴影。
`DrawerContent` 仅在顶部使用圆角。

0.12 版面板和遮罩默认淡入 200 毫秒、淡出 135 毫秒。关闭时立即释放焦点和滚动锁，退场期间不接收点击。系统减少动态效果设置或祖先元素上的 `data-dxui-motion="off"` 均可关闭过渡。

## 无障碍说明

内容容器使用 `role="dialog"` 与 `aria-modal="true"`。Portal 挂载、触控手势与拖拽关闭行为暂未内置。

`DrawerContent` 会自动从内部的 `DrawerTitle` 获取无障碍名称，并从 `DrawerDescription` 获取描述：这两个子部件会自动生成唯一 ID，内容容器会将 `aria-labelledby` 和 `aria-describedby` 指向当前已挂载的对应部件。在 `DrawerContent` 上显式传入 `aria-label`、`aria-labelledby` 或 `aria-describedby` 会覆盖自动生成的值；因此当不包含标题部件时，请直接传入 `aria-label`（参见 [RFC 0039](../../../../docs/rfcs/0039-dialog-names.md)）。
