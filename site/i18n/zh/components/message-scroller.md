## API 概览

- `MessageScroller`
- `MessageScrollerViewport`
- `MessageScrollerContent`
- `MessageScrollerBottomAnchor`
- `MessageScrollerUnreadMarker`
- `MessageScrollerJumpButton`
- `MessageScrollerMetrics`
- `MessageScrollerEvent`
- `MessageScrollerIntent`
- 纯滚动意图计算辅助函数
- 各组成部分的样式类辅助函数

## 自动跟随新消息

连续点击两次“接收消息”。阅读历史消息时，列表会保留当前位置，未读数随之增加。
点击“跳到最新消息”后，焦点回到聊天记录，最新消息进入可视区。
再次接收消息，列表会自动跟随，焦点仍留在接收按钮上。
向上滚动即可暂停跟随，手动滚到底部也能清除未读数。

在 Dioxus 0.7 中，通过视口的 `attributes` 属性传入 `dioxus::html::onmounted`
和 `dioxus::html::onscroll`。示例在 `onmounted` 中保存视口，在 `onscroll` 中读取 `scroll_top()`、
`client_height()` 和 `scroll_height()`。距底部不超过 1 个 CSS 像素时，
示例切换到 `Follow`。列表和视口的 `onresize` 在新消息撑开内容或窗口尺寸改变后触发跟随。
跳转时直接调用视口的 `MountedData::scroll`。未读标记使用 `class: "static"`，
和按钮一起放在列表下方，放大文字后也不会重叠。

## 无障碍说明

Message Scroller 默认不添加 `feed`、`log`、`list` 或实时播报区域（live-region）语义。`MessageScrollerViewport` 是一个带有焦点环的 `Tab` 键停靠点（`tabindex="0"`），方便键盘用户滚动浏览，并支持透传 `aria-label` 等属性；当其内部已包含可聚焦元素时，请传入 `tabindex: "-1"`。未读消息标记应包含可见文本。`MessageScrollerJumpButton` 是一个 `type="button"` 按钮，接收 `onclick`（供应用在回调中执行滚动并清除未读状态）并透传其余属性；纯图标的跳转控件需要由应用提供 `aria-label`。追加新消息时不得自动转移焦点。

## 运行时说明

应用负责测量视口和执行滚动。可用以下命令验证滚动意图计算，并分别运行依赖包和源码安装的示例。

```bash
node scripts/runtime-web-verify.mjs
npm run verify:example-installs -- --run message_scroller_chat
npm run verify:example-installs -- --copy --run message_scroller_chat
```

Desktop 与 Mobile 端的滚动行为验证暂缓支持。Desktop WebView 的滚动、窗口缩放、设备像素比缩放以及焦点保持需先建立可重复执行的冒烟测试路径，之后才会声明正式支持。Mobile 端的视觉视口（visual viewport）、安全区域（safe area）、软键盘视口、原生滚动以及减弱动态效果（reduced-motion）行为在具备真机或模拟器自动化验证命令之前仅作为文档说明保留。

## 职责边界

Message Scroller 负责静态视口结构组合、可见的未读/跳转状态展示、`data-*` 属性、Tailwind 样式类映射以及纯滚动意图计算逻辑。滚动尺寸测量、滚动命令执行、异步流接入、虚拟滚动、消息 ID 管理、历史记录加载、减弱动态效果策略以及运行时适配器均由应用自行负责。
