## API 概览

- `Breadcrumb`
- `BreadcrumbList`
- `BreadcrumbItem`
- `BreadcrumbLink`
- `BreadcrumbPage`
- `BreadcrumbSeparator`
- `BreadcrumbEllipsis`
- 各子部件对应的样式辅助函数

## 无障碍说明

- `Breadcrumb` 渲染默认 `aria-label="breadcrumb"` 的导航区域（`nav`）；当同页存在多个面包屑时可通过透传 `aria-label` 属性覆盖。
- `BreadcrumbList` 渲染有序列表（`ol`）。
- 0.12 版的 `BreadcrumbItem` 会在空间不足时拆行显示长文件名。传入 `class: "wrap-normal"` 可恢复常规换行。使用 0.11.0 时可传入 `class: "wrap-anywhere"` 来启用长词换行。
- `BreadcrumbSeparator` 是与路径项同级的装饰性列表项。要让分隔符随下一段路径一起换行，可以在下一项 `BreadcrumbItem` 内、标签前放置带 `aria-hidden` 的 `span`。
- `BreadcrumbLink { current: true }` 与 `BreadcrumbPage` 均会暴露 `aria-current="page"`。
- `BreadcrumbLink` 会透传 `title` 和 `target` 等链接属性。
- 0.12 版中，键盘移到链接时会立即显示 2 px 轮廓，可用 `--dxui-focus` 设置颜色。启用系统的减少动态效果选项或设置 `data-dxui-motion="off"` 后，悬停时不再过渡颜色。使用源码复制时，请更新 `breadcrumb.rs` 并重新构建 Tailwind。
- 示例链接至少宽 48 px、高 44 px。`::after` 覆盖整个链接，让圆角处也可以点按，同时保留原来的路径换行方式。
- 路由集成以及自定义图标的视觉隐藏标签仍由应用自行管理。
- 示例使用组件站和 GitHub 的绝对地址。复制后请换成应用内的上级页面地址。为每条路径指定不同的导航名称，每条路径只标记一个当前页。
