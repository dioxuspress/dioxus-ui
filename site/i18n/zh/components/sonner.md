## API 概览

- `SonnerViewport`
- `SonnerToast`
- `SonnerIcon`
- `SonnerContent`
- `SonnerTitle`
- `SonnerDescription`
- `SonnerAction`
- `SonnerClose`
- `SonnerItem`
- `SonnerQueue`
- `SonnerPlacement`
- `SonnerVariant`
- `sonner_queue_push`
- `sonner_queue_dismiss`
- `sonner_is_expired`
- `SonnerDismissReason`
- `sonner_dismiss_reason_attribute`

## 行为与交互

应用自行维护通知队列，并为每个条目渲染一个 `SonnerToast`。请将同一个 `on_dismiss` 处理函数同时传给 `SonnerToast`、`SonnerAction` 和 `SonnerClose`；该函数会接收 `SonnerDismissReason`，随后通常配合 `sonner_queue_dismiss` 更新队列。

- `SonnerToast` 在打开满 `duration_ms`（默认 `5000` 毫秒）后调用 `on_dismiss(Timeout)`，当指针悬停在通知上或焦点位于其内部时倒计时会暂停。设为 `0` 可禁用倒计时，适用于加载中状态的通知。
- `open` 默认为 `true`；设为 `false` 可在不卸载组件的情况下隐藏通知。
- `SonnerAction` 会先执行 `onclick`，随后调用 `on_dismiss(Action)`。
- `SonnerClose` 会调用 `on_dismiss(Close)`。它是一个无障碍名称为 `"Close notification"` 的 28 px 图标按钮，适合放置符号或图标。需要中文文字按钮时，可用 `SonnerAction` 并处理 `Action`。

Sonner 与 Toast 共用同一套倒计时脚本；目前仅 Web 渲染器纳入了 `npm run verify:runtime-interactions` 自动化验证。

## 窄屏通知

0.12 版的 `SonnerContent` 会折行显示长标识符。空间不足时，按钮会移到消息下方。
多条通知超出屏幕高度时，可在通知区域内滚动。多个按钮可以放在带
`class: "flex flex-wrap gap-1"` 的 `div` 中。通知容器已使用弹性布局。
自定义了网格列的项目请给 `SonnerToast` 补上 `grid`。已复制源码的项目请更新
`sonner.rs` 并重新构建 Tailwind。

在 0.11.0 中，可给 `SonnerToast` 传入 `class: "grid-cols-1 wrap-anywhere shrink-0"`
切换到单列布局，给 `SonnerViewport` 传入 `class: "overflow-y-auto"`
以便滚动查看多条通知。

## 无障碍说明

0.12 版的空通知区域允许点击下方的页面。触控模式下，两个按钮都保留 44 px 见方的点击范围。
键盘焦点环优先使用 `--dxui-focus`，未配置时使用弹出层前景色。强制颜色模式下会显示 2 px 轮廓。

在变体示例中，如果容器宽度小于 40 em，通知会排在按钮下方，避免遮挡下一个 Tab 焦点。组件默认仍采用固定定位。

用 Tab 移到「重试」或「关闭通知」，按空格键操作。手动关闭后，请把焦点移回触发通知的按钮。
如果当前步骤会禁用该按钮，请等下一个可用按钮渲染后再移动焦点。部署示例在开始或重试后聚焦「标记成功」，
在成功或失败后聚焦「开始部署」。通知自动消失时，焦点留在原处。

`SonnerViewport` 是一个持久化的 `role="region"` 容器，默认标签为 `Notifications`（支持通过 `aria-label` 属性覆盖）且带有 `aria-live="polite"`。请仅挂载一次并在其内部追加通知，以便辅助技术能够播报已跟踪区域内新增的内容。

通知根节点会根据变体紧急程度暴露状态语义与 `aria-live`。变体图标均为装饰性元素。悬停与聚焦时倒计时暂停，确保消息可被完整阅读。播报文案、异步状态（Promise）编排、Portal 挂载位置、`Escape` 键行为以及焦点策略由应用自行管理。
