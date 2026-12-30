use dioxus::prelude::*;
use dioxus_shadcn::{CodeTabs, CodeTabsContent, CodeTabsList, CodeTabsTrigger};

#[component]
pub fn CodeTabsCompareDemo(#[props(default)] zh: bool) -> Element {
  let (heading, run, check, review) = if zh {
    ("发布清单", "运行", "检查构建结果", "核对更新日志")
  } else {
    ("Release checklist", "Run", "Check the build", "Review the changelog")
  };

  rsx! {
    div { lang: if zh { "zh" } else { "en" }, class: "max-w-xl",
      CodeTabs {
        default_value: "typst",
        // Keep wrapping, keyboard focus and selection contrast on published 0.11.0.
        class: "[&_:focus-visible]:[outline:2px_solid_var(--foreground)] [&_:focus-visible]:-outline-offset-4",
        CodeTabsList {
          class: "flex-wrap [&>button]:grow [&>button]:px-1.5 [&>[aria-selected=true]]:text-foreground [&>[aria-selected=true]]:border-foreground forced-colors:[&>[aria-selected=true]]:underline",
          "aria-label": if zh { "标记语言语法对比" } else { "Compare markup syntax" },
          CodeTabsTrigger { value: "markdown", "Markdown" }
          CodeTabsTrigger { value: "latex", "LaTeX" }
          CodeTabsTrigger { value: "typst", "Typst" }
        }
        CodeTabsContent { value: "markdown", class: "[direction:ltr]",
          pre { class: "w-max leading-relaxed",
            code { "# {heading}\n\n{run} `cargo test`\n\n- **{check}**\n- *{review}*" }
          }
        }
        CodeTabsContent { value: "latex", class: "[direction:ltr]",
          pre { class: "w-max leading-relaxed",
            code { "\\section{{{heading}}}\n\n{run} \\texttt{{cargo test}}\n\n\\begin{{itemize}}\n  \\item \\textbf{{{check}}}\n  \\item \\textit{{{review}}}\n\\end{{itemize}}" }
          }
        }
        CodeTabsContent { value: "typst", class: "[direction:ltr]",
          pre { class: "w-max leading-relaxed",
            code { "= {heading}\n\n{run} `cargo test`\n\n- *{check}*\n- _{review}_" }
          }
        }
      }
    }
  }
}
