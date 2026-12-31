use dioxus::prelude::*;
use dioxus_shadcn::{
  Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, DensityProvider, Tabs, TabsContent,
  TabsList, TabsTrigger, TabsVariant, Theme, UiDensity,
};

use crate::Route;
use crate::blocks::BLOCKS;
use crate::catalog::{CATEGORIES, Category, Component};
use crate::examples::{EXAMPLES, FormDraft};
use crate::highlight::highlight_html;
use crate::i18n::{self, SiteLang, use_site_lang};

mod button_playground;
mod theme_preview;

const H1: &str = "text-3xl font-bold tracking-normal";
const H2: &str = "mt-10 border-b border-border pb-2 text-xl font-semibold";
const LEAD: &str = "mt-2 text-lg text-muted-foreground";
const P: &str = "mt-4 leading-7";
const CODE_BLOCK: &str = "max-h-[32rem] overflow-auto rounded-b-md border-t border-border bg-muted p-4 font-mono text-sm data-[site-block-source]:max-h-[44rem]";
const INLINE_CODE: &str = "rounded bg-muted px-1.5 py-0.5 font-mono text-sm";
const DOCS_URL: &str = concat!(env!("CARGO_PKG_REPOSITORY"), "/blob/main/docs/components");

fn find_component(slug: &str) -> Option<(&'static Category, &'static Component)> {
  CATEGORIES.iter().find_map(|category| {
    category
      .components
      .iter()
      .find(|component| component.slug == slug)
      .map(|component| (category, component))
  })
}

// `REFERENCES_EN` / `REFERENCES_ZH` and `BLOCK_REFERENCES_EN` /
// `BLOCK_REFERENCES_ZH`, rendered from Markdown by `build.rs`.
include!(concat!(env!("OUT_DIR"), "/references.rs"));

/// Styles the rendered docs, which arrive as plain HTML elements.
const PROSE: &str = "[&_h2]:mt-10 [&_h2]:border-b [&_h2]:border-border [&_h2]:pb-2 [&_h2]:text-xl [&_h2]:font-semibold [&_h3]:mt-8 [&_h3]:text-lg [&_h3]:font-semibold [&_p]:mt-4 [&_p]:leading-7 [&_ul]:mt-4 [&_ul]:list-disc [&_ul]:ps-6 [&_ol]:mt-4 [&_ol]:list-decimal [&_ol]:ps-6 [&_li]:mt-1.5 [&_li]:leading-7 [&_a]:font-medium [&_a]:underline [&_a]:underline-offset-4 [&_pre]:mt-4 [&_pre]:overflow-x-auto [&_pre]:rounded-md [&_pre]:border [&_pre]:border-border [&_pre]:bg-muted [&_pre]:p-4 [&_pre]:text-sm [&_code]:font-mono [&_code]:text-sm [&_:not(pre)>code]:rounded [&_:not(pre)>code]:bg-muted [&_:not(pre)>code]:px-1.5 [&_:not(pre)>code]:py-0.5 [&_:not(pre)>code]:[overflow-wrap:anywhere] [&_table]:mt-4 [&_table]:w-full [&_table]:text-sm [&_th]:border-b [&_th]:border-border [&_th]:py-2 [&_th]:text-start [&_td]:border-b [&_td]:border-border [&_td]:py-2";

fn with_site_base(html: &str) -> String {
  let base = dioxus::cli_config::base_path().unwrap_or_default();
  let base = base.trim_matches('/');
  let prefix = if base.is_empty() { String::new() } else { format!("/{base}") };
  html.replace("__SITE_BASE__", &prefix)
}

/// A component's rendered reference in `lang`, with links to other component
/// pages rewritten under the site's base path.
pub(crate) fn reference_html(lang: SiteLang, slug: &str) -> Option<String> {
  let table = match lang {
    SiteLang::En => REFERENCES_EN,
    SiteLang::Zh => REFERENCES_ZH,
  };
  let (_, html) = table.iter().find(|(reference, _)| *reference == slug)?;
  Some(with_site_base(html))
}

/// A block's rendered reference in `lang`, with component links rewritten under
/// the site's base path.
pub(crate) fn block_reference_html(lang: SiteLang, slug: &str) -> Option<String> {
  let table = match lang {
    SiteLang::En => BLOCK_REFERENCES_EN,
    SiteLang::Zh => BLOCK_REFERENCES_ZH,
  };
  let (_, html) = table.iter().find(|(reference, _)| *reference == slug)?;
  Some(with_site_base(html))
}

/// The crate version these pages document, such as `0.3.0`.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The version requirement for `Cargo.toml`, such as `0.3`.
fn version_requirement() -> &'static str {
  VERSION.rsplit_once('.').map_or(VERSION, |(requirement, _)| requirement)
}

// A linked Web module can access the clipboard under a strict script policy.
#[cfg(target_arch = "wasm32")]
mod clipboard {
  use wasm_bindgen::prelude::*;

  #[wasm_bindgen(inline_js = r#"
export async function writeClipboard(text) {
  await navigator.clipboard.writeText(text);
}
export function feedbackDelay() {
  return new Promise((resolve) => setTimeout(resolve, 2000));
}
"#)]
  extern "C" {
    #[wasm_bindgen(catch, js_name = writeClipboard)]
    pub(super) async fn write(text: String) -> Result<(), JsValue>;
    #[wasm_bindgen(js_name = feedbackDelay)]
    pub(super) async fn delay();
  }
}

async fn copy_text(text: String, mut result: Signal<Option<bool>>) {
  #[cfg(target_arch = "wasm32")]
  {
    result.set(Some(clipboard::write(text).await.is_ok()));
    clipboard::delay().await;
    result.set(None);
  }
  #[cfg(not(target_arch = "wasm32"))]
  {
    let _ = text;
    result.set(Some(false));
  }
}

/// Copies `text` from the toolbar and announces the result for two seconds.
#[component]
fn CopyButton(text: String, label: String) -> Element {
  let mut result = use_signal(|| None::<bool>);
  let mut pending = use_signal(|| None::<dioxus::core::Task>);
  let zh = use_site_lang()() == SiteLang::Zh;

  rsx! {
    Button {
      class: "absolute end-2 top-2",
      variant: ButtonVariant::Outline,
      size: ButtonSize::Sm,
      "aria-label": "{label}",
      "data-site-copy": "",
      onclick: move |_| {
        if let Some(task) = pending.take() {
          task.cancel();
        }
        result.set(None);
        pending.set(Some(spawn(copy_text(text.clone(), result))));
      },
      {match (result(), zh) {
        (Some(true), true) => "已复制",
        (Some(true), false) => "Copied",
        (Some(false), true) => "复制失败",
        (Some(false), false) => "Failed",
        (None, true) => "复制",
        (None, false) => "Copy",
      }}
    }
    span { class: "sr-only", role: "status",
      if result() == Some(true) {
        if zh { "已复制到剪贴板" } else { "Copied to the clipboard" }
      } else if result() == Some(false) {
        if zh { "复制失败，请选中文本手动复制。" } else { "Copy failed. Select the text and copy it manually." }
      }
    }
  }
}

#[component]
fn CodeBlock(
  code: String,
  #[props(default = "bash".to_string())] lang: String,
  #[props(default)] copy_label: Option<String>,
  #[props(extends = GlobalAttributes, extends = pre)] attributes: Vec<Attribute>,
) -> Element {
  let zh = use_site_lang()() == SiteLang::Zh;
  let highlighted = highlight_html(&code, &lang);
  let label = copy_label.unwrap_or_else(|| if zh { "复制代码" } else { "Copy code" }.to_string());

  rsx! {
    div { class: "mt-4 rounded-md border border-border",
      div { class: "flex min-h-12 flex-wrap items-center justify-between gap-1 py-2 ps-4 pe-2 [&>button]:static",
        span { class: "font-mono text-xs font-medium text-muted-foreground", "{lang}" }
        CopyButton { text: code, label }
      }
      pre { class: CODE_BLOCK, tabindex: "0", ..attributes,
        code { class: "language-{lang}", dangerous_inner_html: highlighted }
      }
    }
  }
}

#[component]
pub fn Home() -> Element {
  let lang = use_site_lang()();
  let zh = lang == SiteLang::Zh;

  rsx! {
    article { class: "wrap-anywhere", "data-site-page": "home",
      div { class: "grid grid-cols-1 items-center gap-6 pb-4 min-[56rem]:grid-cols-[0.94fr_1.06fr] lg:gap-8 lg:py-4",
        div { class: "mx-auto w-full max-w-xl",
          h1 { class: "text-[clamp(2.25rem,9vw,3.75rem)] leading-[1.08] font-bold tracking-[-0.03em] min-[56rem]:text-[clamp(3rem,5.3vw,3.75rem)]", "dioxus-shadcn" }
          p { class: "mt-4 max-w-md text-base leading-relaxed text-muted-foreground sm:text-lg",
            if zh {
              "为 Dioxus 0.7 打造的 Rust 组件库。按需引入组件或拷贝源码，用 Tailwind CSS v4 定制样式。"
            } else {
              "Rust components for Dioxus 0.7. Enable just the Cargo features you need, or copy the source and style it with Tailwind CSS v4."
            }
          }
          div { class: "mt-6 flex flex-wrap gap-2 sm:gap-3",
            Link {
              class: "inline-flex min-h-11 items-center rounded-lg bg-primary px-4 text-sm font-semibold text-primary-foreground shadow-sm hover:underline sm:px-5",
              to: Route::GettingStarted {},
              if zh { "快速开始" } else { "Get started" }
            }
            a {
              class: "inline-flex min-h-11 items-center gap-2 rounded-lg border border-input px-4 text-sm font-medium hover:bg-accent hover:text-accent-foreground sm:px-5",
              href: "#catalog",
              onclick: move |event| {
                event.prevent_default();
                #[cfg(target_arch = "wasm32")]
                crate::jump_to("catalog");
              },
              svg { class: "hidden size-4 sm:block", view_box: "0 0 16 16", fill: "currentColor", "aria-hidden": "true",
                path { d: "M1 1h6v6H1zM9 1h6v6H9zM1 9h6v6H1zM9 9h6v6H9z" }
              }
              if zh { "浏览组件" } else { "Browse components" }
            }
          }
        }
        section { class: "mx-auto w-full max-w-xl", "data-dxui-surface": "raised",
          h2 { class: "sr-only", if zh { "交互示例" } else { "Live example" } }
          div { class: "site-sample relative px-2 py-6 sm:px-[11%] sm:py-10",
            div { class: "absolute inset-0", "aria-hidden": "true" }
            div { class: "relative", crate::settings::NotificationSettings { zh } }
          }
          ThemeShortcuts {}
        }
      }
      div { class: "flex flex-wrap items-center justify-between gap-2 border-y border-border py-3",
        details { class: "min-w-0 open:w-full", "data-example-cargo": "",
          summary { class: "flex min-h-10 w-fit cursor-pointer list-none items-center gap-2 text-sm font-medium hover:underline",
            svg { class: "size-5 shrink-0", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.8", "aria-hidden": "true",
              path { d: "m7 6-6 6 6 6m10-12 6 6-6 6M14 3l-4 18" }
            }
            if zh { "查看通知设置的源码和安装步骤" } else { "View source and install this example" }
          }
          SettingsSetup {}
        }
        nav { class: "flex flex-wrap items-center gap-x-5 text-sm",
          "aria-label": if zh { "常见任务" } else { "Common tasks" },
          for (label, route) in [
            (if zh { "构建表单" } else { "Build a form" }, Route::ComponentPage { slug: "field".into() }),
            (if zh { "打开对话框" } else { "Open a dialog" }, Route::ComponentPage { slug: "dialog".into() }),
            (if zh { "展示数据" } else { "Display data" }, Route::ComponentPage { slug: "data-table".into() }),
            (if zh { "完整设置页" } else { "Settings block" }, Route::BlockPage { slug: "settings".into() }),
            (if zh { "全部区块" } else { "All blocks" }, Route::Blocks {}),
          ] {
            Link { class: "inline-flex min-h-9 items-center font-medium text-muted-foreground hover:text-foreground hover:underline", to: route, "{label}" }
          }
        }
      }
      crate::gallery::Gallery {}
    }
  }
}

#[component]
fn ThemeShortcuts() -> Element {
  let zh = use_site_lang()() == SiteLang::Zh;
  let mut theme = use_context::<Signal<Theme>>();
  let label = if zh { "切换主题" } else { "Try a theme" };
  rsx! {
    div { class: "mt-2 flex flex-wrap items-center justify-center gap-x-1 sm:gap-x-2", role: "group", "aria-label": label,
      span { class: "text-sm text-muted-foreground", "{label}" }
      for preset in crate::themes::THEMES.iter().filter(|p| matches!(p.name, "dracula" | "emerald" | "nord" | "sunset" | "valentine")) {
        button {
          key: "{preset.name}",
          class: "grid size-9 place-items-center rounded-full hover:bg-muted focus-visible:outline-2 aria-pressed:ring-2 aria-pressed:ring-foreground",
          r#type: "button",
          title: preset.title,
          "aria-label": preset.title,
          "aria-pressed": if theme().as_str() == preset.name { "true" } else { "false" },
          onclick: move |_| theme.set(Theme::parse(preset.name)),
          span {
            class: "size-6 rounded-full border border-foreground/20 bg-[linear-gradient(135deg,var(--primary)_50%,var(--background)_50%)]",
            "data-theme": preset.name,
          }
        }
      }
    }
  }
}

#[component]
pub fn GettingStarted() -> Element {
  let zh = use_site_lang()() == SiteLang::Zh;

  rsx! {
    article { class: "wrap-anywhere", "data-site-page": "getting-started",
      h1 { class: H1, if zh { "安装指南" } else { "Installation" } }
      p { class: LEAD,
        if zh {
          "支持「源码拷贝模式」与「Crate 依赖模式」两种接入方式。"
        } else {
          "Use the components as copied source or as a crate dependency."
        }
      }
      h2 { class: H2, if zh { "源码拷贝模式（Source-copy）" } else { "Source-copy mode" } }
      if zh {
        p { class: P,
          "使用 CLI 初始化 Tailwind CSS 输入样式表，并将组件源码拷贝到项目的 "
          code { class: INLINE_CODE, "src/components/ui" }
          " 目录。0.11.0 版 CLI 生成的代码需要在应用的 Cargo.toml 中设置 "
          code { class: INLINE_CODE, "edition = \"2024\"" }
          "。0.12 版 CLI 新生成的组件也支持 2021 版。"
        }
      } else {
        p { class: P,
          "The CLI writes the Tailwind input stylesheet and copies component source into "
          code { class: INLINE_CODE, "src/components/ui" }
          ". Source copied by CLI 0.11.0 requires "
          code { class: INLINE_CODE, "edition = \"2024\"" }
          " in your app’s Cargo.toml. Fresh copies from CLI 0.12 also support edition 2021."
        }
      }
      CodeBlock {
        code: format!("cargo install dioxus-shadcn-cli --version \"{}\"\n\ndxui init\ndxui add button dialog", version_requirement())
      }
      if zh {
        p { class: P,
          code { class: INLINE_CODE, "dxui add" }
          " 默认保留已存在的本地修改；如需覆盖已生成的组件文件，请传入 "
          code { class: INLINE_CODE, "--overwrite" }
          "。"
        }
      } else {
        p { class: P,
          code { class: INLINE_CODE, "dxui add" }
          " keeps existing files; pass "
          code { class: INLINE_CODE, "--overwrite" }
          " to replace a previously generated component."
        }
      }
      h2 { class: H2, if zh { "Crate 依赖模式" } else { "Crate mode" } }
      p { class: P,
        if zh {
          "按需开启对应组件的 Cargo feature，未开启的组件不会进入最终编译产物："
        } else {
          "Enable one feature per component:"
        }
      }
      CodeBlock {
        lang: "toml".to_string(),
        code: format!(
          "[dependencies]\ndioxus-shadcn = {{ version = \"{}\", default-features = false, features = [\"button\", \"dialog\"] }}",
          version_requirement()
        )
      }
      CodeBlock {
        lang: "rust".to_string(),
        code: "use dioxus_shadcn::{Button, ButtonVariant};".to_string(),
      }
      h2 { class: H2, if zh { "样式表与令牌扫描" } else { "Stylesheet" } }
      p { class: P,
        if zh {
          "dxui init 自动识别安装模式。0.12 版 CLI 也可显式选择模式。用 dxui init --copy 离线创建本地模块，或用 dxui init --crate 检查当前应用的依赖并刷新扫描路径。两者都保留已有副本。"
        } else {
          "Run dxui init to detect the mode. CLI 0.12 also supports dxui init --copy for offline setup and dxui init --crate to check the app dependency and refresh the scan. Both preserve local copies."
        }
      }
      if zh {
        p { class: P,
          code { class: INLINE_CODE, "dxui init" }
          " 会生成包含全部语义化颜色令牌的 Tailwind CSS v4 输入文件 "
          code { class: INLINE_CODE, "assets/dioxus-shadcn.css" }
          "。Crate 依赖模式同样需要该令牌表：可直接运行 "
          code { class: INLINE_CODE, "dxui init" }
          " 或将令牌块复制到你的输入样式表中交由构建管线编译。"
        }
        p { class: P,
          "在 Crate 模式下，由于 Tailwind 仅生成扫描源码中出现过的工具类，需在导入语句后添加指向 crate 源码目录的 "
          code { class: INLINE_CODE, "@source" }
          " 指令。已依赖该 crate 的项目中运行 "
          code { class: INLINE_CODE, "dxui init" }
          " 会自动通过 "
          code { class: INLINE_CODE, "cargo metadata" }
          " 写入对应版本路径；升级 crate 版本后重新运行一次 "
          code { class: INLINE_CODE, "dxui init" }
          " 即可更新："
        }
      } else {
        p { class: P,
          code { class: INLINE_CODE, "dxui init" }
          " writes "
          code { class: INLINE_CODE, "assets/dioxus-shadcn.css" }
          ", a Tailwind CSS v4 input with the semantic color tokens. Crate-mode apps need it too: run "
          code { class: INLINE_CODE, "dxui init" }
          " or copy the token blocks into your own input, and let your build compile it."
        }
        p { class: P,
          "Crate mode also needs an "
          code { class: INLINE_CODE, "@source" }
          " line for the crate's source after the import, since Tailwind generates only the classes it finds in scanned files. In an app that depends on the crate, "
          code { class: INLINE_CODE, "dxui init" }
          " writes it from "
          code { class: INLINE_CODE, "cargo metadata" }
          ". The path names one version, so run "
          code { class: INLINE_CODE, "dxui init" }
          " again after upgrading the crate:"
        }
      }
      CodeBlock {
        lang: "css".to_string(),
        code: format!("@import \"tailwindcss\";\n@source \"/path/to/dioxus-shadcn-{VERSION}/src\";"),
      }
      p { class: P,
        if zh {
          "先用 cargo fetch 准备依赖，再运行 dxui init --crate --scoped，只扫描默认构建需要的组件和辅助模块。按提示移除旧的整库扫描行，修改特性或升级后重复这两步。非默认构建请用 dxui init --crate 恢复整库扫描。"
        } else {
          "For smaller CSS in the default build, run cargo fetch and then dxui init --crate --scoped. Remove the old library scan line if prompted. Repeat both steps after feature or version changes. Use dxui init --crate for non-default builds."
        }
      }
      p { class: P,
        if zh {
          "用 dxui doctor 只读检查组件、依赖和扫描路径。请先准备好 Cargo.lock 和本地依赖缓存。"
        } else {
          "Run dxui doctor to check modules, dependencies and scan paths without editing files. Prepare Cargo.lock and cache the dependencies first."
        }
      }
      h2 { class: H2, if zh { "运行 Web 示例" } else { "Run a Web example" } }
      p { class: P,
        if zh {
          "从一个空的 Rust 二进制项目开始，安装上方的 CLI。在示例下展开「示例依赖」，将依赖和下方的 Web 特性合并到 Cargo.toml。把「代码」和示例的 Web 入口一起放进 src/main.rs。"
        } else {
          "Start in a fresh Rust binary project with the CLI installed. Merge the example’s Dependencies and the Web feature below into Cargo.toml. Paste the Code tab and its Web entry point into src/main.rs."
        }
      }
      div { "data-guide-web-feature": "",
        CodeBlock { lang: "toml", code: "[features]\nweb = [\"dioxus/web\"]" }
      }
      p { class: P,
        if zh {
          "Crate 模式下先保存依赖，再运行 dxui init。源码模式下运行示例给出的 dxui init 和 dxui add。最后在项目根目录编译样式并启动 Web 应用。需要 Dioxus CLI 0.7 和 Node.js。"
        } else {
          "In crate mode run dxui init after saving dependencies. In source mode run the example’s dxui init and dxui add. Then build the stylesheet and run the app from the project root with Dioxus CLI 0.7 and Node.js."
        }
      }
      CodeBlock {
        code: "npm install -D tailwindcss@4 @tailwindcss/cli@4\nnpx @tailwindcss/cli -i assets/dioxus-shadcn.css -o assets/app.css\ndx serve --web"
      }
      if zh {
        p { class: P,
          "接下来可继续阅读 "
          Link { class: "font-medium underline underline-offset-4", to: Route::Theming {}, "主题定制" }
          "。"
        }
      } else {
        p { class: P,
          "Continue with "
          Link { class: "font-medium underline underline-offset-4", to: Route::Theming {}, "Theming" }
          "."
        }
      }
    }
  }
}

#[component]
pub fn Theming() -> Element {
  let zh = use_site_lang()() == SiteLang::Zh;
  let mut palette = use_signal(|| theme_preview::Palette::new("nord"));

  rsx! {
    article { "data-site-page": "theming", class: "wrap-anywhere",
      h1 { class: H1, if zh { "主题定制" } else { "Theming" } }
      p { class: LEAD,
        if zh {
          "在同一张表单上试用 33 套主题。调整只影响预览，切换主题会保留填写的内容。"
        } else {
          "Try 33 presets on one form. Your edits stay in place and the rest of the site keeps its theme."
        }
      }
      theme_preview::ThemePreview { zh, palette }
      h2 { class: H2, if zh { "语义化颜色令牌" } else { "Tokens" } }
      if zh {
        p { class: P,
          "生成的样式表在 "
          code { class: INLINE_CODE, ":root" }
          " 与 "
          code { class: INLINE_CODE, ".dark" }
          " 中定义全部语义化变量，并通过 "
          code { class: INLINE_CODE, "@theme inline" }
          " 映射为 Tailwind 颜色工具类，因此 "
          code { class: INLINE_CODE, "bg-primary" }
          " 与 "
          code { class: INLINE_CODE, "text-muted-foreground" }
          " 在你的业务标记中也同样开箱即用。"
        }
      } else {
        p { class: P,
          "The generated stylesheet defines the tokens in "
          code { class: INLINE_CODE, ":root" }
          " and "
          code { class: INLINE_CODE, ".dark" }
          ", and "
          code { class: INLINE_CODE, "@theme inline" }
          " maps each one to a Tailwind color, so "
          code { class: INLINE_CODE, "bg-primary" }
          " and "
          code { class: INLINE_CODE, "text-muted-foreground" }
          " work in your own markup too."
        }
      }
      ul { class: "mt-4 flex flex-wrap gap-2",
        for token in [
          "background", "foreground", "card", "popover", "primary", "secondary", "muted",
          "accent", "destructive", "success", "warning", "info", "border", "input", "ring",
          "chart-1", "sidebar", "radius",
        ] {
          li { key: "{token}", Badge { variant: BadgeVariant::Outline, "--{token}" } }
        }
      }
      h2 { class: H2, if zh { "品牌色定制" } else { "Rebrand" } }
      p { class: P,
        if zh {
          "在浅色与深色主题中覆盖你需要定制的品牌令牌，例如切换为蓝色品牌主色："
        } else {
          "Set the tokens you want to change in both themes, for example a blue brand:"
        }
      }
      CodeBlock {
        lang: "css".to_string(),
        code: ":root {\n  --primary: oklch(0.546 0.245 262.881);\n  --primary-foreground: oklch(0.985 0 0);\n  --ring: oklch(0.546 0.245 262.881);\n}\n\n.dark {\n  --primary: oklch(0.623 0.214 259.815);\n  --ring: oklch(0.623 0.214 259.815);\n}"
          .to_string()
      }
      h2 { class: H2, if zh { "33 套预设主题" } else { "Theme presets" } }
      if zh {
        p { class: P,
          "CLI 内置移植自 daisyUI 的 33 套预设主题，且每一组文本对比度均通过 WCAG AA 无障碍校验。运行 "
          code { class: INLINE_CODE, "dxui theme add" }
          " 即可将所选预设追加到样式表；每套预设对应一条 "
          code { class: INLINE_CODE, "[data-theme]" }
          " 规则，可在任意子树或根节点上生效。"
          code { class: INLINE_CODE, "ThemeController" }
          " 默认跟随系统浅色/深色偏好并自动持久化记忆用户选择，本站顶栏的主题选择器即基于它实现。"
        }
      } else {
        p { class: P,
          "The CLI ships 33 presets ported from daisyUI, with every text color checked against WCAG AA. "
          code { class: INLINE_CODE, "dxui theme add" }
          " appends them to the stylesheet; each is one "
          code { class: INLINE_CODE, "[data-theme]" }
          " rule, so setting the attribute themes that element's subtree. "
          code { class: INLINE_CODE, "ThemeController" }
          " sets it on the page root, follows the system's light or dark scheme by default, and remembers the choice; this site's header menu uses it."
        }
      }
      CodeBlock { code: "dxui theme add nord dracula".to_string() }
      CodeBlock {
        lang: "rust".to_string(),
        code: "// main.rs\nlet mut theme = use_signal(|| Theme::System);\nrsx! {\n  ThemeController { theme: theme(), on_theme_change: move |stored| theme.set(stored) }\n  // theme.set(Theme::Preset(\"nord\".into())) from any control\n  App {}\n}"
          .to_string()
      }
      ul { class: "mt-4 grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3", "data-site-presets": "",
        for theme in crate::themes::THEMES {
          li {
            key: "{theme.name}",
            "data-theme": theme.name,
            class: "rounded-lg border border-border bg-background p-4 text-foreground",
            div { class: "flex flex-wrap items-baseline justify-between gap-2",
              h3 {
                button {
                  class: "min-h-9 font-semibold underline decoration-current/40 underline-offset-4 hover:decoration-current",
                  r#type: "button",
                  "aria-label": if zh { "预览 {theme.title}" } else { "Preview {theme.title}" },
                  onclick: move |_| {
                    palette.set(theme_preview::Palette::new(theme.name));
                    #[cfg(target_arch = "wasm32")]
                    crate::focus_section("preview-preset");
                  },
                  "{theme.title}"
                }
              }
              span { class: "text-xs text-muted-foreground",
                if theme.dark {
                  if zh { "深色" } else { "dark" }
                } else {
                  if zh { "浅色" } else { "light" }
                }
              }
            }
            div { class: "mt-3 flex gap-1", "aria-hidden": "true",
              for swatch in ["bg-primary", "bg-secondary", "bg-chart-3", "bg-muted", "bg-destructive", "bg-success", "bg-warning", "bg-info"] {
                span { key: "{swatch}", class: "h-6 flex-1 rounded-sm border border-border {swatch}" }
              }
            }
            div { class: "mt-3 flex flex-wrap items-center gap-2",
              span { class: "rounded-md bg-primary px-2 py-1 text-xs font-medium text-primary-foreground",
                if zh { "主色" } else { "Primary" }
              }
              span { class: "rounded-md bg-secondary px-2 py-1 text-xs font-medium text-secondary-foreground",
                if zh { "次色" } else { "Secondary" }
              }
            }
            code { class: "mt-3 block text-xs text-muted-foreground", "dxui theme add {theme.name}" }
          }
        }
      }
      h2 { class: H2, if zh { "深色模式" } else { "Dark theme" } }
      if zh {
        p { class: P,
          "深色模式采用显式开启设计：在根节点或祖先容器上添加 "
          code { class: INLINE_CODE, "dark" }
          " 类名即可切换全部语义令牌，同时不会篡改你显式编写的调色板工具类："
        }
      } else {
        p { class: P,
          "The dark theme is opt-in. Add the "
          code { class: INLINE_CODE, "dark" }
          " class to an ancestor, usually the app root. It redefines only the tokens, so your own palette classes keep their colors. The toggle in this site's header does the same."
        }
      }
      CodeBlock {
        lang: "rust".to_string(),
        code: "div { class: \"dark min-h-screen bg-background text-foreground\", App {} }".to_string()
      }
    }
  }
}

#[component]
pub fn ComponentPage(slug: String) -> Element {
  let lang = use_site_lang()();
  let zh = lang == SiteLang::Zh;
  let Some((category, component)) = find_component(&slug) else {
    return rsx! { NotFoundContent { path: format!("/components/{slug}") } };
  };

  let examples = EXAMPLES.iter().enumerate().filter(|(_, example)| example.slug == component.slug);
  let reference = reference_html(lang, component.slug);
  let has_behavior = reference.as_ref().is_some_and(|html| html.contains(r#"id="keyboard""#));
  let related = BLOCKS
    .iter()
    .filter(|block| {
      crate::examples::BLOCK_COMPONENTS
        .iter()
        .any(|(name, components)| *name == block.slug && components.contains(&component.slug))
    })
    .collect::<Vec<_>>();

  rsx! {
    article { "data-site-page": "component", "data-component": component.slug,
      div { class: "flex flex-wrap items-start justify-between gap-4",
        div { class: "min-w-0 flex-[1_1_19rem]",
          p { class: "mb-1 text-sm font-medium text-muted-foreground",
            "{i18n::category_label(lang, category.id, category.label)}"
          }
          h1 { class: "text-3xl font-semibold tracking-tight wrap-anywhere @max-[12em]/site:text-2xl sm:text-4xl",
            "{i18n::component_title(lang, component.slug, component.title)}"
          }
          p { class: "mt-2 text-base leading-relaxed text-muted-foreground", "{i18n::component_description(lang, component.slug, component.description)}" }
        }
        div { class: "flex flex-wrap items-center gap-3 text-sm text-muted-foreground",
          span { if zh { "示例接入方式" } else { "Example setup" } }
          InstallPicker {}
        }
      }
      nav { class: "mt-2 flex flex-wrap gap-x-4 border-b border-border pb-2 text-sm font-medium text-muted-foreground sm:mt-3 sm:gap-x-5 sm:pb-3",
        "aria-label": if zh { "本页目录" } else { "On this page" },
        for (id, label, show) in [
          ("install", if zh { "单独安装" } else { "Install" }, true),
          ("api", "API", true),
          ("keyboard", if zh { "交互与键盘" } else { "Keyboard" }, has_behavior),
          ("accessibility", if zh { "无障碍" } else { "Accessibility" }, true),
          ("related", if zh { "相关区块" } else { "Related blocks" }, !related.is_empty()),
        ] {
          if show {
            a {
              class: "inline-flex min-h-9 items-center hover:text-foreground hover:underline",
              href: "#{id}",
              onclick: move |event| {
                event.prevent_default();
                #[cfg(target_arch = "wasm32")]
                crate::jump_to(id);
              },
              "{label}"
            }
          }
        }
      }
      if component.slug == "button" {
        button_playground::ButtonPlayground { zh }
      }
      h2 { class: "sr-only", if zh { "交互示例" } else { "Examples" } }
      for (index, example) in examples {
        ExampleCard { key: "{example.module}", index }
      }
      section { "data-site-install": "",
        h2 { id: "install", tabindex: "-1", class: "{H2} scroll-mt-16",
          if zh { "单独安装 {component.title}" } else { "Install {component.title} alone" }
        }
        p { class: P,
          if zh { "如需运行完整示例，请使用对应预览下方的依赖。单独使用组件时可选择以下任一方式。" }
          else { "For a full example, use the dependencies under its preview. For just this component, choose either method below." }
        }
        CodeBlock { code: "dxui add {component.slug}" }
        CodeBlock {
          lang: "toml".to_string(),
          code: format!(
            "dioxus-shadcn = {{ version = \"{}\", default-features = false, features = [\"{}\"] }}",
            version_requirement(),
            component.feature
          )
        }
      }
      if let Some(reference) = reference {
        div { class: "{PROSE} wrap-anywhere [&_h2]:scroll-mt-16", "data-site-reference": "", dangerous_inner_html: reference }
      }
      if !related.is_empty() {
        h2 { id: "related", tabindex: "-1", class: "{H2} scroll-mt-16",
          if zh { "相关区块" } else { "Related blocks" }
        }
        ul { class: "mt-3 flex flex-wrap gap-x-5 gap-y-2 text-sm",
          for block in related {
            li {
              Link { class: "font-medium underline underline-offset-4", to: Route::BlockPage { slug: block.slug.into() },
                "{i18n::block_title(lang, block.slug, block.title)}"
              }
            }
          }
        }
      }
      p { class: "mt-10 text-sm text-muted-foreground",
        a {
          class: "font-medium underline underline-offset-4",
          href: "{DOCS_URL}/{component.slug}.md",
          if zh { "在 GitHub 上查看此组件源码文档" } else { "View this page on GitHub" }
        }
      }
    }
  }
}

/// The blocks (RFC 0073), each with its add command.
#[component]
pub fn Blocks() -> Element {
  let lang = use_site_lang()();
  let zh = lang == SiteLang::Zh;

  rsx! {
    article { "data-site-page": "blocks",
      h1 { class: H1, if zh { "页面区块（Blocks）" } else { "Blocks" } }
      p { class: LEAD,
        if zh {
          "由基础组件搭建的完整业务界面，执行命令即可连同依赖组件一并拷贝到你的应用中。"
        } else {
          "Whole screens built from the components, copied into your app with their components."
        }
      }
      CodeBlock { code: "dxui list blocks\ndxui add dashboard" }
      ul { class: "mt-8 grid gap-4 sm:grid-cols-2",
        for block in BLOCKS {
          li { key: "{block.slug}", class: "rounded-lg border border-border p-4",
            Link {
              class: "font-semibold underline-offset-4 hover:underline",
              to: Route::BlockPage { slug: block.slug.to_string() },
              "{i18n::block_title(lang, block.slug, block.title)}"
            }
            p { class: "mt-1 text-sm text-muted-foreground",
              "{i18n::block_description(lang, block.slug, block.description)}"
            }
            code { class: "{INLINE_CODE} mt-3 inline-block", "dxui add {block.slug}" }
          }
        }
      }
    }
  }
}

/// One block: its add command, a full-width preview or its source, and its
/// docs page.
#[component]
pub fn BlockPage(slug: String) -> Element {
  let lang = use_site_lang()();
  let zh = lang == SiteLang::Zh;
  let Some(block) = BLOCKS.iter().find(|block| block.slug == slug) else {
    return rsx! { NotFoundContent { path: format!("/blocks/{slug}") } };
  };
  let reference = block_reference_html(lang, block.slug);
  let display_title = i18n::block_title(lang, block.slug, block.title);

  rsx! {
    article { "data-site-page": "block", "data-block": block.slug,
      p { class: "text-sm text-muted-foreground", if zh { "页面区块" } else { "Blocks" } }
      h1 { class: "{H1} mt-1", "{display_title}" }
      p { class: LEAD, "{i18n::block_description(lang, block.slug, block.description)}" }
      CodeBlock { code: format!("dxui add {}", block.slug) }
      Tabs { class: "mt-8", default_value: "preview",
        TabsList {
          "aria-label": if zh {
            format!("{display_title} 区块切换")
          } else {
            format!("{} block", block.title)
          },
          TabsTrigger { value: "preview", if zh { "实时预览" } else { "Preview" } }
          TabsTrigger { value: "code", if zh { "源码" } else { "Code" } }
        }
        TabsContent { value: "preview",
          // The transform makes the frame the containing block of the
          // block's fixed parts, such as the off-canvas sidebar.
          div {
            class: "h-[44rem] overflow-auto rounded-lg border border-border [transform:translateZ(0)]",
            tabindex: "0",
            "aria-label": if zh {
              format!("{display_title} 预览")
            } else {
              format!("{} preview", block.title)
            },
            "data-site-block-preview": "",
            onfocusin: move |_| {
              #[cfg(target_arch = "wasm32")]
              crate::reveal_preview_field();
            },
            BlockRender { slug: block.slug }
          }
        }
        TabsContent { value: "code",
          CodeBlock {
            code: block.source,
            lang: "rust",
            "data-site-block-source": "",
            copy_label: if zh {
              format!("复制 {} 源码", block.title)
            } else {
              format!("Copy {} source", block.title)
            },
          }
        }
      }
      if let Some(reference) = reference {
        div { class: PROSE, "data-site-reference": "", dangerous_inner_html: reference }
      }
    }
  }
}

/// Renders a block in its own scope, so its hooks belong to it.
#[component]
fn BlockRender(slug: &'static str) -> Element {
  match BLOCKS.iter().find(|block| block.slug == slug) {
    Some(block) => (block.render)(),
    None => rsx! {},
  }
}

#[derive(Clone, Copy, PartialEq)]
pub enum InstallMode {
  Crate,
  Source,
}

#[component]
fn InstallPicker() -> Element {
  let zh = use_site_lang()() == SiteLang::Zh;
  let mut mode = use_context::<Signal<InstallMode>>();
  rsx! {
    div {
      class: "inline-flex max-w-full flex-wrap rounded-md border border-border p-0.5 text-xs font-medium [&>button]:flex-auto",
      role: "group",
      "aria-label": if zh { "示例接入方式" } else { "Example installation" },
      for (value, key, label) in [
        (InstallMode::Crate, "crate", "Crate"),
        (InstallMode::Source, "source", if zh { "拷贝源码" } else { "Source copy" }),
      ] {
        button {
          key: "{key}",
          r#type: "button",
          class: if mode() == value {
            "min-h-9 rounded-sm bg-foreground px-3 text-background"
          } else {
            "min-h-9 rounded-sm px-3 text-muted-foreground hover:bg-muted hover:text-foreground"
          },
          "data-example-mode": key,
          "aria-pressed": if mode() == value { "true" } else { "false" },
          onclick: move |_| mode.set(value),
          "{label}"
        }
      }
    }
  }
}

#[component]
fn SettingsSetup() -> Element {
  let zh = use_site_lang()() == SiteLang::Zh;
  let local = use_context::<Signal<InstallMode>>()() == InstallMode::Source;
  let version = version_requirement();
  let features = crate::examples::SETTINGS_FEATURES;
  let install = if local {
    format!(
      "cargo add serde@1\ncargo add --target 'cfg(target_arch = \"wasm32\")' serde_json@1 wasm-bindgen@0.2\ndxui init\ndxui add {}",
      features.join(" ")
    )
  } else {
    format!(
      "cargo add dioxus-shadcn@{version} --no-default-features --features {}\ndxui init",
      features.join(",")
    )
  };
  let commands = format!(
    "cargo install dioxus-shadcn-cli --version {version}\ncargo add dioxus@0.7 --features web\n{install}"
  );
  let source = format!(
    r#"{}
fn main() {{
  dioxus::launch(|| rsx! {{
    document::Stylesheet {{ href: asset!("/assets/app.css") }}
    div {{ "data-dxui-surface": "raised", NotificationSettings {{ zh: {zh} }} }}
  }});
}}"#,
    crate::examples::settings_source(local)
  );
  rsx! {
    div { class: "border-t border-border py-4 sm:px-4",
      InstallPicker {}
      p { class: "mt-4 text-sm",
        if zh { "在新建的 Rust 二进制项目中运行以下命令。" } else { "Run in a new Rust binary project." }
      }
      CodeBlock { code: commands }
      p { class: "mt-4 text-sm",
        if zh { "替换 src/main.rs，然后按" } else { "Replace src/main.rs and follow the " }
        Link { class: "underline underline-offset-4", to: Route::GettingStarted {},
          if zh { "安装指南编译样式并启动 Web 应用" } else { "guide to build the CSS and launch the Web app" }
        }
      }
      CodeBlock { code: source, lang: "rust" }
    }
  }
}

/// One example: its live preview, or its source on the Code tab.
#[component]
fn ExampleCard(index: usize) -> Element {
  let lang = use_site_lang()();
  let zh = lang == SiteLang::Zh;
  let mut density = use_signal(|| UiDensity::Comfortable);
  let mode = use_context::<Signal<InstallMode>>();
  let Some(example) = EXAMPLES.get(index) else {
    return rsx! {};
  };
  let shown_title = i18n::example_title(lang, example.title);
  let local = mode() == InstallMode::Source;
  let commands = format!("dxui init\ndxui add {}", example.features.join(" "));
  let demo_zh = zh && example.bilingual;
  let draft = use_hook(|| FormDraft::new(example.module));
  let manifest = example.manifest((!local).then_some(version_requirement()));
  let source = if local { example.local_source() } else { example.source.to_string() };

  rsx! {
    section { class: "@container/example mt-5 sm:mt-7", "data-site-example": example.title,
      "data-example-module": example.module,
      "data-example-features": example.features.join(","),
      Tabs { variant: TabsVariant::Underline, default_value: "preview",
        div { class: "flex flex-wrap items-center gap-x-1 gap-y-2 @[36rem]/example:gap-x-6",
          h3 { class: "w-full text-lg font-semibold tracking-tight @[36rem]/example:me-auto @[36rem]/example:w-auto", "{shown_title}" }
          TabsList {
            class: "gap-2 border-b-0 sm:gap-4",
            "aria-label": if zh {
              format!("{shown_title} 示例")
            } else {
              format!("{} example", example.title)
            },
            TabsTrigger { value: "preview", if zh { "预览" } else { "Preview" } }
            TabsTrigger { value: "code", if zh { "代码" } else { "Code" } }
          }
          if !crate::examples::FIXED_DENSITY.contains(&example.module) {
            div {
              class: "ms-auto inline-flex max-w-full flex-wrap items-center justify-center rounded-lg bg-muted p-0.5 text-xs @[36rem]/example:ms-0",
              role: "group",
              "aria-label": if zh {
                format!("{shown_title} 密度")
              } else {
                format!("{} density", example.title)
              },
              "data-site-density-controls": "",
              for (value, label_en, label_zh) in [
                (UiDensity::Compact, "Compact", "紧凑"),
                (UiDensity::Comfortable, "Default", "默认"),
                (UiDensity::Touch, "Touch", "触控"),
              ] {
                button {
                  key: "{label_en}",
                  r#type: "button",
                  class: if density() == value {
                    "min-h-8 rounded-md bg-background px-1.5 py-1 font-medium text-foreground shadow-sm sm:px-2"
                  } else {
                    "min-h-8 rounded-md px-1.5 py-1 font-medium text-muted-foreground hover:text-foreground sm:px-2"
                  },
                  "aria-pressed": if density() == value { "true" } else { "false" },
                  onclick: move |_| density.set(value),
                  if zh { "{label_zh}" } else { "{label_en}" }
                }
              }
            }
          }
        }
        TabsContent {
          value: "preview",
          class: "grid min-h-32 grid-cols-1 items-center rounded-xl border border-border px-3 py-6 sm:min-h-40 sm:p-7",
          div { "data-site-example-preview": "",
            onfocusin: move |_| {
              #[cfg(target_arch = "wasm32")]
              crate::reveal_preview_field();
            },
            DensityProvider { density: density(), ExampleRender { index, zh: demo_zh, draft } }
          }
          if let Some(form) = draft {
            div { class: "mt-5 flex flex-wrap items-center justify-between gap-2 border-t border-border pt-3",
              p { class: "min-w-0 flex-1 basis-48 text-sm text-muted-foreground wrap-anywhere",
                if zh { "下方「示例依赖」中的 Web 入口会包含当前表单内容。" }
                else { "The Web entry point under Dependencies includes your current form values." }
              }
              Button { variant: ButtonVariant::Ghost, size: ButtonSize::Sm, class: "min-h-10",
                onclick: move |_| form.reset(),
                if zh { "重置" } else { "Reset" }
              }
            }
          }
        }
        TabsContent { value: "code",
          CodeBlock {
            code: source,
            lang: "rust",
            "data-site-example-source": "",
            copy_label: if zh {
              format!("复制 {} 源码", shown_title)
            } else {
              format!("Copy {} source", example.title)
            },
          }
        }
      }
      details {
        class: "group mt-1 rounded-lg text-sm open:ring-1 open:ring-border",
        "data-example-cargo": "",
        summary {
          class: "grid min-h-11 cursor-pointer list-none grid-cols-[auto_minmax(0,1fr)] items-center gap-x-1 gap-y-0.5 rounded-md px-1 py-2 hover:bg-muted focus-visible:outline-2 focus-visible:outline-[color:var(--dxui-focus,var(--foreground))] @[16em]/example:flex @[16em]/example:gap-3 @[16em]/example:px-2",
          svg {
            view_box: "0 0 16 16",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.5",
            class: "size-4 shrink-0 group-open:rotate-90",
            "aria-hidden": "true",
            path { d: "m6 3 5 5-5 5" }
          }
          span { class: "shrink-0 font-medium wrap-anywhere",
            if zh { "示例依赖" } else { "Dependencies" }
          }
          code { class: "col-start-2 min-w-0 text-xs leading-5 text-muted-foreground [overflow-wrap:anywhere]",
            {example.features.join(", ")}
          }
        }
        if local {
          div { class: "relative border-t border-border", "data-example-commands": "",
            div { class: "flex min-h-12 items-center ps-4 pe-24 text-xs leading-5",
              Link { class: "font-medium underline underline-offset-4", to: Route::GettingStarted {},
                if zh { "安装 CLI 并配置样式" } else { "Install the CLI and set up styles" }
              }
            }
            CopyButton {
              text: commands.clone(),
              label: if zh { format!("复制{shown_title}的命令") } else { format!("Copy commands for {shown_title}") },
            }
            pre { class: "bg-muted p-4 font-mono text-sm whitespace-pre-wrap [overflow-wrap:anywhere]",
              code { class: "language-bash", dangerous_inner_html: highlight_html(&commands, "bash") }
            }
          }
        }
        div { class: "relative border-t border-border", "data-example-manifest": "",
          div { class: "flex min-h-12 items-center ps-4 pe-24 font-mono text-xs font-medium",
            "Cargo.toml"
          }
          CopyButton {
            text: manifest.clone(),
            label: if zh { format!("复制{shown_title}的依赖") } else { format!("Copy dependencies for {shown_title}") },
          }
          pre { class: "rounded-b-md bg-muted p-4 font-mono text-sm whitespace-pre-wrap [overflow-wrap:anywhere]",
            code { class: "language-toml", dangerous_inner_html: highlight_html(&manifest, "toml") }
          }
          p { class: "px-4 py-3 text-xs leading-5 text-muted-foreground",
            if local && zh {
              "合并依赖后，将「代码」粘贴到 src/main.rs。已有 components 模块时，只需在其中声明一次 pub mod ui;。"
            } else if local {
              "Merge dependencies and paste Code into src/main.rs. If components already exists, declare pub mod ui; there just once."
            } else if zh {
              "已有依赖项时，将上方列出的 features 合并到现有配置中。"
            } else {
              "If these dependencies are already in your project, add the listed features to your existing configuration."
            }
          }
        }
        div { class: "relative border-t border-border", "data-example-entry": "",
          div { class: "flex min-h-12 flex-wrap items-center gap-x-2 ps-4 pe-24 text-xs font-medium",
            if zh { "Web 入口" } else { "Web entry point" }
            Link { class: "underline underline-offset-4", to: Route::GettingStarted {},
              if zh { "运行步骤" } else { "Setup guide" }
            }
          }
          WebEntry {
            demo: example.demo, zh: demo_zh, local, density: density(), draft,
            label: if zh { format!("复制{shown_title}的 Web 入口") } else { format!("Copy Web entry for {shown_title}") },
          }
        }
      }
    }
  }
}

/// Renders an example in its own scope, so its hooks belong to it.
#[component]
fn ExampleRender(index: usize, zh: bool, draft: Option<FormDraft>) -> Element {
  if let Some(form) = draft {
    return form.render(zh);
  }
  match EXAMPLES.get(index) {
    Some(example) => (example.render)(zh),
    None => rsx! {},
  }
}

/// Editing a field should only re-highlight the entry, not the entire demo.
#[component]
fn WebEntry(
  demo: &'static str,
  zh: bool,
  local: bool,
  density: UiDensity,
  draft: Option<FormDraft>,
  label: String,
) -> Element {
  let mut props = Vec::new();
  if zh {
    props.push("zh: true".to_string());
  }
  if let Some(form) = draft {
    form.props(&mut props);
  }
  let props = if props.is_empty() { String::new() } else { format!(" {} ", props.join(", ")) };
  let demo = format!("{demo} {{{props}}}");
  let content = match density {
    UiDensity::Comfortable => demo,
    value => {
      let (provider, kind) = if local {
        (
          "crate::components::ui::density::DensityProvider",
          "crate::components::ui::utils::UiDensity",
        )
      } else {
        ("dioxus_shadcn::DensityProvider", "dioxus_shadcn::UiDensity")
      };
      format!("{provider} {{ density: {kind}::{value:?},\n      {demo}\n    }}")
    }
  };
  let entry = format!(
    "fn main() {{\n  dioxus::launch(|| rsx! {{\n    document::Stylesheet {{ href: asset!(\"/assets/app.css\") }}\n    {content}\n  }});\n}}"
  );
  rsx! {
    CopyButton { key: "{entry}", text: entry.clone(), label }
    pre { class: "rounded-b-md bg-muted p-4 font-mono text-sm whitespace-pre-wrap [overflow-wrap:anywhere]",
      code { class: "language-rust", dangerous_inner_html: highlight_html(&entry, "rust") }
    }
  }
}

#[component]
pub fn NotFound(segments: Vec<String>) -> Element {
  rsx! { NotFoundContent { path: format!("/{}", segments.join("/")) } }
}

#[component]
fn NotFoundContent(path: String) -> Element {
  let zh = use_site_lang()() == SiteLang::Zh;

  rsx! {
    article { "data-site-page": "not-found",
      h1 { class: H1, if zh { "页面未找到" } else { "Page not found" } }
      p { class: LEAD,
        if zh {
          "路径 {path} 不存在。"
        } else {
          "Nothing lives at {path}."
        }
      }
      p { class: P,
        Link {
          class: "font-medium underline underline-offset-4",
          to: Route::Home {},
          if zh { "返回首页简介" } else { "Back to the introduction" }
        }
      }
    }
  }
}
