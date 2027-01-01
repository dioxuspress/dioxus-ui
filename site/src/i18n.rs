//! Bilingual (`en` / `zh`) UI copy and language detection for the component site.
//!
//! Priority on load: `?lang=zh|en` query parameter > `localStorage["dxui-lang"]`
//! > browser `navigator.language` (`zh*` -> Chinese, otherwise English).

use dioxus::prelude::*;

pub const LANG_STORAGE_KEY: &str = "dxui-lang";

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SiteLang {
  #[default]
  En,
  Zh,
}

impl SiteLang {
  pub const fn code(self) -> &'static str {
    match self {
      Self::En => "en",
      Self::Zh => "zh",
    }
  }

  pub const fn html_lang(self) -> &'static str {
    match self {
      Self::En => "en",
      Self::Zh => "zh-CN",
    }
  }

  pub const fn toggle(self) -> Self {
    match self {
      Self::En => Self::Zh,
      Self::Zh => Self::En,
    }
  }

  pub const fn toggle_button_text(self) -> &'static str {
    match self {
      Self::En => "中文",
      Self::Zh => "EN",
    }
  }

  pub const fn toggle_aria_label(self) -> &'static str {
    match self {
      Self::En => "Switch language to Chinese",
      Self::Zh => "切换语言为英文",
    }
  }

  pub const fn main_site_href(self) -> &'static str {
    match self {
      Self::En => "https://dioxuspress.dev/?lang=en",
      Self::Zh => "https://dioxuspress.dev/?lang=zh",
    }
  }

  pub fn parse_tag(raw: &str) -> Option<Self> {
    let trimmed = raw.trim();
    if trimmed.eq_ignore_ascii_case("zh")
      || trimmed.get(..3).is_some_and(|prefix| {
        prefix.eq_ignore_ascii_case("zh-") || prefix.eq_ignore_ascii_case("zh_")
      })
    {
      Some(Self::Zh)
    } else if trimmed.eq_ignore_ascii_case("en")
      || trimmed.get(..3).is_some_and(|prefix| {
        prefix.eq_ignore_ascii_case("en-") || prefix.eq_ignore_ascii_case("en_")
      })
    {
      Some(Self::En)
    } else {
      None
    }
  }
}

/// Pure priority resolution (`?lang=` > `localStorage` > `navigator.language` > `En`).
pub fn resolve_lang(
  query: Option<&str>,
  stored: Option<&str>,
  navigator: Option<&str>,
) -> SiteLang {
  query
    .and_then(SiteLang::parse_tag)
    .or_else(|| stored.and_then(SiteLang::parse_tag))
    .or_else(|| navigator.and_then(SiteLang::parse_tag))
    .unwrap_or(SiteLang::En)
}

pub fn use_site_lang() -> Signal<SiteLang> {
  use_context::<Signal<SiteLang>>()
}

#[cfg(target_arch = "wasm32")]
mod web {
  use wasm_bindgen::prelude::*;

  #[wasm_bindgen(inline_js = r#"
export function readBrowserLangInputs(storageKey) {
  let query = "";
  let stored = "";
  let nav = "";
  try {
    query = new URLSearchParams(window.location.search).get("lang") || "";
  } catch {}
  try {
    stored = window.localStorage.getItem(storageKey) || "";
  } catch {}
  try {
    nav = (window.navigator && (window.navigator.language || (window.navigator.languages && window.navigator.languages[0]))) || "";
  } catch {}
  return [query, stored, nav];
}

export function syncBrowserLang(storageKey, code, htmlLang, persistStorage) {
  if (persistStorage) {
    try {
      window.localStorage.setItem(storageKey, code);
    } catch {}
  }
  try {
    document.documentElement.lang = htmlLang;
  } catch {}
  try {
    const url = new URL(window.location.href);
    if (url.searchParams.has("lang") && url.searchParams.get("lang") !== code) {
      url.searchParams.set("lang", code);
      window.history.replaceState(window.history.state, "", url.pathname + url.search + url.hash);
    }
  } catch {}
}
"#)]
  extern "C" {
    #[wasm_bindgen(js_name = readBrowserLangInputs)]
    pub(super) fn read_browser_lang_inputs(storage_key: &str) -> Vec<String>;

    #[wasm_bindgen(js_name = syncBrowserLang)]
    pub(super) fn sync_browser_lang(
      storage_key: &str,
      code: &str,
      html_lang: &str,
      persist_storage: bool,
    );
  }
}

/// Reads `?lang=`, `localStorage`, and `navigator.language` synchronously on WASM
/// so the first rendered frame uses the resolved language without flashing.
pub fn detect_initial_lang() -> SiteLang {
  #[cfg(target_arch = "wasm32")]
  {
    let inputs = web::read_browser_lang_inputs(LANG_STORAGE_KEY);
    let query = inputs.first().map(String::as_str);
    let stored = inputs.get(1).map(String::as_str);
    let nav = inputs.get(2).map(String::as_str);
    let lang = resolve_lang(query, stored, nav);
    let persist = query.and_then(SiteLang::parse_tag).is_some();
    web::sync_browser_lang(LANG_STORAGE_KEY, lang.code(), lang.html_lang(), persist);
    lang
  }
  #[cfg(not(target_arch = "wasm32"))]
  {
    resolve_lang(None, None, None)
  }
}

/// Persists an explicit language switch to `localStorage`, `<html lang>`, and `?lang=` if present.
pub fn persist_lang(lang: SiteLang) {
  #[cfg(target_arch = "wasm32")]
  {
    web::sync_browser_lang(LANG_STORAGE_KEY, lang.code(), lang.html_lang(), true);
  }
  #[cfg(not(target_arch = "wasm32"))]
  {
    let _ = (LANG_STORAGE_KEY, lang.code(), lang.html_lang());
  }
}

pub fn category_label(lang: SiteLang, id: &str, fallback: &'static str) -> &'static str {
  match lang {
    SiteLang::En => fallback,
    SiteLang::Zh => zh_category_label(id).unwrap_or(fallback),
  }
}

fn zh_category_label(id: &str) -> Option<&'static str> {
  Some(match id {
    "actions" => "操作与命令",
    "forms" => "表单与输入",
    "overlays" => "浮层与弹窗",
    "navigation" => "导航与菜单",
    "layout" => "布局与容器",
    "data-display" => "数据展示",
    "feedback" => "状态与反馈",
    "messaging" => "消息与会话",
    _ => return None,
  })
}

pub fn component_title(lang: SiteLang, slug: &str, fallback: &'static str) -> &'static str {
  match lang {
    SiteLang::En => fallback,
    SiteLang::Zh => zh_component_meta(slug).map_or(fallback, |(title, _)| title),
  }
}

pub fn component_description(lang: SiteLang, slug: &str, fallback: &'static str) -> &'static str {
  match lang {
    SiteLang::En => fallback,
    SiteLang::Zh => zh_component_meta(slug).map_or(fallback, |(_, desc)| desc),
  }
}

include!(concat!(env!("OUT_DIR"), "/zh_pages.rs"));

pub fn block_title(lang: SiteLang, slug: &str, fallback: &'static str) -> &'static str {
  match lang {
    SiteLang::En => fallback,
    SiteLang::Zh => zh_block_meta(slug).map_or(fallback, |(title, _)| title),
  }
}

pub fn block_description(lang: SiteLang, slug: &str, fallback: &'static str) -> &'static str {
  match lang {
    SiteLang::En => fallback,
    SiteLang::Zh => zh_block_meta(slug).map_or(fallback, |(_, desc)| desc),
  }
}

pub fn example_title(lang: SiteLang, english_title: &'static str) -> &'static str {
  match lang {
    SiteLang::En => english_title,
    SiteLang::Zh => zh_example_title(english_title).unwrap_or(english_title),
  }
}

fn zh_example_title(english_title: &str) -> Option<&'static str> {
  Some(match english_title {
    "Variants" => "变体样式",
    "Sizes and states" => "尺寸与状态",
    "Orientation" => "排列方向",
    "Command palette" => "命令面板",
    "Shortcuts" => "快捷键提示",
    "Docs navigation" => "文档导航",
    "Browser, code, and phone" => "浏览器、代码与手机样机",
    "System, light, and dark" => "跟随系统、浅色与深色",
    "Single selection" => "单选切换",
    "Month" => "月历视图",
    "Year/Month dropdown & wheel" => "年月下拉与滚轮选择",
    "States" => "交互状态",
    "Date picker" => "日期选择浮层",
    "Typed date" => "键盘输入日期",
    "Calendar & time picker" => "日历与时间组合选择",
    "Full wheel & time input" => "全滚轮与时间输入",
    "Description and error" => "辅助说明与错误提示",
    "Addons" => "前后缀组合",
    "Six digits" => "六位验证码",
    "Labels" => "关联标签",
    "Groups" => "分组选项",
    "Plan picker" => "套餐选择",
    "Select" => "下拉选择",
    "Multiple" => "多选模式",
    "Orientation and states" => "方向与状态",
    "Price range" => "价格区间",
    "Character count" => "字数统计",
    "Confirm deletion" => "确认删除弹窗",
    "Search" => "关键词搜索选择",
    "Right-click menu" => "右键上下文菜单",
    "Form in a dialog" => "对话框内表单",
    "Bottom drawer" => "底部滑出抽屉",
    "Actions menu" => "操作菜单",
    "View options" => "视图选项",
    "Profile card" => "项目资料卡",
    "Editor menus" => "编辑器菜单栏",
    "Form in a popover" => "弹出气泡表单",
    "Sides" => "四侧滑出方向",
    "Tooltip" => "悬停文字提示",
    "Collapsed path" => "折叠省略路径",
    "Product menu" => "产品导航菜单",
    "Mega menu" => "多栏大菜单",
    "Pages" => "分页器",
    "Collapsible" => "可折叠侧边栏",
    "Three-way syntax comparison" => "三种标记语言的语法对比",
    "Account settings" => "账户设置选项卡",
    "Project files" => "项目文件树",
    "FAQ" => "常见问题手风琴",
    "One image, two crops" => "同一张图的两种裁切",
    "Form card" => "表单卡片",
    "Border, dash, and sizes" => "边框、虚线与尺寸",
    "Media, side, and overlay" => "图文、侧栏与遮罩叠加",
    "Slides" => "轮播切换",
    "Show more" => "展开更多",
    "Arrow keys and reading direction" => "方向键与阅读方向",
    "People" => "成员列表项",
    "Two panels" => "双栏拖拽分屏",
    "Tags" => "滚动标签列表",
    "Image and fallback" => "图片与首字母回退",
    "Status" => "语义状态",
    "Revenue" => "营收统计指标",
    "Release history" => "版本发布时间线",
    "Checkout" => "结账步骤进度",
    "Counts and presence" => "角标计数与在线状态",
    "Service health" => "服务健康状态",
    "Sizes and labels" => "尺寸与中心标签",
    "Sale timer" => "活动倒计时",
    "Design comparison" => "设计稿前后对比",
    "Review" => "星级评价",
    "Quantity and weight" => "数量与重量步进",
    "Topics" => "话题标签输入",
    "Documents" => "文档文件上传",
    "Icons and text" => "图标与文字切换",
    "Phone tabs" => "手机底部导航栏",
    "Speed dial" => "悬浮快捷操作组",
    "Area and line" => "面积图与折线图",
    "Donut" => "环形占比图",
    "Filter, sort, and select" => "筛选、排序与行多选",
    "No projects" => "空项目占位",
    "Upload" => "上传进度条",
    "Invoices" => "账单明细表",
    "Article" => "文章排版示例",
    "Loading profile" => "资料卡加载骨架",
    "Sizes" => "尺寸规格",
    "Undo action" => "可撤销操作通知",
    "Upload states" => "附件上传状态",
    "Thread" => "消息对话串",
    "Follow new messages" => "自动跟随新消息",
    "Geometric shapes" => "几何遮罩形状",
    "Stacked cards" => "层叠卡片",
    "Product angles" => "商品多角度预览",
    "3D tilt card" => "3D 透视倾斜卡片",
    "Rotating headline" => "动态轮播标题",
    "Sunrise and sunset" => "日出与日落",
    "Filter pills" => "筛选胶囊组",
    "Link variants" => "链接样式变体",
    "Loading variants" => "加载动画变体",
    "Joined controls" => "拼接控件组",
    "Navbar slots" => "导航栏三栏插槽",
    "Hero showcase" => "巨幕横幅展示",
    "Split with visual" => "左右图文分栏",
    "Hero with sign-in card" => "带登录卡片的巨幕",
    "Search and avatar" => "搜索框与用户头像",
    "Primary and subtle surfaces" => "主色与次级导航条",
    "Footer columns" => "多列页脚布局",
    "Centered social footer" => "居中简洁页脚",
    "Newsletter subscription" => "带订阅表单的页脚",
    "Sizes and shapes" => "尺寸与圆角形态",
    "Avatar group and status" => "头像组与在线状态",
    "Vertical sidebar tabs" => "纵向侧边标签页",
    "Underline and badges" => "下划线与计数标签",
    "Striped and compact" => "斑马纹与紧凑密度",
    "Users with avatars and actions" => "头像、状态与操作列",
    "Scrollable terms" => "长文本滚动弹窗",
    "Share link with copy" => "分享链接与复制弹窗",
    "Semantic tones and sizes" => "语义色与高度阶梯",
    "Multi-metric storage quota" => "存储配额多指标进度",
    "Vertical KPI stack" => "纵向指标堆叠",
    "Stats with figures and actions" => "带图标与操作按钮的指标",
    "Card entries" => "卡片式事件时间轴",
    "Activity feed" => "紧凑动态流",
    "Detailed milestones" => "带说明的里程碑步骤",
    "Clickable onboarding" => "可点击切换的引导流程",
    "Icons, loading, and full width" => "图标、加载态与通栏按钮",
    "Dots, counts, and removable" => "状态点、计数与可移除标签",
    "With icons and actions" => "带图标与操作按钮",
    "Leading icon and password toggle" => "前置图标与密码显隐",
    "Live email validation" => "实时邮箱校验表单",
    "Megamenu columns" => "多栏超级菜单",
    "Validation states" => "表单校验状态",
    "Selectable cards" => "卡片式复选选项",
    "Notification settings" => "带说明的通知设置行",
    "Card option group" => "卡片式单选方案组",
    "Horizontal alignment" => "横向排列单选组",
    "Feedback form with validation" => "带校验与提交的反馈表单",
    "Multiple open items" => "多项同时展开",
    "Bordered cards" => "卡片边框风格",
    "Four sides" => "四方向弹出提示",
    "With keyboard shortcut" => "带快捷键提示",
    "Filter panel" => "筛选条件面板",
    "Action sheet" => "底部操作菜单抽屉",
    "Filter drawer" => "侧边筛选抽屉",
    "Item range and page size" => "带条目统计与每页条数切换",
    "Icons and custom separators" => "带图标与自定义分隔符",
    "Severity and placement" => "多级语义与位置切换",
    "Loading and status updates" => "加载态与状态更新",
    "Feed and list placeholders" => "列表与动态流骨架屏",
    "Table placeholder" => "数据表格骨架屏",
    "No search results" => "搜索无结果空态",
    "Access restricted" => "权限受限空态",
    "Bar chart with tooltip" => "柱状图与自定义提示",
    "Drag-and-drop dropzone" => "拖拽上传区域",
    "Pagination and states" => "分页、列显隐与状态切换",
    "Grouped options and status" => "分组选项与状态反馈",
    "Submenu and radio" => "嵌套子菜单与单选组",
    "Submenus and radio choices" => "子菜单与视图单选",
    "Dialog command palette" => "弹窗式命令面板",
    "Right sidebar with rail" => "右侧边栏与边缘导轨",
    "Desktop window frame" => "桌面应用窗口框",
    "Variants and reactions" => "气泡变体与表情回应",
    "Sizes and vertical cards" => "多尺寸与纵向卡片附件",
    "Sizes and toolbar states" => "尺寸阶梯与工具栏状态",
    "Multiple formatting" => "多选文本格式工具栏",
    "Vertical stack and filter bar" => "纵向拼接与筛选栏",
    "Vertical looping slides" => "纵向循环轮播",
    "Typed confirmation" => "输入校验确认弹窗",
    "Shape gallery and halves" => "完整几何遮罩与半遮罩",
    "Pier status" => "码头开放状态",
    "Sizes and accessible labels" => "尺寸阶梯与无障碍标签",
    "Tilt intensity comparison" => "3D 倾斜强度对比",
    "Swatches and hex input" => "预设色块与十六进制输入",
    "Workbench controls" => "工作台操作工具栏",
    _ => return None,
  })
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::blocks::BLOCKS;
  use crate::catalog::CATEGORIES;
  use crate::examples::EXAMPLES;

  #[test]
  fn priority_order_prefers_query_then_storage_then_navigator() {
    assert_eq!(resolve_lang(Some("zh"), Some("en"), Some("en-US")), SiteLang::Zh);
    assert_eq!(resolve_lang(Some("en"), Some("zh"), Some("zh-CN")), SiteLang::En);
    assert_eq!(resolve_lang(None, Some("zh"), Some("en-US")), SiteLang::Zh);
    assert_eq!(resolve_lang(Some("fr"), Some("zh"), Some("en-US")), SiteLang::Zh);
    assert_eq!(resolve_lang(None, None, Some("zh-CN")), SiteLang::Zh);
    assert_eq!(resolve_lang(None, None, Some("zh-Hant-TW")), SiteLang::Zh);
    assert_eq!(resolve_lang(None, None, Some("en-US")), SiteLang::En);
    assert_eq!(resolve_lang(None, None, Some("ja-JP")), SiteLang::En);
    assert_eq!(resolve_lang(None, None, None), SiteLang::En);
  }

  #[test]
  fn trims_language_tags_before_resolving_overrides() {
    assert_eq!(resolve_lang(Some("\tzh\n"), Some("en"), Some("en-US")), SiteLang::Zh);
    assert_eq!(resolve_lang(None, Some(" en_US "), Some("zh-CN")), SiteLang::En);
  }

  #[test]
  fn every_category_component_block_and_example_has_chinese_copy() {
    for category in CATEGORIES {
      assert!(
        zh_category_label(category.id).is_some(),
        "missing Chinese category label for `{}`",
        category.id
      );
      for component in category.components {
        let (title, desc) = zh_component_meta(component.slug)
          .unwrap_or_else(|| panic!("missing Chinese component metadata for `{}`", component.slug));
        let expected_prefix = format!("{} ", component.title);
        assert!(
          title.starts_with(&expected_prefix) && title.len() > expected_prefix.len(),
          "Chinese component title `{title}` for `{}` must follow `{} <中文>`",
          component.slug,
          component.title
        );
        assert!(!desc.is_empty(), "empty Chinese component description for `{}`", component.slug);
      }
    }
    for block in BLOCKS {
      let (title, desc) = zh_block_meta(block.slug)
        .unwrap_or_else(|| panic!("missing Chinese block metadata for `{}`", block.slug));
      let expected_prefix = format!("{} ", block.title);
      assert!(
        title.starts_with(&expected_prefix) && title.len() > expected_prefix.len(),
        "Chinese block title `{title}` for `{}` must follow `{} <中文>`",
        block.slug,
        block.title
      );
      assert!(!desc.is_empty(), "empty Chinese block description for `{}`", block.slug);
    }
    for example in EXAMPLES {
      assert!(
        zh_example_title(example.title).is_some(),
        "missing Chinese example title for `{}` ({})",
        example.title,
        example.slug
      );
    }
  }

  #[test]
  fn every_component_and_block_has_bilingual_reference_html() {
    use crate::pages::{block_reference_html, reference_html};

    for category in CATEGORIES {
      for component in category.components {
        let en = reference_html(SiteLang::En, component.slug)
          .unwrap_or_else(|| panic!("missing English reference HTML for `{}`", component.slug));
        assert!(
          en.contains(r#"id="api" tabindex="-1">API Surface</h2>"#)
            && en.contains(r#"id="accessibility" tabindex="-1">Accessibility Notes</h2>"#),
          "English reference HTML for `{}` missing required headings",
          component.slug
        );

        let zh = reference_html(SiteLang::Zh, component.slug)
          .unwrap_or_else(|| panic!("missing Chinese reference HTML for `{}`", component.slug));
        assert!(
          zh.contains(r#"id="api" tabindex="-1">API 概览</h2>"#)
            && zh.contains(r#"id="accessibility" tabindex="-1">无障碍说明</h2>"#),
          "Chinese reference HTML for `{}` must include `API 概览` and `无障碍说明` headings",
          component.slug
        );
        for english_heading in [
          ">API Surface</h2>",
          ">Behavior</h2>",
          ">Keyboard Behavior</h2>",
          ">Events</h2>",
          ">Density</h2>",
          ">Ownership Boundaries</h2>",
          ">Accessibility Notes</h2>",
        ] {
          assert!(
            !zh.contains(english_heading),
            "Chinese reference HTML for `{}` still contains untranslated `{english_heading}`",
            component.slug
          );
        }
      }
    }

    for block in BLOCKS {
      let en = block_reference_html(SiteLang::En, block.slug)
        .unwrap_or_else(|| panic!("missing English block reference HTML for `{}`", block.slug));
      assert!(
        en.contains("<h2>Behavior</h2>") && en.contains("<h2>Accessibility Notes</h2>"),
        "English block reference HTML for `{}` missing required headings",
        block.slug
      );

      let zh = block_reference_html(SiteLang::Zh, block.slug)
        .unwrap_or_else(|| panic!("missing Chinese block reference HTML for `{}`", block.slug));
      assert!(
        zh.contains("<h2>行为与交互</h2>") && zh.contains("<h2>无障碍说明</h2>"),
        "Chinese block reference HTML for `{}` must include `行为与交互` and `无障碍说明` headings",
        block.slug
      );
    }
  }
}
