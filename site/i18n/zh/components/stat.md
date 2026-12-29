## API 概览

- `StatGroup`
- `StatGroupOrientation`
- `Stat`
- `StatTitle`
- `StatValue`
- `StatDescription`
- `StatFigure`
- `stat_group_class`
- `stat_class`
- `stat_title_class`
- `stat_value_class`
- `stat_description_class`
- `stat_figure_class`

```rust
rsx! {
  StatGroup {
    Stat {
      StatTitle { "营收" }
      StatValue { "$45,231" }
      StatDescription { "环比增长 20%" }
    }
  }
}
```

默认横向排列，空间不足时可左右滚动。每项的宽度不超过列表宽度。将 `orientation` 设为 `StatGroupOrientation::Vertical` 可改为纵向单列。标题和数值可以换行，建议使用简短的单位。`StatFigure` 默认显示在文字旁边，单项内容区窄于 12 em 时移到文字下方。多个按钮并排时可用 `flex-wrap` 允许换行。

## 无障碍说明

`StatGroup` 渲染为 `dl`，每个 `Stat` 为其中的 `div`，`StatTitle` 为 `dt`，而数值、描述与配图均为 `dd`，从而让辅助技术将每个数值与其标题关联朗读。请确保将 `Stat` 放置在 `StatGroup` 内，并将标题放在首位。装饰性的配图图标请标记为 `aria-hidden`（参见 [RFC 0059](../../../../docs/rfcs/0059-display-components.md)）。

用简短的 `aria-label` 为横向列表命名。按 Tab 聚焦列表后，可用左右方向键滚动。仅在无需键盘滚动时设置 `tabindex: "-1"`。纵向列表默认不进入 Tab 顺序。
