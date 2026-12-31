## API 概览

- `Item`
- `ItemMedia`
- `ItemContent`
- `ItemTitle`
- `ItemDescription`
- `ItemActions`
- 各子部件对应的样式类名辅助函数

## 窄屏布局

ItemContent 以 9 rem 为基准宽度，自动占用剩余空间。媒体、内容和操作区放不下时会换行，操作区靠行尾对齐。确定各部分都能放下时，可给 Item 加 `flex-nowrap`，给 ItemContent 加 `basis-0`，保持单行布局。

标题默认单行截断，描述最多显示两行。要完整展示姓名和邮箱，可给 ItemTitle 加 `class: "whitespace-normal"`，给 ItemDescription 加 `class: "line-clamp-none"`。使用已发布的 0.11.0 时，还需给 Item 加 `flex-wrap wrap-anywhere`，给 ItemContent 加 `basis-36`。

## 无障碍说明

- `Item` 通过数据属性（data attributes）暴露选中态与禁用态。
- 为交互控件提供可访问名称和状态。禁用整行时也要禁用其中的控件，以免键盘仍可触发操作。
- `Item` 自身不添加列表框（listbox）、菜单（menu）、表格（table）或链接（link）语义。
- 点击事件处理、路由跳转、集合容器角色、键盘导航行为，以及特定复合控件模式所需的 `aria-selected` 属性，均由消费方应用自行负责。
