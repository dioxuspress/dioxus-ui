## API 概览

- `Pagination`
- `PaginationContent`
- `PaginationItem`
- `PaginationLink`
- `PaginationPrevious`
- `PaginationNext`
- `PaginationEllipsis`
- `PaginationRangeItem`
- `pagination_range`
- `pagination_link_class`

## 页码切换

`PaginationLink`、`PaginationPrevious` 与 `PaginationNext` 均接收 `onclick` 回调。未传入 `href` 时，它们会渲染为按钮，便于应用在信号（signal）中维护当前页码：

```rust
let mut page = use_signal(|| 1);

rsx! {
  Pagination {
    PaginationContent {
      PaginationItem {
        PaginationPrevious { disabled: page() == 1, onclick: move |_| page -= 1 }
      }
      for number in 1..=5 {
        PaginationItem { key: "{number}",
          PaginationLink { active: page() == number, onclick: move |_| page.set(number), "{number}" }
        }
      }
      PaginationItem {
        PaginationNext { disabled: page() == 5, onclick: move |_| page += 1 }
      }
    }
  }
}
```

- `href` 为空时会渲染为 `button type="button"`，按 `Enter` 与 `Space` 均可激活。应用内分页请使用此形式，因为 Desktop 渲染器会在系统浏览器中打开锚点链接。
- `href` 非空时会渲染为锚点元素（`a`），适用于服务端渲染页面或路由页面。
- 禁用状态的控件不会触发 `onclick`。禁用按钮使用原生 `disabled` 属性，禁用锚点则会移除 `href`，因此两者都不会获得焦点或响应 `Enter`。
- `id`、`title`、`target` 等全局属性与锚点属性均会透传到底层元素。传入 `aria-label` 可在浏览器端及服务端渲染的 HTML 中替换 `PaginationPrevious` 与 `PaginationNext` 的默认英文无障碍标签；按钮上可见的 `"Previous"` 与 `"Next"` 文本仍保持英文。

## 页码范围计算

`pagination_range(current, total, siblings)` 的页码从 1 开始。总页数为 0 时返回空列表。当前页超出范围时取最近的有效页。总页数不超过 `2 * siblings + 5` 时显示全部页码。页数较多时保留首页、末页和当前页左右各 `siblings` 个相邻页码，连续省略至少两页时显示 `PaginationRangeItem::Ellipsis`。此时条目数固定，宽度仍会随数字位数变化。每个条目都占用内存，数据量大时建议将 `siblings` 设为 1 或 2。

0.12 版在总页数为 `u32::MAX` 时也能显示末页。0.11.0 在计算末尾一组页码时，调试构建会溢出，常规发布构建会漏掉这组页码。总页数可能达到上限的应用需要更新组件库或替换复制的 `pagination.rs`。

```rust
{pagination_range(page(), 10, 1).into_iter().enumerate().map(|(index, entry)| match entry {
  PaginationRangeItem::Page(number) => rsx! {
    PaginationItem { key: "page-{number}",
      PaginationLink {
        active: page() == number,
        "aria-label": "第 {number} 页",
        onclick: move |_| page.set(number),
        "{number}"
      }
    }
  },
  PaginationRangeItem::Ellipsis => rsx! {
    PaginationItem { key: "gap-{index}", PaginationEllipsis {} }
  },
})}
```

请将上述表达式放进 `PaginationContent`。页码用页号作为键，省略号单独用位置作为键。从第 1 页按回车跳到第 5 页时，即使前面出现省略号，焦点也会留在第 5 页。

## 窄容器自适应

当单行空间不足时，`PaginationContent` 会将条目居中折行排列，确保在手机屏幕宽度下每个分页链接依然可点击。若希望始终保持单行显示，可配合 `PaginationEllipsis` 减少显示的页码数量。

0.12 版允许长标签换行，控件改用最小高度。之前通过 `h-8` 等样式缩小按钮的项目还需覆盖 `min-h-10`。触控模式下宽高至少为 48 px。更新源码副本后请重新构建 Tailwind。

## 无障碍说明

`Pagination` 会渲染一个默认 `aria-label="pagination"` 的导航区域（`nav`），同页存在多个分页栏时可通过属性覆盖 `aria-label`。请使用 `active` 属性标记当前页，无论是按钮形式还是锚点形式都会自动设置 `aria-current="page"`。

用 `PaginationLink` 包住“上一页”和“下一页”可以同时翻译可见文字和无障碍名称。示例在窄容器里按三列排列，箭头跟随阅读方向切换，按钮保留完整名称。结果摘要示例额外依赖 `button`，用 `aria-pressed` 表示每页条数。切换语言保留当前页和每页条数。只有更改条数才会回到首页。
