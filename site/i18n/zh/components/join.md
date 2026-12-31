## API 概览

- `Join`
- `JoinOrientation`（`Horizontal`、`Vertical`）
- `join_class`
- `join_item_class`

```rust
rsx! {
  Join {
    Input { class: "h-auto min-w-0", "aria-label": "搜索 Rust 包", placeholder: "搜索 Rust 包" }
    Button { r#type: "submit", "搜索" }
  }
}
```

把这段代码放在表单中，并为用到的控件一并安装 `button`、`input` 和 `join`。
在横排示例中，按回车或点击搜索可查询四个本地示例包。提交空白查询可恢复两页结果。
在竖排示例中，选择「浮层」，输入 `dia` 查找 `Dialog`。点击清空后可以直接继续输入。

两个示例都按输入框所在区域的宽度调整布局。可用宽度小于 15 em 时，操作按钮移到输入框下方，
分页按钮改用箭头，读屏名称仍是「上一页」和「下一页」。布局变化时保留输入与选择。
`Join` 本身遵循指定的排列方向。用 CSS 改变方向时，请同时调整内侧圆角与接缝边框。

## 无障碍说明

`Join` 负责布局。为一组相关按钮设置带名称的 `role="group"`，并给输入框单独命名。
Tab 键按 DOM 顺序移动，获得焦点的控件会显示在相邻控件上方，避免焦点环被遮挡。

0.12 版在接缝处保留前一项的边框。横向拼接跟随文字方向，纵向拼接移除后续项的上边框。
从 0.11.0 升级时，每处接缝最多多占 1 像素。已复制源码的项目请更新 `join.rs` 并重新构建 Tailwind。
为拼接的 Input 添加 `class: "min-w-0 h-auto"`，输入框就能随可用宽度收窄，并与触控按钮等高。
