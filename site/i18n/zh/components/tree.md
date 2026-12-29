## API 概览

- `Tree`
- `TreeItem`
- `tree_class`
- `tree_group_class`
- `tree_item_row_class`

## 行为与交互

`Tree` 负责管理当前展开的分支列表以及当前选中的节点（[RFC 0077](../../../../docs/rfcs/0077-component-owned-state.md)）。可通过 `default_expanded` 与 `default_selected` 设置初始状态，或通过 `expanded` 与 `selected` 进行受控管理。每次状态变更后，`on_expanded_change` 会收到最新展开的分支列表，`on_selected_change` 会收到当前选中的节点值。

`TreeItem` 的子元素即为其显示标签；向 `group` 属性传入子节点列表即可将其变为可展开分支：

```rust
rsx! {
  Tree { "aria-label": "Project files", default_expanded: vec!["src".to_string()],
    TreeItem {
      value: "src",
      group: rsx! {
        TreeItem { value: "main", "main.rs" }
      },
      "src"
    }
    TreeItem { value: "cargo", "Cargo.toml" }
  }
}
```

- 可见且未禁用的节点共用一个 `Tab` 停靠点，优先落在选中节点，其次是上次聚焦的节点，最后是第一个可用节点。输入法组字时，Tree 将按键留给输入法处理。
- `ArrowUp` 与 `ArrowDown` 在可见节点之间移动焦点，`Home` 与 `End` 分别跳至首个与最后一个可见节点。直接输入字符会跳至标签以所输入文本开头的下一个节点；重复按下同一字母会在以该字母开头的节点之间依次切换。
- `ArrowRight` 会展开已收起的分支，或进入已展开分支的第一个子节点；`ArrowLeft` 会收起已展开的分支，或退回至父节点。在从右到左（RTL）布局中，两者的方向互换。
- 按 `Enter` 或 `Space` 会选中当前聚焦的节点。点击分支行默认同时选中并切换展开状态。设置 `toggle_on_select: false` 后，点击行只会选中节点。点击箭头始终只切换展开状态。
- 禁用节点在键盘导航时会被跳过，且无法被选中。
- 每深入一层缩进最多增加 `1rem`，总缩进不超过行宽的四分之一，并尽量为箭头和名称留出 `4.5rem`。长名称可换行。`class` 设置节点行的样式，`group_class` 设置子节点分组的样式。
- 将 `DensityProvider` 设为 `UiDensity::Touch` 后，行和箭头各有独立的点击区域，默认字号下高度至少为 44 px。触控和换行改进在 0.11.0 之后加入。使用源码模式时请更新 `tree.rs`，引入 `density.rs` 并重新编译 Tailwind。
- 放置在 `Tree` 外部的 `TreeItem` 不会渲染任何内容，并会在日志中提示缺少的根组件。

Web 渲染器的交互验证由 `npm run verify:runtime-interactions` 覆盖。

## 无障碍说明

`Tree` 渲染 `role="tree"`，每个节点渲染 `role="treeitem"` 并附带 `aria-level`、`aria-selected`，分支节点还会额外设置 `aria-expanded`；分支的子节点包裹在 `role="group"` 容器中，并在分支收起时设置 `hidden`。焦点落在节点元素本身，焦点环与选中高亮则呈现在节点行上。请使用 `aria-label` 或 `aria-labelledby` 为树组件命名（参见 [RFC 0040](../../../../docs/rfcs/0040-composite-widget-names.md)）。多选模式与按 `*` 展开同级所有分支的功能暂未实现。
