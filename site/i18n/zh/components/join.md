## API 概览

- `Join`
- `JoinOrientation`（`Horizontal`、`Vertical`）
- `join_class`
- `join_item_class`

```rust
rsx! {
  Join { orientation: JoinOrientation::Horizontal,
    Input { placeholder: "搜索组件..." }
    Button { "搜索" }
  }
}
```

## 无障碍说明

`Join` 负责布局。为一组相关按钮设置带名称的 `role="group"`，并给输入框单独命名。
Tab 键按 DOM 顺序移动，获得焦点的控件会显示在相邻控件上方，避免焦点环被遮挡。

开发版在接缝处保留前一项的边框。横向拼接跟随文字方向，纵向拼接移除后续项的上边框。
从 0.11.0 升级时，每处接缝最多多占 1 像素。已复制源码的项目请更新 `join.rs` 并重新构建 Tailwind。
为拼接的 Input 添加 `class: "min-w-0 h-auto"`，输入框就能随可用宽度收窄，并与触控按钮等高。
