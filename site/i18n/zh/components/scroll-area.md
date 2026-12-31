## API 概览

- `ScrollArea`
- `ScrollAreaViewport`
- `ScrollAreaContent`
- `ScrollAreaScrollbar`
- `ScrollAreaThumb`
- `ScrollAreaCorner`
- `ScrollAreaOrientation`
- `scroll_area_orientation_attribute`

```rust
rsx! {
  ScrollArea { class: "w-48 max-w-full rounded-md border border-border",
    orientation: ScrollAreaOrientation::Horizontal,
    ScrollAreaViewport { role: "region", aria_label: "构建步骤",
      ScrollAreaContent { class: "flex w-max gap-6 p-3",
        for step in ["编译", "测试", "打包", "发布"] {
          span { "{step}" }
        }
      }
    }
  }
}
```

长列表给外框设置高度，横向内容给外框设置宽度。0.11.0 需保留 `max-w-full`，
0.12 版已默认限制外框宽度。内容区的 `w-max` 让步骤保持在同一行，超出视口时
可以横向滚动。`orientation` 设置供样式使用的 `data-orientation`，两个方向均可滚动。

## 无障碍说明

按 Tab 聚焦视口后，可以用方向键滚动。长列表还可以用 Page Down 翻页，
用 Home 和 End 跳到首尾。请用 `aria_label` 或 `aria_labelledby` 为区域命名。
视口默认为 `tabindex="0"`。若用键盘操作内部控件就能浏览全部内容，
可设置 `tabindex: "-1"` 跳过视口。

滚动条由浏览器提供。`ScrollAreaScrollbar`、`ScrollAreaThumb` 和
`ScrollAreaCorner` 是可选的装饰部件，不会跟踪滚动位置或处理拖动。
