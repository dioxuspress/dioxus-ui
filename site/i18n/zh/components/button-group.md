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

开发版横向拼接按钮的边框和圆角会跟随文字方向。已复制源码的项目请更新 `button_group.rs` 并重新构建 Tailwind。
竖排按钮和设置了 `attached: false` 的分离按钮保持原有间距与边框。
