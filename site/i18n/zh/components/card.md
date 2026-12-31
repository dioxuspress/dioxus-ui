## API 概览

- `Card`
- `CardSurface`
- `CardVariant`（`Default`、`Border`、`Dash`、`Primary`、`Muted`）
- `CardSize`（`Xs`、`Sm`、`Md`、`Lg`、`Xl`）
- `CardLayout`（`Vertical`、`Side`、`ImageFull`）
- `CardHeader`
- `CardTitle`
- `CardDescription`
- `CardContent`
- `CardFooter`
- `CardMedia`
- `CardBody`
- `CardActions`
- `CardActionsJustify`（`Start`、`Center`、`End`、`Between`）
- `card_class`
- `card_variant_class`

表单可以用 `Card` 包裹标题、内容和页脚。在 `CardFooter` 上设置 `class: "gap-2"`，给按钮留出间距。图文卡片用 `CardSurface`，先放 `CardMedia`，再放 `CardBody`。纵向布局可以用 `inset: true` 给图片留白，`ImageFull` 则将正文叠在图片上。

0.12 版的 `Side` 根据卡片自身的宽度排版。内部不足 24 rem 时图片在上，宽度足够时图片占起始侧的 12 rem。页脚默认换行，用 `flex-nowrap` 可以保持单行。0.11.0 的侧排布局取决于视口宽度。在窄栏里可给卡片加 `@container/card flex-wrap`，给媒体加 `@max-[24rem]/card:w-full!`，给页脚加 `flex-wrap`。更新源码副本时请替换 `card.rs` 并重新构建 Tailwind。

## 无障碍说明

卡片自身不添加地标或交互语义。`CardTitle` 渲染为 `div`。如果标题需要出现在文档大纲中，请在内部使用层级合适的标题元素，例如 `h2` 或 `h3`。

检查文字在图片明暗区域的对比度。0.12 版在 `Primary` 和 `ImageFull` 上使用不透明的说明文字，并将图片遮罩的不透明度提高到 85%。在 0.11.0 中，可给这两种说明加 `class: "text-current"`，给直接包含图片或 SVG 的 `CardMedia` 加 `class: "[&>div]:bg-foreground/85!"`。纯装饰性插图应对辅助技术隐藏。
