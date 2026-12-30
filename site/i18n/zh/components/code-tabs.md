## API 概览

- `CodeTabs`
- `CodeTabsList`
- `CodeTabsTrigger`
- `CodeTabsContent`
- `CodeTabsActivation`
- `code_tabs_class`
- `code_tabs_list_class`
- `code_tabs_trigger_class`
- `code_tabs_content_class`

## 行为与交互

同一组内每项的 `value` 必须唯一，可以使用中文、空格及标点。生成的 ID 保留 ASCII 字母、数字、`-` 和 `_`。其他字节由原来的连字符改为 `~HH` 编码。查找面板时请读取 `aria-controls` 并调用 `getElementById`。

`CodeTabs` 持有当前选中的代码标签页，并将触发器与面板互相关联（参见 [RFC 0077](../../../../docs/rfcs/0077-component-owned-state.md)）。可通过 `default_value` 指定初始标签页，或通过 `value` 进行受控管理；无论哪种模式，`on_value_change` 都会接收每一次切换变更：

```rust
rsx! {
  CodeTabs { default_value: "typst",
    CodeTabsList { class: "flex-wrap", "aria-label": "标记语言语法对比",
      CodeTabsTrigger { value: "markdown", "Markdown" }
      CodeTabsTrigger { value: "latex", "LaTeX" }
      CodeTabsTrigger { value: "typst", "Typst" }
    }
    CodeTabsContent { value: "markdown", class: "[direction:ltr]",
      pre { code { "# 标题\n\n使用**粗体**和`代码`。" } }
    }
    CodeTabsContent { value: "latex", class: "[direction:ltr]",
      pre { code { "\\section{{标题}}\n\n使用\\textbf{{粗体}}和\\texttt{{代码}}。" } }
    }
    CodeTabsContent { value: "typst", class: "[direction:ltr]",
      pre { code { "= 标题\n\n使用*粗体*和`代码`。" } }
    }
  }
}
```

RSX 字符串中的双花括号会显示为单个花括号。例如，`{{标题}}` 会输出 `{标题}`。示例显式添加了 `flex-wrap`，以便在已发布的 0.11.0 中也能换行。将从左到右的书写方向设在滚动面板上，这样即使页面从右向左排版，仍可滚动到代码行尾。

- 所有触发器共同组成单一的 `Tab` 停靠点（落在当前选中的触发器上）。在此按下 `Tab` 会将焦点移入带有 `tabindex="0"` 的当前可见代码面板。
- 左右方向键（`ArrowLeft` / `ArrowRight`）在可用触发器之间循环移动焦点；`Home` 与 `End` 跳转到首项与末项。移动焦点的同时会自动选中获得焦点的触发器（自动激活模式）。
- 当设置 `activation: CodeTabsActivation::Manual` 时，方向键仅移动焦点，需按下 `Enter`、`Space` 或点击才会触发选中。
- 当前源码为选中的标签和下划线使用前景色（`border-foreground text-foreground`），其他标签显示为次要文字色。已发布的 0.11.0 使用主题主色。若主色过浅或过亮，可给列表添加 `[&>[aria-selected=true]]:text-foreground [&>[aria-selected=true]]:border-foreground`，提高选中标签的对比度。
- 当前源码中的标签在空间不足时自动换行，长标签可在按钮内折行。若要让所有按钮排成一行并横向滚动，给 `CodeTabsList` 设置 `class: "flex-nowrap"`。用 `pre` 保留代码格式，让长行在代码面板内横向滚动。
- 键盘焦点以按钮或面板内侧的轮廓线标出。强制颜色模式下，焦点移到面板后，选中标签的文字仍带有下划线。
- `CodeTabs` 通过 `aria-controls` 与 `aria-labelledby` 将每个触发器与其对应面板关联起来。位于 `CodeTabs` 外部的子部件不会渲染任何内容，且 Dioxus 会输出日志提示其必须放置在 `CodeTabs` 内部。

Web 渲染器由 `npm run verify:runtime-interactions` 覆盖测试。

## 无障碍说明

标签列表使用 `role="tablist"` 与 `aria-orientation="horizontal"`，触发器使用 `role="tab"` 与 `aria-selected`，面板使用 `role="tabpanel"`。`CodeTabsList` 支持属性透传，请使用 `aria-label` 或 `aria-labelledby` 为标签列表命名（参见 [RFC 0040](../../../../docs/rfcs/0040-composite-widget-names.md)）。
