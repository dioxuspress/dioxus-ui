## API 概览

- `Bubble`
- `BubbleGroup`
- `BubbleContent`
- `BubbleReactions`
- `BubbleVariant`
- `BubbleAlign`
- `BubbleReactionSide`
- `BubbleReactionAlign`
- 各组成部分的样式类辅助函数

## 正文与回应

简短对话可以单独使用 `bubble`。正文放在 `BubbleContent` 中，每条回应
分别放在 `BubbleReactions` 的子元素里。`side` 控制回应显示在正文上方
还是下方。编写标记时仍需保证朗读顺序合理。

当前源码按正文和回应中较宽的一项确定气泡宽度。需要让回应相对整行对齐时，
给 `Bubble` 加上 `w-full`。长标识符会在气泡内折行，多条回应放不下时会另起一行。

使用 0.11.0 时，给 `Bubble` 加上 `w-fit`，末端对齐时再加上 `ms-auto`。
给 `BubbleContent` 加上 `wrap-anywhere`，
给 `BubbleReactions` 加上 `flex-wrap wrap-anywhere`。
已复制源码的项目可更新 `bubble.rs` 并重新构建 Tailwind。

## 无障碍说明

Bubble 的各变体仅作用于视觉呈现。危险（destructive）、警告或特定状态的含义必须同时通过正文文本或上下文清晰呈现。表情回应按钮或纯图标内容需要由应用提供无障碍名称。

## 职责边界

Bubble 仅负责带边框的消息表面、对齐方式、变体样式以及表情回应（reactions）的摆放位置。头像、发送者名称、时间戳、送达状态、行级操作、Markdown 解析、代码渲染以及富文本安全清洗仍由应用自行负责，或交由更高层的消息组合部件处理。
