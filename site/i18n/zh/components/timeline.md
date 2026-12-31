## API 概览

- `Timeline`
- `TimelineOrientation`
- `TimelineItem`
- `TimelineTime`
- `TimelineMarker`
- `TimelineContent`
- `timeline_class`
- `timeline_item_class`
- `timeline_time_class`
- `timeline_marker_class`
- `timeline_content_class`

```rust
rsx! {
  Timeline {
    TimelineItem {
      TimelineTime { datetime: "2026-10-05", "10 月 5 日" }
      TimelineMarker {}
      TimelineContent { "发布野外手册" }
    }
  }
}
```

默认的 `TimelineOrientation::Vertical` 将日期放在节点旁边。展示少量简短的里程碑时，可用 `Horizontal` 将日期放在节点上方，说明放在下方。连接线只出现在相邻节点之间。可以给 `TimelineMarker` 传入 1 rem 的图标替换圆点，用 `text-success` 表示已完成。

0.12 版会根据列表自身的宽度调整布局。宽度小于 24 em 时，两种方向都会把日期放到说明上方，侧栏中的列表也适用。0.11.0 在窄屏上仍保留指定的方向。更新源码副本时，请检查自定义的 Flex 和 Grid 样式，替换 `timeline.rs` 并重新构建 Tailwind。

## 无障碍说明

`Timeline` 渲染为 `ol`，每个事件对应一个 `li`。同页有多条时间线时，用 `aria_label` 区分各个列表。给 `TimelineTime` 传入机器可读的 `datetime`，并按读者习惯显示日期或时间。没有日期时可省略该组件。节点标记带有 `aria-hidden`，请在正文里也写出状态（参见 [RFC 0059](../../../../docs/rfcs/0059-display-components.md)）。
