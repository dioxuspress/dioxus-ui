## API 概览

- `TagsInput`
- `tags_input_class`

```rust
let mut topics = use_signal(Vec::<String>::new);

rsx! {
  TagsInput {
    "aria-label": "话题",
    placeholder: "添加话题",
    remove_label: "移除",
    tags: topics(),
    on_tags_change: move |tags| topics.set(tags),
  }
}
```

按回车或输入英文逗号 `,` 即可添加标签。组件会去掉首尾空白，忽略空值和重复项。
粘贴 `设计, 组件, 文` 会添加前两个话题，输入框中保留 `文`。
输入框为空时按退格键可移除最后一个标签。列表变化后，`on_tags_change` 会收到新列表。
`remove_label` 设置移除按钮的名称前缀，默认为 `"Remove"`。其余属性会传给文本输入框。

## 无障碍说明

标签使用 `ul` 列表，方便辅助技术播报数量。上例中每个移除按钮都有独立名称，如“移除 设计”。
使用 `Label` 或 `aria-label` 为输入框命名。按回车添加标签时不会提交外层表单（参见 [RFC 0060](../../../../docs/rfcs/0060-input-components.md)）。

使用输入法时，先按回车确认候选词，再按回车添加标签。触控模式为每个移除按钮单独预留 48 px。
长标签会折行，空间不足时输入框会换到下一行。

整组的焦点环优先使用 `--dxui-focus`，未设置时使用主题前景色。无效状态保留错误色。
用 Tab 键移到移除按钮时，按钮还有独立的焦点提示。话题示例包含适用于 0.11.0 的焦点样式。

在 0.12 版中，焦点位于移除按钮时，按回车或空格即可删除标签并继续编辑草稿。
只有父组件移除了该标签，且焦点仍在按钮上时，焦点才会回到输入框。鼠标点击和触屏轻点沿用浏览器的默认行为。

0.11.0 用键盘删除标签后可能丢失焦点，选词时可能提前添加标签，相邻的触控移除区域也可能重叠。
使用源码副本的项目请更新 `tags_input.rs` 并重新构建 Tailwind。验证方法见 [RFC 0132](../../../../docs/rfcs/0132-tags-input.md) 和 [RFC 0210](../../../../docs/rfcs/0210-tag-removal-focus.md)。
