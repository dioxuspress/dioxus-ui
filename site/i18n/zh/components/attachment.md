## API 概览

- `Attachment`
- `AttachmentGroup`
- `AttachmentMedia`
- `AttachmentContent`
- `AttachmentTitle`
- `AttachmentDescription`
- `AttachmentActions`
- `AttachmentAction`
- `AttachmentTrigger`
- `AttachmentState`
- `AttachmentSize`
- `AttachmentOrientation`
- `AttachmentMediaVariant`
- 各组成部分的样式类辅助函数

## 无障碍说明

`AttachmentAction` 与 `AttachmentTrigger` 渲染为接收 `onclick` 并透传其余属性的原生按钮。纯图标操作按钮需要由应用提供 `aria-label`（例如 `"Remove report.pdf"`）。错误状态必须在 `AttachmentDescription` 中包含可见的文字说明，不能仅依赖颜色表达。

`AttachmentGroup` 仅提供视觉分组。当分组可聚焦或可滚动时，分组的无障碍标签由应用负责提供。

需要完整显示扩展名或状态时，给 `AttachmentTitle` 设置 `class: "whitespace-normal"`，给 `AttachmentDescription` 设置 `class: "line-clamp-none"`。在容器上加上 `wrap-anywhere`，让长文件名在窄卡片中也能换行。

在 0.11.0 中，为带状态底色的附件说明和操作按钮添加 `text-foreground` 可提高对比度。当前 0.12 版已默认使用该前景色。

0.12 版的两个按钮都使用 `--dxui-focus` 绘制键盘焦点环，未设置时使用 `--foreground`。强制颜色模式下会显示 2 px 轮廓。自定义焦点色时，请在每种附件状态的底色上检查对比度。启用减少动态效果，或在外层设置 `data-dxui-motion="off"` 后，附件行和按钮会关闭颜色过渡。附件状态示例已包含兼容 0.11.0 的样式。

移除焦点所在的附件后，将焦点移到下一项的操作按钮。移除末项时回到上一项，清空列表时移到“恢复”等可用操作。恢复文件后，等第一个恢复的附件挂载完成，再聚焦它的操作按钮。

## 职责边界

Attachment 不负责文件上传传输、Object URL 生命周期、拖拽上传行为、预览加载、进度数值、重试逻辑或网络状态。应用需将这些状态传入 `AttachmentState`，并渲染相应的描述文本或操作按钮。
