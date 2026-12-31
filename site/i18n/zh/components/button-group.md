## API 概览

- `ButtonGroup`
- `ButtonGroupItem`
- `ButtonGroupOrientation`
- `button_group_class`
- `button_group_item_class`

## 无障碍说明

`ButtonGroup` 渲染带有 `role="group"` 的外层容器以及原生按钮子项。当分组需要无障碍名称时，请传入 `aria_label`。仅图标按钮的无障碍名称、命令行为、按下状态，以及任何工具栏或漫游焦点（roving-focus）语义均由应用自行管理。`ButtonGroupItem` 接收 `onclick`，并透传 `aria-pressed`、`aria-label` 等其他按钮属性。由于 `role="group"` 不支持 `aria-orientation`，分组仅通过 `data-orientation` 暴露其排列方向。

在示例中依次点击「居中」「右对齐」「撤销」，预览会回到居中。此时点击「重做」可恢复右对齐，
改选「左对齐」则会清除原来的重做记录。「清空历史」会保留当前对齐方式。操作历史由示例自行管理。

当对齐区域的宽度小于 14 em 时，示例改用图标。辅助技术仍能读取完整名称，
段落会显示当前对齐方式。每个图标按钮最小宽度为 48 像素，请为三个按钮留足空间，
空间不足时可使用竖排按钮组。

0.12 版的键盘焦点环使用 2 像素前景色，显示在相邻按钮上方。强制颜色模式下使用轮廓线。
请在按钮组周围预留 4 像素。使用 0.11.0 时，可以在各按钮的 `class` 中加入
`focus-visible:z-10 focus-visible:outline-hidden focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background`
来获得相同的焦点提示。

0.12 版横向拼接按钮的边框和圆角会跟随文字方向。已复制源码的项目请更新 `button_group.rs` 并重新构建 Tailwind。
竖排按钮和设置了 `attached: false` 的分离按钮保持原有间距与边框。
