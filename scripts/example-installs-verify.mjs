#!/usr/bin/env node
// Each Cargo invocation has one example and exactly its declared features.
// Sharing a target cache is safe. A single workspace build would unify features.
import { execFileSync, spawnSync } from "node:child_process";
import assert from "node:assert/strict";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { readWorkspaceVersion, sourceCopies, versionRequirement } from "./docs-catalog-builder.mjs";

const { examples: all, roots } = sourceCopies();
const wiring = "pub mod components {\n  pub mod ui;\n}\n\n";
const selected = new Set(process.argv.slice(2));
const runWeb = selected.delete("--run");
const playground = selected.delete("--playground");
const customize = selected.delete("--customize");
const clipboard = selected.delete("--clipboard") || runWeb;
const sourceCopy = selected.delete("--copy");
const narrowActions = ["dialog_scrollable", "drawer_actions", "textarea_form", "sonner_async", "sonner_variants"];
if (playground) {
  if (!runWeb || customize || selected.size) throw new Error("Use --run --playground with optional --copy");
  // The variants card supplies the same Button-only dependencies as the playground.
  for (const name of ["button_variants", "textarea_form", "dialog_form"]) selected.add(name);
}
if (customize && (!runWeb || [...selected].some((name) => !["dialog_form", "data_table_users"].includes(name)))) {
  throw new Error("--customize requires --run with the Dialog form or Data Table users");
}
if (runWeb && !selected.size) {
  selected.add("dialog_form");
  selected.add("data_table_users");
}
const screens = { chat: "ChatBlock", dashboard: "DashboardBlock", landing: "LandingBlock" };
const standalone = roots.filter(({ module, block }) => {
  if (!sourceCopy || (selected.size && !selected.has(module))) return false;
  // Only runnable screens have a Web entry. Clipboard checks need a demo.
  return runWeb ? block && Object.hasOwn(screens, module) : !clipboard;
});
const focusedCopy = sourceCopy && !clipboard && selected.size > 0;
for (const name of selected) {
  if (![...all, ...standalone].some((example) => example.module === name)) throw new Error(`Unknown example: ${name}`);
}
const examples = all.filter(({ module, slug }) =>
  selected.size ? selected.has(module) : !clipboard || ["dialog", "data-table"].includes(slug),
);
const version = versionRequirement();
const cliVersion = readWorkspaceVersion();

const buttonLabel = '保存 "A" {user} \\ 𠮷\n</code>';
const shortNote = '𠮷\n"{x}"';
const projectDraft = '草稿 "A" {user} \\ <b>';

async function verifyConfigured(root, slug) {
  const { expect } = await import("@playwright/test");
  if (slug === "button") {
    const button = root.getByRole("button");
    await expect(button).toBeDisabled();
    await expect(button).toHaveAttribute("aria-busy", "true");
    await expect(button).toHaveClass(/\bborder-dashed\b/);
    await expect(button).toHaveClass(/\bh-12\b/);
    await expect(button).toHaveCSS("white-space", "pre-wrap");
    assert.ok((await button.boundingBox()).height >= 48);
    assert.equal(await button.textContent(), buttonLabel);
    return button.getAttribute("class");
  }
  const field = root.getByRole("textbox");
  if (slug === "textarea") {
    await expect(field).toHaveValue(shortNote);
    await expect(field).toHaveAttribute("aria-invalid", "true");
    await expect(field).toHaveAccessibleDescription(/至少输入 12 个字符/);
    await expect(root.getByRole("button", { name: "提交反馈" })).toHaveCSS("min-height", "48px");
  } else {
    await expect(root.getByText("项目：dioxus-shadcn", { exact: true })).toBeVisible();
    await expect(root.getByRole("dialog")).toHaveCSS("position", "fixed");
    await expect(field).toBeFocused();
    await expect(field).toHaveValue(projectDraft);
  }
  return field.getAttribute("class");
}

// Start tabbing at the installation picker. Let the browser find each next
// control, including Copy after the form's dependency disclosure.
async function configurePlayground(page, url, slug, module, recipe, csp) {
  const { expect } = await import("@playwright/test");
  const button = slug === "button";
  const value = button ? buttonLabel : slug === "textarea" ? shortNote : projectDraft;
  let previous;
  for (const width of [320, 375]) {
    for (const touch of [false, true]) {
      await page.setViewportSize({ width, height: 740 });
      await page.goto(url + "/components/" + slug + "?lang=zh");
      const mode = page.locator(sourceCopy ? '[data-example-mode="source"]' : '[data-example-mode="crate"]');
      if (touch) await mode.tap();
      else await mode.press("Enter");
      await expect(mode).toHaveAttribute("aria-pressed", "true");
      const reach = async (target, key) => {
        if (touch) return target.tap();
        for (let i = 0; i < 40 && !await target.evaluate((el) => el === document.activeElement); i++) {
          await page.keyboard.press("Tab");
        }
        await expect(target).toBeFocused();
        if (key) await page.keyboard.press(key);
      };
      const card = page.locator(button ? "[data-button-playground]" : '[data-example-module="' + module + '"]');
      const preview = card.locator(button ? "[data-button-preview]" : "[data-site-example-preview]");
      const trigger = preview.locator('button[aria-haspopup="dialog"]');
      if (!button) await reach(card.locator("[data-site-density-controls] button").last(), "Enter");
      if (slug === "dialog") await reach(trigger, "Enter");
      const field = card.getByRole("textbox");
      if (slug === "dialog") await expect(field).toBeFocused();
      else await reach(field);
      await field.fill(value);
      if (button) {
        for (const [id, option] of [["variant", "Dash"], ["size", "Lg"]]) {
          const select = card.locator("#button-" + id);
          await reach(select);
          await select.selectOption(option);
        }
        await reach(card.locator("#button-loading"), "Space");
        await reach(card.locator("#button-disabled"), "Space");
      } else if (slug === "textarea") {
        await reach(preview.getByRole("button", { name: "提交反馈" }), "Enter");
      }
      const classes = await verifyConfigured(preview, slug);
      if (slug === "dialog") {
        if (touch) await preview.getByRole("button", { name: "关闭", exact: true }).tap();
        else await page.keyboard.press("Escape");
        await expect(trigger).toBeFocused();
      }
      if (!button) await reach(card.locator("summary"), "Enter");
      const panel = button ? card.locator("[data-button-rsx]").locator("..") : card.locator("[data-example-entry]");
      const code = panel.locator("pre code");
      const copy = panel.locator("[data-site-copy]");
      const shown = await code.textContent();
      assert.ok(shown.includes(JSON.stringify(value)), `${slug} at ${width}px lost the configured text`);
      const clipboard = () => page.evaluate(() => navigator.clipboard.readText());
      await page.evaluate(() => navigator.clipboard.writeText("pending"));
      await page.context().clearPermissions();
      await page.context().grantPermissions(["clipboard-read"]);
      await reach(copy, "Enter");
      await expect(panel.getByRole("status")).toContainText("手动复制");
      assert.equal(await clipboard(), "pending");
      await expect(code).toBeVisible();
      await page.context().grantPermissions(["clipboard-read", "clipboard-write"]);
      await reach(copy, "Enter");
      await expect.poll(clipboard).toBe(shown);
      const text = await clipboard();
      if (previous) assert.deepEqual({ text, classes }, previous);
      previous = { text, classes };
      assert.deepEqual(await csp.violations(), []);
    }
  }
  const { text, classes } = previous;
  if (!button) return { ...recipe, entry: text, classes };
  assert.match(text, sourceCopy ? /^use crate::components::ui::button::/ : /^use dioxus_shadcn::/);
  const body = (sourceCopy ? wiring : "") + "use dioxus::prelude::*;\nfn configured() -> Element {\n" + text + "\n}\n";
  const entry = 'fn main() { dioxus::launch(|| rsx! { document::Stylesheet { href: asset!("/assets/app.css") } {configured()} }); }';
  return { ...recipe, body, entry, classes };
}

async function checkPlaygroundApp(page, slug, classes, csp) {
  const { expect } = await import("@playwright/test");
  const root = page.locator("#main");
  for (const width of [320, 375]) {
    await page.setViewportSize({ width, height: 740 });
    if (width === 375) await page.reload();
    if (slug === "dialog") await root.getByRole("button", { name: "重命名项目" }).press("Enter");
    assert.equal(await verifyConfigured(root, slug), classes);
    if (slug === "dialog") {
      await root.getByRole("button", { name: "保存" }).press("Enter");
      await expect(root.getByRole("button", { name: "重命名项目" })).toBeFocused();
      await expect(root.getByText("项目：" + projectDraft, { exact: true })).toBeVisible();
    } else if (slug === "textarea") {
      await root.getByRole("textbox").fill(buttonLabel);
      await root.getByRole("button", { name: "提交反馈" }).press("Enter");
      await expect(root.getByRole("status")).toHaveText("已提交：“" + buttonLabel + "”");
    }
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), width);
    assert.deepEqual(await csp.violations(), []);
  }
}

async function copiedExamples() {
  const { checkExampleOutline, launchBrowser, serveDioxusWebWithStrictCsp, watchCspViolations } = await import("./browser-check-support.mjs");
  const { expect } = await import("@playwright/test");
  const server = serveDioxusWebWithStrictCsp({ packageName: "dioxus-ui-site", port: 45251 });
  const browser = await launchBrowser("scripts/example-installs-verify.mjs");
  const copied = new Map();
  try {
    await server.ready();
    const page = await browser.newPage({ hasTouch: playground, permissions: ["clipboard-read", "clipboard-write"] });
    const csp = await watchCspViolations(page);
    const copy = async (button, code) => {
      const text = await code.textContent();
      await page.evaluate(() => navigator.clipboard.writeText("pending"));
      await button.click();
      await expect.poll(() => page.evaluate(() => navigator.clipboard.readText())).toBe(text);
      return text;
    };
    for (const lang of ["en", "zh"]) {
      await page.goto(`${server.url}/docs/getting-started?lang=${lang}`);
      const guide = page.locator(`[data-site-lang="${lang}"] main [data-site-page="getting-started"]`);
      const command = (await guide.locator("code.language-bash").first().innerText()).split("\n")[0];
      assert.equal(command, `cargo install dioxus-shadcn-cli --version "${cliVersion}" --locked`);
      await expect(guide.locator("code.language-toml").first()).toContainText(`version = "${version}"`);
      const feature = guide.locator("[data-guide-web-feature]");
      const web = await copy(feature.locator("[data-site-copy]"), feature.locator("pre code"));
      assert.equal(web, '[features]\nweb = ["dioxus/web"]');
      assert.deepEqual(await csp.violations(), []);
      for (const slug of new Set(examples.map((example) => example.slug))) {
        await page.goto(`${server.url}/components/${slug}?lang=${lang}`);
        await page.locator(`[data-site-lang="${lang}"] main [data-component="${slug}"]`).waitFor();
        const bare = page.locator("[data-site-install] pre code.language-toml");
        await expect(bare).toHaveText(`dioxus-shadcn = { version = "${version}", default-features = false, features = ["${slug}"] }`);
        const mode = page.locator(sourceCopy ? '[data-example-mode="source"]' : '[data-example-mode="crate"]');
        await expect(mode).toHaveCount(1);
        await mode.click();
        await expect(mode).toHaveAttribute("aria-pressed", "true");
        for (const example of examples.filter((example) => example.slug === slug)) {
          const { module, features } = example;
          const card = page.locator(`[data-example-module="${module}"]`);
          const setup = card.locator("[data-example-cargo]");
          const touch = slug === "sidebar" || slug === "hero" || narrowActions.includes(module) || [
            "alert_actions", "attachment_states", "badge_composition", "chart_bar", "dialog_form", "dialog_share", "footer_newsletter", "indicator_counts", "skeleton_card", "stat_actions",
            "steps_checkout", "steps_clickable", "tooltip_sides", "tooltip_shortcut",
          ].includes(module) || [
            "accordion", "alert-dialog", "button", "button-group", "calendar", "card", "carousel", "checkbox", "code-tabs", "collapsible", "color-picker", "combobox", "command", "context-menu", "date-picker",
            "date-time-picker", "drawer", "dropdown", "empty", "file-input", "input-group", "item", "join", "menu", "menubar", "native-select", "navbar", "number-input", "pagination", "popover", "radial-progress", "rating", "select", "toggle", "toggle-group",
            "message-scroller", "resizable", "sheet", "slider", "swap", "switch", "tabs", "tags-input", "text-rotate", "theme-controller", "toast", "toolbar", "tree",
          ].includes(slug);
          if (touch) {
            await card.locator("[data-site-density-controls] button").last().click();
          }
          const summary = setup.locator("summary");
          await summary.press("Space");
          await checkExampleOutline(summary);
          const cargo = setup.locator("[data-example-manifest]");
          const manifest = await copy(cargo.locator("[data-site-copy]"), cargo.locator("pre code"));
          if (sourceCopy) {
            const shell = setup.locator("[data-example-commands]");
            const commands = await copy(shell.locator("[data-site-copy]"), shell.locator("pre code"));
            assert.equal(commands, `dxui init\ndxui add ${features.join(" ")}`, module);
            assert.equal(manifest, sourceManifest({ script: example.siteScript, web: example.web }), module);
          } else {
            assert.ok(manifest.includes(`version = "${version}"`), module);
            assert.deepEqual(JSON.parse(/^features = (.+)$/m.exec(manifest)[1]), features, module);
            assert.ok(manifest.endsWith(webManifest(example.web)), module);
          }
          const main = setup.locator("[data-example-entry]");
          const entry = await copy(main.locator("[data-site-copy]"), main.locator("pre code"));
          const call = example.demo + (example.bilingual && lang === "zh" ? " { zh: true }" : " {}");
          assert.ok(entry.includes(call), module);
          if (touch) {
            assert.match(entry, /UiDensity::Touch/);
          }
          await card.getByRole("tab", { name: lang === "zh" ? "代码" : "Code", exact: true }).first().click();
          const source = card.locator("[data-site-example-source]");
          const body = await copy(source.locator("..").locator("[data-site-copy]"), source);
          assert.equal(body, sourceCopy ? wiring + example.body : readFileSync(`site/src/examples/${module}.rs`, "utf8"), module);
          const recipe = { manifest, body, entry, web };
          if (lang === "zh") {
            const english = entry.replace(call, example.demo + " {}");
            assert.deepEqual({ ...recipe, entry: english }, copied.get(module), module);
          }
          copied.set(module, recipe);
        }
        assert.deepEqual(await csp.violations(), []);
      }
    }
    if (playground) {
      for (const { module, slug } of examples) {
        const recipe = await configurePlayground(page, server.url, slug, module, copied.get(module), csp);
        copied.set(module, { ...recipe, slug });
      }
    }
    return copied;
  } finally {
    await browser.close();
    await server.stop();
  }
}

function webManifest(lines) {
  return lines.length ? `\n\n[target.'cfg(target_arch = "wasm32")'.dependencies]\n${[...new Set(lines)].join("\n")}` : "";
}

function sourceManifest({ script, web = [] }) {
  const dependencies = script ? ['serde_json = "1"', 'wasm-bindgen = "0.2"', ...web] : web;
  return '[dependencies]\ndioxus = "0.7"' + (script ? '\nserde = "1"' : "") + webManifest(dependencies);
}

function buildCli() {
  const output = execFileSync("cargo", ["build", "-p", "dioxus-shadcn-cli", "--message-format=json"], { encoding: "utf8" });
  return output.trim().split("\n").map((line) => JSON.parse(line)).find((item) => item.target?.name === "dxui" && item.executable).executable;
}

function blockRecipe(block) {
  const { module } = block;
  return {
    manifest: sourceManifest(block),
    web: '[features]\nweb = ["dioxus/web"]',
    body: wiring + "pub mod blocks;\nuse dioxus::prelude::*;",
    entry: `fn main() {
  dioxus::launch(|| rsx! {
    document::Stylesheet { href: asset!("/assets/app.css") }
    blocks::${module}::${screens[module]} {}
  });
}`,
  };
}

async function checkCustomization(page, module) {
  const { expect } = await import("@playwright/test");
  const input = page.getByRole("textbox");
  const colors = new Set();
  for (const [theme, scheme] of [["nord", "light"], ["dracula", "dark"]]) {
    await page.evaluate((name) => document.documentElement.dataset.theme = name, theme);
    await expect(page.locator("html")).toHaveCSS("color-scheme", scheme);
    await expect(input).toHaveCSS("border-radius", "13px");
    await expect(input).toHaveCSS("padding-left", "19px");
    colors.add(await input.evaluate(async (field) => {
      await Promise.all(field.getAnimations().map((animation) => animation.finished));
      return getComputedStyle(field).backgroundColor;
    }));
  }
  assert.equal(colors.size, 2, "Input background must follow the theme");

  const dialog = module === "dialog_form";
  const controls = page.locator(dialog ? 'input, [role="dialog"]' : "input, tbody tr");
  await expect(controls).toHaveCount(dialog ? 2 : 9);
  await checkTransitions(page, controls, module);
}

async function checkTransitions(page, controls, module) {
  const transitions = () => controls.evaluateAll((items) => items
    .filter((item) => getComputedStyle(item).transitionProperty !== "none")
    .map((item) => item.tagName));
  assert.equal((await transitions()).length, await controls.count(), module + " normal transitions");
  await page.emulateMedia({ reducedMotion: "reduce" });
  assert.deepEqual(await transitions(), [], module + " reduced motion");
  await page.emulateMedia({ reducedMotion: "no-preference" });
  await page.evaluate(() => document.documentElement.dataset.dxuiMotion = "off");
  assert.deepEqual(await transitions(), [], module + " local motion opt-out");
}

async function runApp(cwd, module, features, recipe) {
  const { compilePreviewCss } = await import("./preview-tailwind.mjs");
  const { accessibilityViolations, checkButtonGroupEdges, checkChatComposer, checkEarlyDialogClose, checkExampleOutline, checkExampleRing, checkFieldFocus,
    checkColorPickerFocus, checkDialogCloseFocus, checkForcedCommand, checkForcedListbox, checkInputGroupFocus, checkMenuIndicators, checkNumberInputFocus, checkOtpSelection, checkRatingStars, emptyOverflow,
    focusEarlyDialogAction, hitGrid, launchBrowser, messageOverflow, navigationOverflow, previewTextOverflow, serveDioxusWebWithStrictCsp, setDarkTheme, watchCspViolations } =
    await import("./browser-check-support.mjs");
  const { expect } = await import("@playwright/test");
  let body = recipe.body;
  if (customize) {
    const classes = "rounded-[13px] px-[19px]";
    body = module === "dialog_form"
      ? body.replace("Input {", `Input { class: "${classes}",`)
      : body.replace('class: "max-w-xs"', `class: "max-w-xs ${classes}"`);
    assert.notEqual(body, recipe.body, module);
  }
  writeFileSync(join(cwd, "src/main.rs"), `${body}\n${recipe.entry}\n`);
  // Save the manifest first. Crate mode needs cargo metadata for @source.
  execFileSync(cli, ["init"], { cwd });
  if (sourceCopy) execFileSync(cli, ["add", ...features], { cwd });
  if (customize) execFileSync(cli, ["theme", "add", "nord", "dracula"], { cwd });
  copyFileSync("examples/web-demo/index.html", join(cwd, "index.html"));
  mkdirSync(join(cwd, "node_modules"));
  symlinkSync(join(process.cwd(), "node_modules/tailwindcss"), join(cwd, "node_modules/tailwindcss"), "junction");
  const css = await compilePreviewCss(join(cwd, "assets/dioxus-shadcn.css"), cwd);
  writeFileSync(join(cwd, "assets/app.css"), css);
  const packageName = `dxui-${module.replaceAll("_", "-")}`;
  const server = serveDioxusWebWithStrictCsp({ packageName, cwd, port: 45252 });
  const browser = await launchBrowser("scripts/example-installs-verify.mjs");
  try {
    await server.ready();
    const page = await browser.newPage({ permissions: ["clipboard-read", "clipboard-write"] });
    const csp = await watchCspViolations(page);
    const statusExample = ["status_presence", "status_sizes", "spinner_sizes", "loading_variants"].includes(module);
    await page.goto(server.url);
    if (playground) {
      await checkPlaygroundApp(page, recipe.slug, recipe.classes, csp);
      console.log(`[${mode}] ${recipe.slug} configured Web app matched its preview at 320 and 375 px under strict CSP`);
      return;
    }
    if (["dialog_form", "dialog_share", "drawer_basic", "drawer_actions", "sheet_side", "sheet_filter"].includes(module)) {
      await page.setViewportSize({ width: 320, height: 568 });
      await checkDialogCloseFocus(page.locator("#main"), module);
    }
    if (module.startsWith("date_picker_") || module.startsWith("date_time_picker_")) {
      const { checkDatePickerFocus } = await import("./browser-check-support.mjs");
      await page.setViewportSize({ width: 320, height: 640 });
      await checkDatePickerFocus(page.locator("#main"), module);
    }
    if (module === "chat") {
      await checkChatComposer(page.locator("#main"));
    } else if (Object.hasOwn(screens, module)) {
      await expect(page.locator("main")).toHaveCount(1);
      await expect(page.getByRole("main")).toHaveCount(1);
      await expect(page.locator("main")).toContainText(module === "dashboard" ? "Refund rate" : "Get early access");
      // The stylesheet loads after the first render and starts color transitions.
      await expect(page.locator("header").first()).toHaveCSS("display", "flex");
      for (const dark of [false, true]) {
        await setDarkTheme(page, dark);
        assert.deepEqual(await accessibilityViolations(page), []);
      }
      if (module === "dashboard") {
        const table = page.getByRole("table", { name: "Revenue by month" });
        await expect(table.locator("td:first-of-type")).toHaveText(["Jan", "Feb", "Mar", "Apr", "May", "Jun"]);
        await expect(table.locator("td:last-of-type")).toHaveText(["$18k", "$22k", "$19k", "$27k", "$31k", "$36k"]);
        const terms = page.locator("main dl dt");
        await expect(terms).toHaveCount(4);
        const tops = await terms.evaluateAll((items) => items.map((item) => item.getBoundingClientRect().top));
        assert.equal(new Set(tops).size, 1, "The four metrics should fit in one row at 1280px");
      }
    } else if (["alert_actions", "alert_variants", "alert_status"].includes(module) || module.startsWith("attachment_") || module.startsWith("hero_") ||
        module.startsWith("badge_") || module.startsWith("file_input_") || module.startsWith("slider_") || module.startsWith("toast_") ||
        statusExample || ["aspect_ratio_basic", "code_tabs_compare", "diff_compare", "direction_rtl", "dock_phone", "fab_speed_dial", "filter_pills", "hover_gallery_product", "indicator_counts", "link_variants", "marker_variants", "message_scroller_chat", "resizable_panels", "stack_cards"].includes(module)) {
      const {
        checkAlertActions, checkAlertMessages, checkAspectRatioExample, checkAttachmentGallery, checkAttachmentStates, checkBadgeComposition, checkBadgeLabels,
        checkCodeTabsExample, checkDiffExample, checkDirectionExample, checkDocumentPicker, checkDropzone, checkFabExample, checkFilterExample, checkHero, checkIndicator, checkMarker, checkPhoneDock,
        checkHoverGalleryExample, checkLinkExample, checkMessageScrollerExample, checkResizableExample, checkSliderExample, checkStackExample, checkStatusExample, checkToastExample,
      } = await import("./browser-check-support.mjs");
      const root = page.locator("#main");
      if (module.startsWith("alert_")) await expect(root.getByRole("alert").first()).toHaveCSS("border-width", "1px");
      else if (module === "aspect_ratio_basic") await expect(root.getByRole("img").first()).toHaveCSS("object-fit", "cover");
      else if (module.startsWith("attachment_")) await expect(root.locator("[data-orientation]").first()).toHaveCSS("display", "flex");
      else if (module.startsWith("badge_")) await expect(root.locator("span").first()).toHaveCSS("font-weight", "600");
      else if (module === "code_tabs_compare") await expect(root.getByRole("tablist")).toHaveCSS("display", "flex");
      else if (module === "diff_compare") await expect(root.getByRole("slider")).toHaveCSS("position", "absolute");
      else if (module === "dock_phone") await expect(root.locator("nav")).toHaveCSS("position", "relative");
      else if (module === "fab_speed_dial") await expect(root.getByRole("button")).toHaveCSS("width", "56px");
      else if (module === "filter_pills") await expect(root.getByRole("radio").first()).toHaveCSS("min-height", "44px");
      else if (module.startsWith("file_input_")) await expect(root.locator("input")).toHaveCSS("min-height", "44px");
      else if (module === "hover_gallery_product") await expect(root.locator("[data-active-index]")).toHaveCSS("display", "grid");
      else if (module === "indicator_counts") await expect(root.getByRole("button").locator("..")).toHaveCSS("position", "relative");
      else if (module === "link_variants") await expect(root.getByRole("link").first()).toHaveCSS("min-height", "44px");
      else if (module === "marker_variants") await expect(root.locator("[data-variant]").first()).toHaveCSS("display", "flex");
      else if (module === "message_scroller_chat") await expect(root.locator("[data-intent]")).toHaveCSS("display", "flex");
      else if (module === "resizable_panels") await expect(root.getByRole("separator")).toHaveCSS("position", "relative");
      else if (module.startsWith("slider_")) await expect(root.locator("[data-orientation]").first()).toHaveCSS("position", "relative");
      else if (module === "direction_rtl" || module === "stack_cards") await expect(root.getByRole("button").first()).toHaveCSS("min-height", "44px");
      else if (statusExample) await expect(root.locator(":scope > [lang]")).toHaveCSS("display", "grid");
      else if (module.startsWith("toast_")) await expect(root.getByRole("region")).toHaveCSS("position", "fixed");
      else await expect(root.locator("section")).toHaveCSS("display", "grid");
      await page.setViewportSize({ width: 320, height: 560 });
      await root.evaluate((el) => {
        el.style.width = "206px";
        document.documentElement.style.fontSize = "200%";
      });
      if (module === "alert_actions") await checkAlertActions(root, "zh");
      else if (module.startsWith("alert_")) await checkAlertMessages(root, module, "zh");
      else if (module === "aspect_ratio_basic") await checkAspectRatioExample(root, "zh");
      else if (module === "attachment_gallery") await checkAttachmentGallery(root, "zh");
      else if (module === "attachment_states") await checkAttachmentStates(root, "zh");
      else if (module === "badge_composition") await checkBadgeComposition(root, "zh");
      else if (module.startsWith("badge_")) await checkBadgeLabels(root, module, "zh");
      else if (module === "code_tabs_compare") await checkCodeTabsExample(root, "zh");
      else if (module === "diff_compare") await checkDiffExample(root, "zh");
      else if (module === "direction_rtl") await checkDirectionExample(root, "zh");
      else if (module === "dock_phone") await checkPhoneDock(root, "zh");
      else if (module === "fab_speed_dial") await checkFabExample(root, "zh");
      else if (module === "filter_pills") await checkFilterExample(root, "zh");
      else if (module === "file_input_upload") await checkDocumentPicker(root, "zh");
      else if (module === "file_input_dropzone") await checkDropzone(root, "zh");
      else if (module === "hover_gallery_product") await checkHoverGalleryExample(root, "zh");
      else if (module === "indicator_counts") await checkIndicator(root, "zh");
      else if (module === "link_variants") await checkLinkExample(root, "zh");
      else if (module === "marker_variants") await checkMarker(root, "zh");
      else if (module === "message_scroller_chat") await checkMessageScrollerExample(root, "zh");
      else if (module === "resizable_panels") await checkResizableExample(root, "zh");
      else if (module.startsWith("slider_")) await checkSliderExample(root, module, "zh");
      else if (module === "stack_cards") await checkStackExample(root, "zh");
      else if (statusExample) await checkStatusExample(root, module, "zh");
      else if (module.startsWith("toast_")) await checkToastExample(root, module, "zh");
      else await checkHero(root, module, "zh");
    } else if (module === "sidebar_collapsible" || module === "sidebar_right_rail") {
      const { checkSidebar } = await import("./browser-check-support.mjs");
      const root = page.locator("#main");
      const trigger = root.locator("button[aria-expanded]");
      await expect(trigger).toHaveCSS("min-height", "44px");
      assert.deepEqual((await trigger.evaluate(hitGrid)).misses, []);
      await root.evaluate((el) => {
        // Match the focusable preview tab panel on the site.
        el.tabIndex = -1;
        el.style.width = "206px";
        document.documentElement.style.fontSize = "200%";
      });
      await checkSidebar(root, module, "zh");
    } else if (narrowActions.includes(module)) {
      const { checkNarrowAction } = await import("./browser-check-support.mjs");
      const root = page.locator("#main");
      await expect(root.locator("button").first()).toHaveCSS("min-height", "48px");
      await page.setViewportSize({ width: 320, height: 560 });
      await root.evaluate((el) => {
        el.style.width = "206px";
        document.documentElement.style.fontSize = "200%";
      });
      await checkNarrowAction(root, module, "zh");
    } else if (module === "alert_dialog_confirm" || module === "alert_dialog_input") {
      const { checkAlertDialogFocus } = await import("./browser-check-support.mjs");
      await page.setViewportSize({ width: 320, height: 568 });
      await checkAlertDialogFocus(page.locator("#main"), module === "alert_dialog_input");
    } else if (module === "dialog_form") {
      const trigger = page.getByRole("button", { name: "重命名项目" });
      await expect(trigger).toHaveCSS("min-height", "48px");
      await checkEarlyDialogClose(trigger);
      await focusEarlyDialogAction(trigger);
      await expect(page.getByRole("button", { name: "保存", exact: true })).toBeFocused();
      await page.keyboard.press("Enter");
      await expect(trigger).toBeFocused();
      await trigger.click();
      const dialog = page.getByRole("dialog", { name: "重命名项目" });
      await expect(dialog).toHaveCSS("position", "fixed");
      if (customize) await checkCustomization(page, module);
      await dialog.getByLabel("项目名称", { exact: true }).fill("Atlas");
      await dialog.getByRole("button", { name: "保存" }).click();
      await expect(dialog).toBeHidden();
      await expect(page.getByText("项目：Atlas")).toBeVisible();
      await expect(trigger).toBeFocused();
    } else if (module === "join_items" || module === "join_vertical") {
      const input = page.getByRole("textbox");
      await expect(input).toHaveCSS("display", "flex");
      await input.evaluate((el) => el.parentElement.dir = "rtl");
      await expect(input).toHaveCSS("border-top-left-radius", "0px");
      await expect(input).not.toHaveCSS("border-top-right-radius", "0px");
      await page.setViewportSize({ width: 320, height: 640 });
      await page.evaluate(() => document.documentElement.style.fontSize = "200%");
      assert.ok(await input.evaluate((el) => el.clientWidth >= 240 &&
        el.getBoundingClientRect().bottom === el.nextElementSibling.getBoundingClientRect().top));
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 320);
      if (module === "join_items") {
        const first = page.getByRole("group").getByText("1", { exact: true });
        await page.getByRole("button", { name: "下一页" }).click();
        await expect(first).toHaveCSS("height", "96px");
        await expect(first).toHaveCSS("margin-left", "0px");
        await first.click();
        await expect(first).toHaveAttribute("aria-current", "page");
        await page.getByLabel("搜索 Rust 包").fill("serde");
        await page.getByRole("button", { name: "搜索" }).click();
        await expect(page.getByRole("listitem")).toHaveText(["serde", "serde_json"]);
      } else {
        const overlays = page.getByRole("button", { name: "浮层" });
        await overlays.click();
        await expect(overlays).toHaveCSS("margin-top", "0px");
        await page.getByLabel("筛选组件").fill("dia");
        await expect(page.getByRole("listitem")).toHaveText(["Dialog"]);
        await page.getByRole("button", { name: "清空" }).click();
        await expect(page.getByLabel("筛选组件")).toBeFocused();
      }
    } else if (module === "card_basic" || module === "card_variants" || module === "card_media") {
      await page.setViewportSize({ width: 320, height: 640 });
      await page.evaluate(() => document.documentElement.style.fontSize = "200%");
      const buttons = page.getByRole("button");
      const status = page.getByRole("status");
      await expect(buttons.first()).toHaveCSS("min-height", "96px");
      if (module === "card_basic") {
        const name = page.getByLabel("项目名称");
        await name.fill(" Atlas ");
        await name.press("Enter");
        await expect(status).toContainText("已保存");
        await name.fill("Test");
        await page.getByRole("button", { name: "还原" }).click();
        await expect(name).toHaveValue("Atlas");
      } else {
        await expect(buttons).toHaveCount(4);
        await buttons.last().click();
        await expect(buttons.last()).toHaveAttribute("aria-pressed", "true");
        await expect(status).toContainText(module === "card_media" ? "1 / 4" : "CardVariant::Muted");
        if (module === "card_media") {
          await page.setViewportSize({ width: 768, height: 640 });
          const side = page.locator('[data-layout="side"]');
          await expect(side.locator("figure")).toHaveCSS("width", "766px");
          assert.ok(await side.evaluate((card) => card.scrollWidth === card.clientWidth));
          await page.setViewportSize({ width: 320, height: 640 });
        }
      }
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 320);
    } else if (module === "button_variants") {
      const dash = page.getByRole("button", { name: "虚线" });
      await expect(dash).toHaveCSS("min-height", "48px");
      await page.keyboard.press("Tab");
      const first = page.getByRole("button").first();
      await expect(first).toBeFocused();
      await expect(first).toHaveCSS("--tw-ring-offset-width", "2px");
      await dash.press("Enter");
      await expect(page.getByRole("status")).toContainText("ButtonVariant::Dash");
    } else if (module === "button_sizes") {
      const add = page.getByRole("button", { name: "添加项目（小号）" });
      await expect(add).toHaveCSS("height", "48px");
      await add.click();
      await expect(page.getByRole("status")).toContainText("已添加 1 项");
    } else if (module === "button_icons") {
      await page.getByRole("button", { name: "添加任务" }).click();
      const link = page.getByRole("link", { name: "下载" });
      await expect(link).toHaveCSS("min-height", "48px");
      const [file] = await Promise.all([page.waitForEvent("download"), link.click()]);
      assert.equal(readFileSync(await file.path(), "utf8"), "项目 1\n1 个任务\n");
      await page.getByRole("button", { name: "保存更改" }).click();
      await expect(page.getByRole("button", { name: "保存中…" })).toBeDisabled();
      await expect(page.getByRole("status")).toContainText("已在预览中保存");
    } else if (module === "radio_group_basic") {
      const free = page.getByRole("radio", { name: "免费版" });
      const pro = page.getByRole("radio", { name: "专业版" });
      await page.emulateMedia({ forcedColors: "active" });
      await expect(pro).toBeChecked();
      await pro.press("ArrowDown");
      await expect(free).toBeFocused();
      await expect(free).toBeChecked();
      await expect(free).toHaveCSS("outline-style", "solid");
      await expect(pro.locator("span")).toBeHidden();
      await expect(free.locator("span")).toBeVisible();
    } else if (module === "toggle_basic") {
      const bold = page.getByRole("button", { name: "加粗" });
      await expect(bold).toHaveCSS("min-height", "44px");
      await bold.press("Enter");
      await expect(page.getByText("随手笔记")).toHaveCSS("font-weight", "700");
      await expect(page.getByRole("button", { name: "下划线" })).toBeDisabled();
    } else if (module === "toggle_sizes") {
      const small = page.getByRole("button", { name: "小号" });
      await expect(small).toHaveCSS("min-height", "44px");
      await small.click();
      await expect(page.getByRole("status")).toHaveText("已选择大号");
    } else if (module === "toggle_group_single" || module === "toggle_group_formatting") {
      await page.setViewportSize({ width: 320, height: 640 });
      const single = module === "toggle_group_single";
      const group = page.getByRole("group", { name: single ? "文本对齐" : "文本格式" });
      const first = group.getByRole("button").first();
      await expect(first).toHaveCSS("min-height", "44px");
      await first.press("End");
      const last = group.getByRole("button", { name: single ? "右对齐" : "代码" });
      await expect(last).toBeFocused();
      await page.keyboard.press("Enter");
      await expect(last).toHaveAttribute("aria-pressed", "true");
      await expect(page.getByRole("status")).toContainText(single ? "右对齐" : "加粗、斜体、代码");
      await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
      assert.ok(await group.evaluate((el) => el.scrollWidth <= el.clientWidth && document.documentElement.scrollWidth <= innerWidth));
    } else if (module === "theme_controller_picker") {
      await expect(page.locator("[data-dxui-theme-controller]")).toHaveCount(1);
      const dark = page.getByRole("button", { name: "深色" });
      await expect(dark).toHaveCSS("min-height", "44px");
      await dark.press("Enter");
      await expect(page.locator("html")).toHaveClass(/\bdark\b/);
      await expect.poll(() => page.evaluate(() => localStorage.getItem("dxui-theme"))).toBe("dark");
      await page.reload();
      await expect(dark).toHaveAttribute("aria-pressed", "true");
      await dark.press("Space");
      await expect(page.getByRole("status")).toHaveText("当前主题为深色");
      await page.getByRole("button", { name: "浅色" }).click();
      await expect(page.locator("html")).not.toHaveClass(/\bdark\b/);
    } else if (module === "input_group_addons") {
      await checkInputGroupFocus(page.locator("#main"));
      await expect(page.getByRole("button", { name: "清空" })).toHaveCSS("min-height", "44px");
      assert.deepEqual((await page.getByRole("button", { name: "清空" }).evaluate(hitGrid)).misses, []);
      const parts = page.locator("#main [data-invalid], #main button");
      await expect(parts).toHaveCount(5);
      await checkTransitions(page, parts, module);
    } else if (module === "command_palette") {
      await page.setViewportSize({ width: 320, height: 568 });
      const input = page.getByRole("combobox", { name: "筛选命令" });
      await expect(input).toHaveCSS("min-height", "44px");
      await checkForcedCommand(input, "command-palette-calendar", "command-palette-search");
      await input.click();
      await expect(input).toBeFocused();
      await page.keyboard.type("bill");
      await expect(page.getByRole("option")).toHaveAccessibleName("账单");
      await page.keyboard.press("Enter");
      await expect(page.getByRole("status").last()).toHaveText("已选择账单");
      const palette = page.locator("[data-dxui-listbox]");
      await checkExampleRing(input, palette);
      assert.ok(await palette.evaluate((el) => {
        const box = el.getBoundingClientRect();
        return box.top >= 2 && box.left >= 2 && box.right <= innerWidth - 2;
      }));
    } else if (module === "command_dialog") {
      await page.setViewportSize({ width: 320, height: 640 });
      const trigger = page.getByRole("button", { name: "打开命令面板" });
      await page.evaluate(() => navigator.clipboard.writeText("pending"));
      await trigger.press("Enter");
      const field = page.getByRole("combobox", { name: "筛选安装命令" });
      await expect(field).toBeFocused();
      await checkForcedCommand(field, "command-dialog-command", "command-dialog-dialog");
      await checkExampleOutline(field, "-2px");
      await expect(field).toBeInViewport({ ratio: 1 });
      for (const key of ["ArrowDown", "Enter", "Escape"]) {
        await field.dispatchEvent("keydown", { key, isComposing: true });
        await expect(field).toBeFocused();
        await expect(field).toHaveAttribute("aria-activedescendant", "command-dialog-command");
      }
      await expect.poll(() => page.evaluate(() => navigator.clipboard.readText())).toBe("pending");
      await field.fill("示例");
      await expect(page.getByRole("option")).toHaveCount(1);
      await page.keyboard.press("Enter");
      await expect(trigger).toBeFocused();
      await expect.poll(() => page.evaluate(() => navigator.clipboard.readText())).toBe("dxui add command button dialog");
      await expect(page.getByRole("status")).toContainText("已复制");
    } else if (["timeline_release", "timeline_cards", "timeline_compact"].includes(module)) {
      assert.deepEqual(features, module === "timeline_cards" ? ["timeline", "badge"] : ["timeline"]);
      const name = {
        timeline_release: "手册发布记录",
        timeline_cards: "地图更新",
        timeline_compact: "部署日志",
      }[module];
      await page.setViewportSize({ width: 320, height: 640 });
      const events = page.getByRole("list", { name });
      await expect(events.getByRole("listitem")).toHaveCount(3);
      if (module === "timeline_release") {
        await expect(page.getByRole("list", { name: "项目里程碑" }).locator("time")).toHaveText(["7月", "8月", "9月", "10月"]);
      }
      await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
      assert.ok(await page.locator("ol li").evaluateAll((items) => document.documentElement.scrollWidth <= innerWidth &&
        items.every((item) => item.scrollWidth <= item.clientWidth + 1 && item.lastElementChild.clientWidth >= 64)));
    } else if (module === "scroll_area_tags") {
      assert.deepEqual(features, ["scroll-area"]);
      await page.setViewportSize({ width: 320, height: 640 });
      const view = page.getByRole("region", { name: "版本标签" });
      await expect(view.getByRole("listitem")).toHaveCount(30);
      await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
      assert.ok(await view.evaluate((el) => document.documentElement.scrollWidth <= innerWidth &&
        el.scrollWidth === el.clientWidth && el.scrollHeight > el.clientHeight));
      await view.press("End");
      await expect(view.getByRole("listitem").last()).toBeInViewport({ ratio: 1 });
    } else if (["hover_3d_card", "hover_3d_intensity"].includes(module)) {
      await page.setViewportSize({ width: 320, height: 720 });
      const cards = page.locator("[data-hover-3d-active]");
      const single = module === "hover_3d_card";
      await expect(cards).toContainText(single ? ["试试倾斜"] : ["轻微", "默认", "强烈"]);
      for (const [index, angle] of (single ? [10] : [5, 10, 15]).entries()) {
        const card = cards.nth(index);
        if (!single) await expect(card).toContainText(`${angle}°`);
        await card.hover({ position: { x: 20, y: 20 } });
        await expect(card).toHaveAttribute("data-hover-3d-active", "true");
        await page.mouse.move(0, 0);
        await expect(card).toHaveAttribute("data-hover-3d-active", "false");
      }
      await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
      assert.ok(await cards.evaluateAll((items) => document.documentElement.scrollWidth <= innerWidth &&
        items.every((item) => item.firstElementChild.scrollWidth <= item.clientWidth + 1)));
    } else if (["tabs_account", "tabs_vertical", "tabs_underline"].includes(module)) {
      await page.setViewportSize({ width: 320, height: 640 });
      const tabs = page.getByRole("tab");
      await expect(tabs.first()).toHaveCSS("min-height", "44px");
      for (const button of await page.locator('[role="tab"]:enabled').all()) {
        assert.deepEqual((await button.evaluate(hitGrid)).misses, []);
      }
      await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
      if (module === "tabs_account") {
        const billing = tabs.last();
        await expect(billing).toBeDisabled();
        await expect(page.locator('[role="tabpanel"][data-value="billing"]')).toHaveAttribute("id", await billing.getAttribute("aria-controls"));
        await page.getByLabel("姓名").fill("Ada 张");
        await tabs.first().press("End");
        await expect(tabs.nth(1)).toBeFocused();
        await page.getByLabel("新密码").fill("sample-pass");
        await tabs.nth(1).press("ArrowRight");
        await expect(tabs.first()).toBeFocused();
        await expect(page.getByLabel("姓名")).toHaveValue("Ada 张");
      } else if (module === "tabs_vertical") {
        await tabs.first().press("ArrowUp");
        await expect(tabs.last()).toBeFocused();
        await expect(page.getByRole("tabpanel")).toContainText("自动部署");
      } else {
        await tabs.first().press("ArrowRight");
        await expect(page.getByRole("tabpanel", { name: /问题/ })).toContainText("3 个");
        await tabs.last().press("Enter");
        await expect(page.locator("code")).toHaveText('Badge { "测试版" }');
      }
      assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
    } else if (["stat_revenue", "stat_vertical", "stat_actions"].includes(module)) {
      await page.setViewportSize({ width: 320, height: 640 });
      const list = page.locator("dl");
      const values = list.locator("dt + dd");
      if (module === "stat_vertical") {
        await expect(list).not.toHaveAttribute("tabindex");
      } else {
        await expect(list).toHaveAttribute("tabindex", "0");
        await page.emulateMedia({ forcedColors: "active" });
        await page.keyboard.press("Tab");
        await expect(list).toBeFocused();
        await expect(list).toHaveCSS("outline-style", "solid");
        await page.emulateMedia({ forcedColors: "none" });
      }
      if (module === "stat_actions") {
        await page.getByRole("button", { name: "增加 $100" }).press("Enter");
        await page.getByRole("button", { name: "用量" }).press("Space");
        await expect(list).toContainText("本月已用 $60");
        await page.getByRole("button", { name: "提现" }).press("Enter");
        await expect(values).toHaveText(["$1340", "$0"]);
        await page.getByRole("button", { name: "撤销" }).press("Enter");
        await expect(values).toHaveText(["$1340", "$860"]);
      } else if (module === "stat_revenue") {
        await expect(list.locator("dt")).toHaveText(["营收", "订阅数", "流失率"]);
        await expect(values).toHaveText(["$45,231", "2,350", "1.2%"]);
      } else {
        await expect(list.locator("dt")).toHaveText(["活跃节点", "构建耗时", "剩余错误预算"]);
        await expect(values).toHaveText(["48", "14.2s", "99.4%"]);
      }
      await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
      assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
    } else if (["color_picker_swatches", "number_input_cart"].includes(module)) {
      await page.setViewportSize({ width: 320, height: 640 });
      const status = page.getByRole("status");
      if (module === "color_picker_swatches") {
        await checkColorPickerFocus(page.locator("#main"));
        const parts = page.locator("div:has(> input[type=color]), button");
        await expect(parts).toHaveCount(6);
        await checkTransitions(page, parts, module);
        const field = page.getByRole("textbox", { name: "强调色十六进制值" });
        await field.fill("#abc");
        await expect(status.locator("code")).toHaveText(["#AABBCC", "#2563EB"]);
        await field.press("Enter");
        await expect(field).toHaveValue("#AABBCC");
        await expect(status.locator("code")).toHaveText(["#AABBCC", "#AABBCC"]);
      } else {
        await expect(page.getByRole("button", { name: "增加数量" })).toBeEnabled();
        await checkNumberInputFocus(page.locator("#main"));
        const parts = page.locator("div:has(> [role=spinbutton]), button");
        await expect(parts).toHaveCount(6);
        await checkTransitions(page, parts, module);
        await page.getByRole("spinbutton", { name: "单件重量（千克）" }).press("ArrowUp");
        await expect(status).toContainText("5.2 千克");
      }
      await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
      assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
      for (const button of await page.locator("button:enabled").all()) {
        assert.deepEqual((await button.evaluate(hitGrid)).misses, []);
      }
    } else if (["chart_revenue", "chart_traffic", "chart_bar"].includes(module)) {
      await page.setViewportSize({ width: 320, height: 640 });
      const table = page.getByRole("table");
      const notes = { chart_revenue: /^月收入 /, chart_traffic: /^访问来源 /, chart_bar: /^每月会话数 / };
      await expect(page.getByRole("img")).toHaveAccessibleName(notes[module]);
      if (module === "chart_bar") {
        const may = page.getByRole("button", { name: "5月" });
        assert.deepEqual((await may.evaluate(hitGrid)).misses, []);
        await may.press("Space");
        await expect(may).toHaveAttribute("aria-pressed", "true");
        await expect(page.getByRole("status")).toContainText("移动端 2.2万");
        await expect(table.locator("tr").last().locator("th,td")).toHaveText(["移动端", "5月", "2.2万"]);
        await page.getByRole("button", { name: "清除" }).press("Enter");
        await expect(page.getByRole("status")).toHaveText("");
      } else if (module === "chart_revenue") {
        await expect(table.locator("tr").first().locator("th,td")).toHaveText(["收入", "1月", "1.2万"]);
      } else {
        await expect(page.locator("[data-chart-total]")).toContainText("10200");
        await expect(table.locator("tr").first().locator("th,td")).toHaveText(["直接", "41%", "4200"]);
      }
      await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
      assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
    } else if (["steps_checkout", "steps_descriptions", "steps_clickable"].includes(module)) {
      await page.setViewportSize({ width: 320, height: 568 });
      const current = page.locator('li[aria-current="step"]');
      if (module === "steps_checkout") {
        await expect(current.first()).toContainText("配送");
        await page.getByRole("button", { name: "下一步" }).press("Enter");
        await expect(page.getByRole("status")).toContainText("付款");
        await expect(current.last()).toContainText("验证邮箱");
      } else if (module === "steps_descriptions") {
        await expect(current).toContainText("检查文字对比度");
        await expect(current).toContainText("进行中");
      } else {
        const stages = page.getByRole("list").getByRole("button");
        await expect(stages).toHaveCount(3);
        for (const button of await stages.all()) assert.deepEqual((await button.evaluate(hitGrid)).misses, []);
        await stages.nth(1).press("Space");
        await expect(current).toContainText("主题");
        await page.getByRole("button", { name: "继续" }).press("Enter");
        await expect(page.getByRole("status")).toContainText("部署");
      }
      await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
      assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
    } else if (["skeleton_card", "skeleton_list", "skeleton_table"].includes(module)) {
      await page.setViewportSize({ width: 320, height: 568 });
      const status = page.getByRole("status");
      const loading = { skeleton_card: "正在加载个人资料", skeleton_list: "正在加载动态", skeleton_table: "正在加载表格数据" };
      await expect(status).toHaveText(loading[module]);
      const shape = page.locator('[aria-hidden="true"]').first();
      await page.emulateMedia({ reducedMotion: "no-preference" });
      await expect(shape).toHaveCSS("animation-name", "pulse");
      await page.emulateMedia({ reducedMotion: "reduce" });
      await expect(shape).toHaveCSS("animation-name", "none");
      await page.emulateMedia({ reducedMotion: "no-preference" });
      await page.evaluate(() => {
        document.documentElement.dataset.dxuiMotion = "off";
        document.documentElement.style.fontSize = "200%";
      });
      await expect(shape).toHaveCSS("animation-name", "none");
      if (module === "skeleton_card") {
        await page.getByRole("button", { name: "显示资料" }).press("Enter");
        await expect(status).toHaveText("个人资料已加载");
        await expect(page.getByText("林雨", { exact: true })).toBeVisible();
        await page.getByRole("button", { name: "显示骨架" }).press("Space");
        await expect(status).toHaveText(loading[module]);
      }
      assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
    } else if (module === "tree_files") {
      await page.setViewportSize({ width: 320, height: 568 });
      const tree = page.getByRole("tree", { name: "项目文件" });
      const path = page.getByRole("status").locator("code");
      await expect(path).toHaveText("src/main.rs");
      const arrow = tree.locator("[data-dxui-tree-chevron]").nth(1);
      await expect(arrow).toHaveCSS("width", "44px");
      await arrow.click({ position: { x: 43, y: 43 } });
      await expect(path).toHaveText("src/main.rs");
      const file = tree.getByRole("treeitem", { name: "tree.rs", exact: true });
      await file.press("Enter");
      await expect(path).toHaveText("src/components/tree.rs");
      await page.getByRole("button", { name: "全部展开" }).click();
      await expect(tree.getByRole("treeitem")).toHaveCount(8);
      await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
      assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
      await page.getByRole("button", { name: "全部收起" }).click();
      await expect(file).toBeHidden();
      await expect(path).toHaveText("src/components/tree.rs");
    } else if (module === "rating_review") {
      await page.setViewportSize({ width: 320, height: 568 });
      const quality = page.getByRole("radiogroup", { name: "商品质量" });
      const service = page.getByRole("radiogroup", { name: "客户服务" });
      const five = service.getByRole("radio").nth(4);
      await expect(five).toHaveCSS("width", "44px");
      await expect(five).toHaveCSS("mask-size", /^24px(?: auto)?$/);
      await five.click({ position: { x: 43, y: 43 } });
      await expect(five).toBeChecked();
      await five.press("ArrowDown");
      await expect(page.getByText("6 / 10", { exact: true })).toBeVisible();
      await checkRatingStars(page.locator("#main"));
      await quality.getByRole("radio").first().click();
      await expect(page.getByText("1 / 5", { exact: true })).toBeVisible();
      await expect(service.getByRole("radio").nth(5)).toBeChecked();
      await expect(page.getByRole("img", { name: "已购用户均分，5 星中 4 星" })).toBeVisible();
      await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
      assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
    } else if (module === "breadcrumb_basic" || module === "breadcrumb_custom") {
      await page.setViewportSize({ width: 320, height: 568 });
      const basic = module === "breadcrumb_basic";
      const nav = page.getByRole("navigation", { name: basic ? "组件路径" : "文件路径" });
      const link = nav.getByRole("link", { name: basic ? "组件目录" : "文件管理器" });
      await expect(link).toHaveAttribute("href", basic
        ? "https://ui.dioxuspress.dev/?lang=zh#catalog"
        : "https://ui.dioxuspress.dev/blocks/files?lang=zh");
      await expect(nav.locator('[aria-current="page"]')).toHaveText(basic ? "面包屑" : "设计");
      await expect(page.getByRole("link")).toHaveCount(basic ? 2 : 4);
      await expect(link).toHaveCSS("min-height", "44px");
      await nav.evaluate((el) => el.style.setProperty("--dxui-focus", "navy"));
      await nav.getByRole("link").first().press("Tab");
      await expect(link).toBeFocused();
      await expect(link).toHaveCSS("outline-color", "rgb(0, 0, 128)");
      await expect(link).toHaveCSS("transition-property", "none");
      await page.emulateMedia({ reducedMotion: "reduce" });
      await expect(nav.getByRole("link").first()).toHaveCSS("transition-property", "none");
      await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
      assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
    } else if (module === "tooltip_basic") {
      const copy = page.getByRole("button", { name: "复制链接" });
      const url = "https://ui.dioxuspress.dev/components/tooltip";
      await expect(page.locator("code")).toHaveText(url);
      await page.context().clearPermissions();
      await page.context().grantPermissions(["clipboard-read"]);
      await copy.press("Enter");
      const fallback = page.getByRole("textbox", { name: "文档地址" });
      await expect(fallback).toHaveValue(url);
      await checkExampleOutline(copy);
      await page.keyboard.press("Tab");
      await checkExampleOutline(fallback);
      await page.context().grantPermissions(["clipboard-read", "clipboard-write"]);
      await page.evaluate(() => navigator.clipboard.writeText("pending"));
      await copy.press("Enter");
      await expect(page.getByRole("status")).toContainText("已复制");
      await expect(fallback).toHaveCount(0);
      await expect.poll(() => page.evaluate(() => navigator.clipboard.readText())).toBe(url);
    } else if (module === "tooltip_sides") {
      const right = page.getByRole("button", { name: "右侧" });
      await right.focus();
      await expect(page.getByRole("tooltip")).toHaveText("切换右边框");
      await page.keyboard.press("Escape");
      await right.press("Space");
      await expect(right).toHaveAttribute("aria-pressed", "true");
      await expect(page.getByRole("img")).toHaveCSS("border-right-style", "solid");
    } else if (module === "tooltip_shortcut") {
      const bold = page.getByRole("button", { name: "加粗" });
      await expect(bold).toHaveAttribute("aria-keyshortcuts", "B");
      await bold.press("b");
      await expect(page.getByText("文字预览")).toHaveCSS("font-weight", "700");
      await page.getByRole("button", { name: "斜体" }).click();
      await expect(page.getByText("文字预览")).toHaveCSS("font-style", "italic");
    } else if (module === "hover_card_profile") {
      await page.setViewportSize({ width: 320, height: 380 });
      const link = page.getByRole("link", { name: "@dioxus" });
      const panel = page.locator("[data-dxui-hover-content]");
      const summary = page.locator("summary");
      await expect(link).toHaveAttribute("href", "https://dioxuslabs.com");
      await page.evaluate(() => document.documentElement.style.setProperty("--dxui-focus", "navy"));
      await link.focus();
      await expect(panel).toHaveCSS("position", "fixed");
      await page.keyboard.press("ArrowLeft");
      await expect(link).toHaveCSS("outline-color", "rgb(0, 0, 128)");
      const text = await panel.locator("p").innerText();
      assert.match(text, /桌面和移动应用/);
      const box = await panel.boundingBox();
      assert.ok(box.x >= 7 && box.x + box.width <= 313);
      await page.keyboard.press("Escape");
      await expect(panel).toBeHidden();
      await expect(link).toBeFocused();
      await page.keyboard.press("Tab");
      await expect(summary).toBeFocused();
      await expect(summary).toHaveCSS("outline-color", "rgb(0, 0, 128)");
      await page.keyboard.press("Enter");
      await expect(page.locator("details p")).toBeVisible();
      await expect(page.locator("details p")).toHaveText(text);
    } else if (module === "popover_basic") {
      const trigger = page.getByRole("button", { name: "调整宽度" });
      await trigger.press("Enter");
      const input = page.getByLabel("宽度（%）");
      await input.fill("37");
      await expect(page.getByRole("status")).toContainText("37%");
      await input.fill("101");
      await expect(input).toHaveAttribute("aria-invalid", "true");
      await input.press("Escape");
      await expect(input).toBeHidden();
      await expect(page.getByRole("status")).toContainText("37%");
    } else if (module === "popover_filter") {
      const trigger = page.locator("[aria-haspopup=dialog]");
      const rows = page.getByRole("listitem");
      await trigger.click();
      await page.getByRole("button", { name: "重置" }).click();
      await page.getByLabel("已暂停").check();
      await expect(rows).toHaveCount(2);
      await page.getByRole("button", { name: "应用" }).click();
      await expect(rows).toHaveCount(1);
      await expect(rows).toContainText("已暂停");
    } else if (module === "context_menu_basic") {
      const file = page.getByRole("button", { name: "文件操作" });
      await file.press("Shift+F10");
      const copy = page.getByRole("menuitem", { name: "创建副本" });
      await expect(copy).toBeFocused();
      await expect(copy).toHaveCSS("min-height", "44px");
      await page.keyboard.press("Enter");
      await checkExampleOutline(file);
      await expect(page.getByRole("status")).toContainText("副本");
      await file.click();
      await page.getByRole("menuitemcheckbox").click();
      await expect(page.getByRole("status")).toContainText("已加星");
    } else if (module === "context_menu_submenu") {
      const { checkMenuButtonGap } = await import("./browser-check-support.mjs");
      const canvas = page.getByRole("button", { name: "画布操作" });
      await canvas.click();
      await expect(page.getByRole("menuitem", { name: "光线" })).toBeFocused();
      await page.keyboard.press("ArrowRight");
      await page.getByRole("menuitem", { name: "暮色" }).click();
      await expect(canvas).toBeFocused();
      await page.setViewportSize({ width: 320, height: 380 });
      await page.evaluate(() => document.documentElement.style.fontSize = "200%");
      await canvas.press("Space");
      await checkMenuButtonGap(canvas, page.getByRole("menu").first());
      await page.keyboard.press("Escape");
      await checkExampleOutline(canvas);
      await canvas.press("Space");
      await page.getByRole("menuitemradio", { name: "150%" }).click();
      await expect(page.getByRole("status")).toContainText("暮色");
      await expect(page.getByRole("status")).toContainText("150%");
    } else if (module === "menubar_editor") {
      await page.setViewportSize({ width: 320, height: 380 });
      const file = page.getByRole("menuitem", { name: "文件" });
      await expect(file).toHaveCSS("min-height", "44px");
      await file.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
      await file.press("End");
      const view = page.getByRole("menuitem", { name: "视图" });
      await expect(view).toBeFocused();
      await view.press("Control+/");
      await view.press("ArrowDown");
      const numbers = page.getByRole("menuitemcheckbox");
      await expect(numbers).toBeFocused();
      await expect(numbers).toHaveAttribute("aria-checked", "false");
      await expect(page.getByRole("menu")).toBeInViewport({ ratio: 1 });
      await page.keyboard.press("Enter");
      await expect(view).toBeFocused();
      await expect(page.getByRole("status").getByText("1", { exact: true })).toBeVisible();
    } else if (module === "menubar_submenu") {
      await page.setViewportSize({ width: 320, height: 380 });
      const project = page.getByRole("menuitem", { name: "项目" });
      await expect(project).toHaveCSS("min-height", "44px");
      await project.press("ArrowDown");
      await expect(page.getByRole("menuitem", { name: "打开" })).toBeFocused();
      await page.keyboard.press("ArrowRight");
      await expect(page.getByRole("menuitem", { name: "Atlas" })).toBeFocused();
      await page.getByRole("menuitem", { name: "Orbit" }).click();
      await expect(project).toBeFocused();
      await expect(page.getByRole("status")).toContainText("恒星");
      await page.getByRole("menuitem", { name: "布局" }).click();
      await page.getByRole("menuitemradio", { name: "网格" }).click();
      await expect(page.getByRole("list")).toHaveCSS("display", "grid");
    } else if (module === "dropdown_actions") {
      const trigger = page.getByRole("button", { name: "操作" });
      await trigger.click();
      const share = page.getByRole("menuitem", { name: "分享" });
      await expect(share).toHaveCSS("min-height", "44px");
      await expect(page.getByRole("menuitem", { name: "置顶" })).toBeFocused();
      await share.hover();
      await expect(share).toHaveAttribute("aria-expanded", "true");
      await expect(share).toBeFocused();
      await page.keyboard.press("ArrowRight");
      await expect(page.getByRole("menuitem", { name: "仅自己" })).toBeFocused();
      await page.getByRole("menuitem", { name: "团队" }).click();
      await expect(trigger).toBeFocused();
      await expect(page.getByRole("status")).toContainText("团队可见");
    } else if (module === "dropdown_options") {
      await page.setViewportSize({ width: 320, height: 380 });
      const view = page.getByRole("button", { name: "视图" });
      await view.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
      await view.press("Control+/");
      await view.click();
      const bar = page.getByRole("menuitemcheckbox").first();
      await expect(bar).toHaveCSS("min-height", "88px");
      await expect(page.getByRole("menu")).toBeInViewport({ ratio: 1 });
      await expect(bar).toBeFocused();
      await expect(bar).toHaveAttribute("aria-checked", "false");
      await page.keyboard.press("End");
      const right = page.getByRole("menuitemradio", { name: "右侧" });
      await expect(right).toBeFocused();
      await expect(right).toBeInViewport({ ratio: 1 });
      await page.keyboard.press("Enter");
      await expect(view).toBeFocused();
      await expect(page.getByRole("status")).toContainText("面板在右侧");
    } else if (module === "table_striped") {
      await page.setViewportSize({ width: 320, height: 568 });
      await page.evaluate(() => document.documentElement.style.fontSize = "200%");
      const region = page.getByRole("region", { name: "区域性能指标" });
      await expect(region).toHaveCSS("overflow-x", "auto");
      await region.press("ArrowRight");
      await expect.poll(() => region.evaluate((el) => el.scrollLeft)).toBeGreaterThan(0);
      await checkExampleOutline(region);
      assert.ok(await region.evaluate((el) => {
        const box = el.getBoundingClientRect();
        return box.left >= 2 && box.top >= 2 && box.right <= innerWidth - 2;
      }));
    } else if (module === "combobox_search") {
      await page.setViewportSize({ width: 320, height: 568 });
      const field = page.getByRole("combobox", { name: "框架" });
      await checkForcedListbox(field, null, "dioxus");
      await expect(field).toHaveCSS("min-height", "44px");
      assert.ok(await field.evaluate((el) => {
        const box = el.getBoundingClientRect();
        return box.left >= 4 && box.right <= innerWidth - 4;
      }));
      await field.fill("missing");
      await expect(page.getByText("没有匹配项")).toBeVisible();
      await expect(page.getByRole("status")).toHaveText("没有匹配的框架");
      await field.fill("DIO");
      await expect(page.getByRole("status")).toHaveText("1 个结果");
      await page.keyboard.press("ArrowDown");
      await expect(page.locator("[data-highlighted]")).toHaveText("Dioxus");
      await page.keyboard.press("Enter");
      await expect(field).toHaveValue("Dioxus");
      await checkExampleRing(field);
    } else if (module === "combobox_groups") {
      const trigger = page.getByRole("combobox", { name: "默认模型" });
      await checkForcedListbox(trigger, "gemini", "r1");
      await expect(trigger).toHaveCSS("min-height", "44px");
      await trigger.click();
      await expect(page.getByText("推理")).toBeVisible();
      await page.getByRole("option", { name: "DeepSeek R1" }).click();
      await expect(trigger).toHaveText("DeepSeek R1");
      await expect(page.getByRole("status")).toHaveText("已选择 DeepSeek R1");
    } else if (module === "select_basic") {
      const trigger = page.getByRole("combobox", { name: "水果" });
      await checkForcedListbox(trigger, "banana", "grape");
      await expect(trigger).toHaveCSS("min-height", "44px");
      await trigger.click();
      await expect(trigger).toHaveAttribute("aria-activedescendant", /.+/);
      await expect(page.getByRole("option", { name: "樱桃" })).toBeDisabled();
      await page.keyboard.press("ArrowDown");
      await page.keyboard.press("Enter");
      await expect(trigger).toHaveText("葡萄");
    } else if (module === "select_multiple") {
      const trigger = page.getByRole("combobox", { name: "编程语言" });
      await checkForcedListbox(trigger, "rust", "go");
      await expect(trigger).toHaveCSS("min-height", "44px");
      await trigger.press("ArrowDown");
      await expect(trigger).toHaveAttribute("aria-activedescendant", /.+/);
      await page.getByRole("option", { name: "Go" }).click();
      await page.keyboard.press("Escape");
      await expect(trigger).toHaveText("已选 2 项");
      await expect(trigger).toHaveAccessibleDescription("Rust、Go");
    } else if (module === "native_select_basic") {
      const zone = page.getByRole("combobox", { name: "时区" });
      await expect(zone).toHaveCSS("height", "44px");
      await zone.selectOption("new-york");
      await expect(page.getByRole("status")).toContainText("纽约");
      await expect(zone.locator("option:disabled")).toHaveText("上海");
    } else if (module === "menu_docs") {
      const nav = page.getByRole("navigation", { name: "文档" });
      await checkMenuIndicators(nav);
      const button = nav.getByRole("button", { name: "按钮" });
      await expect(button).toHaveCSS("min-height", "44px");
      await button.press("Enter");
      await expect(button).toHaveAttribute("aria-current", "page");
      await nav.getByRole("button", { name: "组件" }).click();
      await expect(button).toBeHidden();
      await expect(page.getByRole("status").locator("code")).toHaveText("dxui add button");
    } else if (module === "toolbar_workbench") {
      const bar = page.getByRole("toolbar", { name: "画布工具" });
      const undo = bar.getByRole("button", { name: "撤销" });
      await expect(undo).toBeDisabled();
      await expect(undo).toHaveCSS("min-height", "44px");
      await bar.getByRole("button", { name: "吸附" }).press("End");
      await expect(bar.getByRole("button", { name: "适配" })).toBeFocused();
      await page.keyboard.press("Enter");
      await expect(page.getByRole("status")).toContainText("100%");
      await undo.press("Enter");
      await expect(undo).toBeFocused();
      await expect(page.getByRole("status")).toContainText("150%");
      await bar.getByRole("button", { name: "重做" }).press("Space");
      await expect(page.getByRole("status")).toContainText("100%");
    } else if (module === "switch_basic" || module === "switch_settings") {
      await page.setViewportSize({ width: 320, height: 720 });
      const controls = page.getByRole("switch");
      await expect(controls).toHaveCount(4);
      for (const control of await controls.all()) {
        assert.deepEqual((await control.evaluate(hitGrid)).misses, []);
      }
      await expect(controls.last()).toBeDisabled();
      await page.evaluate(() => document.documentElement.style.fontSize = "200%");
      if (module === "switch_basic") {
        const wifi = page.getByRole("switch", { name: "无线网络（中号）" });
        await wifi.press("Space");
        await expect(wifi).not.toBeChecked();
        await expect(controls.first()).toBeChecked();
      } else {
        await page.getByText("版本更新", { exact: true }).click();
        await expect(page.getByRole("status")).toHaveText("已开启 1 项可选通知");
        await expect(controls.last()).toHaveAccessibleDescription(/必选.*登录异常/);
      }
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 320);
    } else if (module === "accordion_faq" || module === "accordion_multiple" || module === "accordion_bordered") {
      await page.setViewportSize({ width: 320, height: 760 });
      const triggers = page.locator("h3 button");
      await expect(triggers).toHaveCount(3);
      await triggers.first().press("End");
      await expect(triggers.last()).toBeFocused();
      await triggers.last().press("Space");
      const panels = page.getByRole("region");
      if (module === "accordion_multiple") {
        await expect(panels).toHaveCount(3);
        await page.getByRole("button", { name: "全部收起" }).click();
        await expect(panels).toHaveCount(0);
        await page.getByRole("button", { name: "全部展开" }).click();
        await expect(panels).toHaveCount(3);
      } else {
        await expect(panels).toHaveCount(1);
        await expect(panels).toHaveAccessibleName(module === "accordion_faq" ? "支持深色主题吗？" : /触控/);
      }
      await page.evaluate(() => document.documentElement.style.fontSize = "200%");
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 320);
    } else if (module === "data_table_states") {
      await page.setViewportSize({ width: 320, height: 760 });
      await page.evaluate(() => document.documentElement.style.fontSize = "200%");
      await page.getByRole("button", { name: "下一页" }).press("Enter");
      await expect(page.getByRole("status")).toHaveText("第 2 页，共 3 页");
      await page.getByRole("button", { name: "隐藏日期" }).click();
      await expect(page.getByRole("columnheader")).toHaveCount(3);
      await expect(page.getByRole("table", { name: "发布记录" })).toHaveAttribute("tabindex", "0");
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 320);
    } else if (module === "checkbox_basic") {
      await page.setViewportSize({ width: 320, height: 760 });
      const all = page.getByRole("checkbox", { name: "全选" });
      await expect(all).toHaveJSProperty("indeterminate", true);
      await all.press("Space");
      await expect(page.getByRole("checkbox", { name: "推送" })).toBeChecked();
    } else if (module === "checkbox_cards") {
      await page.setViewportSize({ width: 320, height: 760 });
      await page.evaluate(() => document.documentElement.style.fontSize = "200%");
      const audit = page.getByRole("checkbox", { name: "审计日志" });
      await audit.press("Space");
      await expect(audit).toBeChecked();
      await expect(audit).toHaveAccessibleDescription(/\$19\/月.*工作区/);
      await expect(page.getByRole("status")).toHaveText("已启用 2 项，共 3 项");
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 320);
    } else if (module === "swap_icons" || module === "text_rotate_headline") {
      await page.setViewportSize({ width: 320, height: 760 });
      await page.evaluate(() => document.documentElement.style.fontSize = "200%");
      if (module === "swap_icons") {
        for (const name of ["菜单", "喜欢", "声音"]) {
          const toggle = page.getByRole("button", { name, exact: true });
          await expect(toggle).toHaveAttribute("aria-pressed", String(name === "声音"));
          await toggle.press("Space");
          await expect(toggle).toHaveAttribute("aria-pressed", String(name !== "声音"));
        }
      } else {
        const title = page.locator("[data-active-index]");
        await page.getByRole("button", { name: "移动端" }).press("Enter");
        await expect(title.locator('[aria-hidden="false"]')).toHaveText("移动开发");
        await title.hover();
        await page.getByRole("button", { name: "自动" }).click();
        await expect(title).not.toHaveAttribute("data-active-index", "2", { timeout: 6500 });
        const active = await title.getAttribute("data-active-index");
        await expect(title).not.toHaveAttribute("data-active-index", active, { timeout: 6500 });
      }
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 320);
    } else if (module === "item_list" || module === "kbd_shortcuts") {
      await page.setViewportSize({ width: 320, height: 760 });
      await page.evaluate(() => document.documentElement.style.fontSize = "200%");
      if (module === "item_list") {
        const first = page.getByRole("button", { name: /收藏艾达/ });
        await expect(first).toHaveAttribute("aria-pressed", "false");
        await first.press("Space");
        await expect(page.locator("[data-selected=true]")).toHaveCount(2);
      } else {
        await expect(page.locator("dt").nth(1)).toHaveText("上一个字段");
        await expect(page.locator("kbd")).toHaveText(["Tab", "Shift", "Tab", "Space", "Enter"]);
      }
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 320);
    } else if (module === "navigation_menu_basic" || module === "navigation_menu_mega") {
      await page.setViewportSize({ width: 320, height: 760 });
      await page.evaluate(() => document.documentElement.style.fontSize = "200%");
      const basic = module === "navigation_menu_basic";
      const top = page.getByRole("button", { name: basic ? "文档" : "区块", exact: true });
      if (basic) await top.press("Enter");
      await expect(top).toHaveAttribute("aria-expanded", "true");
      if (basic) {
        await top.press("ArrowDown");
        await expect(page.getByRole("link", { name: "安装指南" })).toBeFocused();
        await expect(page.locator("a[aria-disabled=true]")).not.toHaveAttribute("href");
      } else {
        await page.getByRole("button", { name: "销售" }).press("ArrowRight");
        await expect(page.locator('a[href*="/blocks/landing"]')).toBeFocused();
      }
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 320);
      await page.keyboard.press("Escape");
      await expect(top).toBeFocused();
      await expect(top).toHaveAttribute("aria-expanded", "false");
    } else if (module === "progress_upload" || module === "progress_steps" || module === "progress_tones") {
      await page.setViewportSize({ width: 320, height: 760 });
      await page.evaluate(() => document.documentElement.style.fontSize = "200%");
      const bars = page.getByRole("progressbar");
      if (module === "progress_upload") {
        await expect(bars).toHaveAccessibleName("文件上传");
        await expect(bars).toHaveAttribute("aria-valuemax", "5");
        await bars.evaluate((bar) => bar.style.setProperty("--dxui-duration-fast", "90ms"));
        await expect(bars.locator(":scope > div")).toHaveCSS("transition-duration", "0.09s");
        const remove = page.getByRole("button", { name: "减少" });
        for (let i = 3; i > 0; i--) {
          await expect(bars).toHaveAttribute("aria-valuenow", String(i));
          await remove.press("Enter");
        }
        await expect(remove).toBeDisabled();
        await page.getByRole("button", { name: "增加" }).press("Space");
        await expect(bars).toHaveAttribute("aria-valuenow", "1");
      } else {
        const storage = module === "progress_steps";
        await expect(bars).toHaveCount(storage ? 4 : 5);
        await expect(bars.first()).toHaveAccessibleName(storage ? "工作区存储" : "默认");
        await expect(bars.last()).toHaveAttribute("aria-valuenow", storage ? "11" : "58");
      }
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 320);
    } else if (module === "avatar_basic" || module === "avatar_sizes" || module === "avatar_group" ||
        module === "mask_shapes" || module === "mask_shapes_gallery") {
      await page.setViewportSize({ width: 320, height: 720 });
      await page.evaluate(() => document.documentElement.style.fontSize = "200%");
      if (module === "avatar_basic") {
        await page.getByRole("button", { name: "隐藏照片" }).press("Enter");
        await expect(page.locator("img")).toHaveCount(0);
        await checkExampleOutline(page.getByRole("button"), "2px");
        await expect(page.getByText("陈", { exact: true })).toBeVisible();
        await page.getByRole("button", { name: "显示照片" }).click();
        await page.locator("img").evaluate((img) => img.decode());
      } else if (module === "avatar_sizes") {
        await expect(page.locator("figcaption")).toHaveText(["特小", "小", "中", "大", "特大"]);
      } else if (module === "avatar_group") {
        await expect(page.getByRole("img")).toHaveAccessibleName(/另有 4 人/);
        await expect(page.locator("li > span")).toHaveText(["在线", "离开", "离线"]);
      } else {
        await expect(page.locator("[data-mask-shape]")).toHaveCount(module === "mask_shapes" ? 5 : 12);
        await expect(page.locator("figcaption").last()).toHaveText(module === "mask_shapes" ? "半星" : "后半");
      }
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 320);
    } else if (module === "aura_spotlight" || module === "aura_tones") {
      await page.setViewportSize({ width: 320, height: 720 });
      const panels = page.locator("[data-aura-tone]");
      await expect(panels).toHaveCount(2);
      await page.evaluate(() => document.documentElement.style.fontSize = "200%");
      if (module === "aura_spotlight") {
        await expect(panels.first()).toContainText("日出");
        await expect(panels.locator("time")).toHaveText(["06:24", "19:08"]);
      } else {
        await expect(panels.locator("p")).toHaveText(["开放", "关闭"]);
      }
      for (const panel of await panels.all()) {
        const layer = panel.locator(':scope > [aria-hidden="true"]');
        await expect(layer).toHaveCSS("filter", /blur\(/);
        await expect(layer).toHaveCSS("pointer-events", "none");
        assert.ok(await panel.evaluate((el) => el.scrollWidth <= el.clientWidth));
      }
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 320);
    } else if (module === "separator_basic") {
      await page.setViewportSize({ width: 320, height: 640 });
      await expect(page.getByText("Dioxus 工作坊", { exact: true })).toBeVisible();
      await expect(page.getByRole("separator")).toHaveCSS("height", "1px");
      const lines = page.locator('[role="presentation"][aria-hidden="true"]');
      await expect(lines).toHaveCount(2);
      await expect(lines.first()).toHaveCSS("width", "1px");
      await page.evaluate(() => document.documentElement.style.fontSize = "200%");
      await expect(page.locator("span")).toHaveText(["周五", "14:00", "UTC"]);
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 320);
    } else if (module === "pagination_basic" || module === "pagination_summary") {
      const basic = module === "pagination_basic";
      const nav = page.getByRole("navigation", { name: basic ? "文章分页" : "结果分页" });
      const button = (name) => nav.getByRole("button", { name, exact: true });
      await page.setViewportSize({ width: 320, height: 720 });
      await button("第 5 页").press("Enter");
      await expect(button("第 5 页")).toBeFocused();
      await expect(button("第 5 页")).toHaveAttribute("aria-current", "page");
      for (const item of await page.locator("button:enabled").all()) {
        assert.deepEqual((await item.evaluate(hitGrid)).misses, []);
      }
      await page.evaluate(() => document.documentElement.style.fontSize = "200%");
      if (basic) {
        await button("第 10 页").press("Space");
        await expect(button("下一页")).toBeDisabled();
        await button("上一页").press("Enter");
        await expect(page.getByRole("status")).toHaveText("第 9 页，共 10 页");
      } else {
        const size = page.getByRole("group", { name: "每页条数" }).getByRole("button", { name: "50" });
        await size.press("Space");
        await expect(size).toHaveAttribute("aria-pressed", "true");
        await expect(button("上一页")).toBeDisabled();
        await button("第 3 页").press("Enter");
        await expect(page.getByRole("status")).toHaveText("第 101–128 条，共 128 条");
      }
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 320);
    } else if (module === "input_otp_basic") {
      await page.setViewportSize({ width: 320, height: 640 });
      const field = page.getByRole("textbox", { name: "验证码" });
      const group = page.getByRole("group");
      await expect(field).toHaveValue("12");
      await page.keyboard.press("Tab");
      await checkExampleOutline(field, "4px", group);
      await checkOtpSelection(field, group);
      await field.fill("123-4567");
      await expect(field).toHaveValue("123456");
      await expect(field).toHaveAccessibleDescription("已输入 6 位，共 6 位。");
      await page.evaluate(() => document.documentElement.style.fontSize = "200%");
      const box = await group.boundingBox();
      assert.ok(box.x >= 6 && box.x + box.width <= 314);
      await field.press("Tab");
      await expect(group).toHaveCSS("outline-style", "none");
      await expect(group.locator("[data-active=true]")).toHaveAttribute("data-index", "5");
    } else if (module === "tags_input_topics") {
      await page.setViewportSize({ width: 320, height: 640 });
      const field = page.getByRole("textbox", { name: "话题" });
      await expect(field).toHaveAccessibleDescription("按回车或输入英文逗号添加话题。");
      await field.fill("设计,设计,dioxuspresscomponentlibrary,组件");
      await expect(field).toHaveValue("组件");
      await field.press("Enter");
      await expect(page.getByRole("status")).toHaveText("5 个话题");
      await checkExampleRing(field, field.locator(".."));
      await page.evaluate(() => document.documentElement.style.fontSize = "200%");
      for (const button of await page.getByRole("button").all()) {
        assert.deepEqual((await button.evaluate(hitGrid)).misses, []);
      }
      await page.getByRole("button", { name: "移除 设计" }).click();
      await expect(field).not.toBeFocused();
      await field.press("Backspace");
      await expect(page.getByRole("status")).toHaveText("3 个话题");
      await field.fill("草稿");
      await field.press("Shift+Tab");
      await expect(page.getByRole("button").last()).toBeFocused();
      await page.keyboard.press("Enter");
      await expect(page.getByRole("status")).toHaveText("2 个话题");
      await checkExampleRing(field, field.locator(".."));
      await page.keyboard.press("End");
      await page.keyboard.type("!");
      await expect(field).toHaveValue("草稿!");
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 320);
    } else if (module === "button_group_basic") {
      await checkButtonGroupEdges(page.getByRole("group", { name: "文本对齐" }));
      const center = page.getByRole("button", { name: "居中" });
      await expect(center).toHaveCSS("min-height", "44px");
      await page.setViewportSize({ width: 320, height: 640 });
      await page.evaluate(() => document.documentElement.style.fontSize = "200%");
      await expect(center.locator("svg")).toBeVisible();
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 320);
      await center.press("Space");
      await expect(center).toHaveCSS("z-index", "10");
      await page.getByRole("button", { name: "撤销" }).click();
      await expect(page.getByRole("status")).toHaveCSS("text-align", "left");
      await page.getByRole("button", { name: "重做" }).click();
      await expect(center).toHaveAttribute("aria-pressed", "true");
    } else if (module === "calendar_month" || module === "calendar_wheel") {
      const { checkCalendarFocus } = await import("./browser-check-support.mjs");
      await page.setViewportSize({ width: 320, height: 640 });
      const grid = page.getByRole("grid");
      await expect(grid).toHaveAccessibleName("2026年10月");
      await checkCalendarFocus(page.locator("#main"));
      const day = grid.locator('[data-date="2026-10-31"]');
      await expect(day).toHaveCSS("height", "44px");
      await day.click();
      await day.press("ArrowRight");
      await expect(grid.locator('[data-date="2026-11-01"]')).toBeFocused();
      await page.keyboard.press("Enter");
      await expect(page.getByRole("status")).toHaveText("已选日期：2026-11-01");
      if (module === "calendar_wheel") {
        await page.getByRole("listbox", { name: "月" }).press("ArrowDown");
        await expect(page.getByRole("status")).toContainText("2026-12-01");
      }
    } else if (module === "date_picker_basic" || module === "date_picker_input") {
      await page.setViewportSize({ width: 320, height: 640 });
      const trigger = page.locator("[aria-haspopup=dialog]");
      const typed = module === "date_picker_input";
      if (typed) await page.getByLabel("开始日期").fill("02/29/2028");
      else await expect(trigger).toHaveText("选择日期");
      await trigger.press("Enter");
      const stop = page.locator('[role=gridcell][tabindex="0"]');
      await expect(stop).toBeFocused();
      await expect(stop).toHaveAttribute("data-date", typed ? "2028-02-29" : "2026-10-15");
      await page.getByRole("button", { name: "下个月" }).click();
      await expect(stop).toHaveAttribute("data-date", typed ? "2028-03-29" : "2026-11-15");
      await stop.press("Enter");
      await expect(page.getByRole("dialog")).toBeHidden();
      if (typed) await expect(page.getByLabel("开始日期")).toHaveValue("03/29/2028");
      else await expect(trigger).toHaveText("2026-11-15");
    } else if (module === "date_time_picker_calendar") {
      await page.setViewportSize({ width: 320, height: 640 });
      const trigger = page.getByRole("button", { name: "会议时间" });
      await trigger.press("Enter");
      await page.getByRole("combobox", { name: "月", exact: true }).selectOption("11");
      await page.locator('[role=gridcell][tabindex="0"]').press("Enter");
      await page.getByRole("listbox", { name: "分钟" }).press("ArrowDown");
      await page.getByRole("button", { name: "完成" }).press("Enter");
      await expect(trigger).toHaveText("2026-11-15 14:35");
    } else if (module === "date_time_picker_wheel") {
      await page.setViewportSize({ width: 320, height: 640 });
      const input = page.getByRole("textbox");
      await input.fill("2028-02-29 18:07");
      await page.getByRole("listbox", { name: "年", exact: true }).press("ArrowDown");
      await expect(input).toHaveValue("2029-02-28 18:07");
      await page.getByRole("listbox", { name: "秒", exact: true }).press("ArrowDown");
      await expect(page.getByRole("status").last()).toHaveText("时间：09:15:01");
    } else if (["mockup_frames", "mockup_window", "radial_progress_usage", "typography_article"].includes(module)) {
      const main = page.locator("#main");
      await expect(main.locator('[lang="zh"]')).toHaveCount(1);
      if (module === "radial_progress_usage") {
        const ring = main.getByRole("progressbar", { name: "上传进度" });
        await main.getByRole("button").last().click();
        await expect(ring).toHaveAttribute("aria-valuenow", "80");
      } else {
        await expect(main).toContainText(module === "mockup_window" ? "已连接" : "港口漫步");
      }
      await main.evaluate((el) => el.style.width = "206px");
      await page.evaluate(() => document.documentElement.style.fontSize = "200%");
      assert.deepEqual(await main.evaluate(previewTextOverflow), []);
    } else if (module === "message_thread" || module.startsWith("bubble_")) {
      const main = page.locator("#main");
      await expect(main.locator('[lang="zh"]')).toHaveCount(1);
      await expect(main).toContainText(module === "message_thread" ? "已读" :
        module === "bubble_chat" ? "发送失败" : "小林已置顶");
      await expect(main.locator("[data-variant] > [data-variant]").first()).toHaveCSS("overflow-wrap", "anywhere");
      await main.evaluate((el) => el.style.width = "206px");
      await page.evaluate(() => document.documentElement.style.fontSize = "200%");
      assert.deepEqual(await main.evaluate(messageOverflow), []);
    } else if (module.startsWith("navbar_") || module.startsWith("footer_")) {
      const main = page.locator("#main");
      if (module.startsWith("navbar_")) await expect(main.locator("header").first()).toHaveCSS("flex-wrap", "wrap");
      else await expect(main.locator("footer")).toHaveCSS("display", "grid");
      await main.evaluate((el) => el.style.width = "206px");
      await page.evaluate(() => document.documentElement.style.fontSize = "200%");
      assert.deepEqual(await main.evaluate(navigationOverflow), []);
      for (const link of await main.getByRole("link").all()) {
        await expect(link).toHaveAttribute("href", /^https:\/\/ui\.dioxuspress\.dev\/.+\?lang=zh$/);
        assert.deepEqual((await link.evaluate(hitGrid)).misses, []);
      }
      for (const control of await main.locator("button, input").all()) {
        assert.deepEqual((await control.evaluate(hitGrid)).misses, []);
      }
      if (module === "navbar_search") {
        await page.getByRole("searchbox").fill("卡");
        await expect(main.getByRole("link")).toHaveText("卡片");
      } else if (module === "footer_newsletter") {
        const email = page.getByLabel("邮箱地址");
        await email.fill("invalid");
        await email.press("Enter");
        await expect(main.getByRole("status")).toBeEmpty();
        await email.fill("demo@example.org");
        await email.press("Enter");
        await expect(main.getByRole("status")).toContainText("未发送邮件");
      } else if (module.startsWith("navbar_")) {
        for (const action of await main.getByRole("button").all()) {
          const before = await action.innerText();
          await action.press("Enter");
          await expect(action).not.toHaveText(before);
          await expect(action).toBeFocused();
        }
      }
      assert.deepEqual(await main.evaluate(navigationOverflow), []);
    } else if (module.startsWith("empty_")) {
      const action = page.getByRole("button");
      await expect(action).toHaveCSS("min-height", "48px");
      const main = page.locator("#main");
      await main.evaluate((el) => el.style.width = "206px");
      await page.evaluate(() => document.documentElement.style.fontSize = "200%");
      const status = page.getByRole("status");
      const before = await status.innerText();
      assert.deepEqual(await main.evaluate(emptyOverflow), []);
      await action.press("Enter");
      await expect(status).not.toHaveText(before);
      await expect(action).toBeFocused();
      assert.deepEqual(await main.evaluate(emptyOverflow), []);
      await action.press("Space");
      await expect(status).toHaveText(before);
    } else if (module === "carousel_basic" || module === "carousel_vertical") {
      await page.setViewportSize({ width: 320, height: 568 });
      const dots = page.locator("button[aria-current]");
      await expect(dots.first()).toHaveCSS("margin", "18px");
      await dots.last().click();
      await expect(dots.last()).toHaveAttribute("aria-current", "true");
      await dots.first().click();
      await expect(dots.first()).toHaveAttribute("aria-current", "true");
      const previous = page.getByRole("button", { name: "上一张" });
      if (module === "carousel_vertical") {
        await previous.click();
        await expect(page.getByRole("status")).toHaveText("3 / 3 · 循环");
      } else {
        await expect(previous).toBeDisabled();
      }
    } else if (module === "validator_states") {
      const field = page.getByLabel("邮箱地址");
      await expect(field).toHaveAttribute("aria-invalid", "true");
      await expect(field).toHaveAccessibleDescription(/有效的邮箱地址/);
      await field.fill("ada@example.org");
      await expect(field).toHaveAttribute("aria-invalid", "false");
      await expect(field).toHaveAccessibleDescription(/格式正确/);
      await expect(page.getByRole("alert")).toHaveCount(0);
      await field.clear();
      await expect(field).toHaveAccessibleDescription(/选填/);
    } else if (module === "input_validation") {
      const field = page.getByLabel("工作邮箱");
      await expect(field).toHaveAttribute("aria-invalid", "true");
      await field.fill("ada+sample@docs.example.org");
      await expect(field).toHaveAccessibleDescription(/格式正确/);
      await field.fill("a@b.c@d");
      await expect(field).toHaveAttribute("aria-invalid", "true");
      await expect(field).toHaveAccessibleDescription(/完整域名/);
      await field.clear();
      await expect(field).toHaveAccessibleDescription(/选填/);
    } else if (module === "megamenu_columns") {
      const trigger = page.getByRole("button", { name: "浏览组件" });
      await trigger.press("Enter");
      const links = page.getByRole("link");
      await expect(links).toHaveCount(8);
      const paths = ["navbar", "megamenu", "link", "hero", "footer", "join", "filter", "validator"];
      assert.deepEqual(await links.evaluateAll((els) => els.map((el) => el.href)),
        paths.map((slug) => "https://ui.dioxuspress.dev/components/" + slug + "?lang=zh"));
      await links.first().press("Escape");
      await expect(trigger).toHaveAttribute("aria-expanded", "false");
      await expect(links).toHaveCount(0);
    } else if (module === "countdown_sale") {
      const clock = page.locator('span[role="timer"]');
      await expect(clock).toHaveAccessibleName("距活动结束");
      await expect(page.locator('div[role="timer"] > div > :last-child')).toHaveText(["天", "时", "分", "秒"]);
      await expect(clock).not.toHaveText(await clock.textContent());
    } else if (module === "collapsible_basic") {
      const trigger = page.getByRole("button");
      await expect(trigger).toHaveAccessibleName("展开另 2 个");
      await trigger.press("Enter");
      await expect(trigger).toHaveAccessibleName("收起");
      await expect(page.getByText("tailwindcss", { exact: true })).toBeVisible();
      await trigger.press("Space");
      await expect(trigger).toBeFocused();
      await expect(trigger).toHaveAttribute("aria-expanded", "false");
      await expect(page.getByText("tailwindcss", { exact: true })).toHaveCount(0);
    } else if (module === "dialog_share") {
      await page.evaluate(() => navigator.clipboard.writeText("pending"));
      await page.getByRole("button", { name: "分享预览" }).click();
      await page.getByRole("button", { name: "复制", exact: true }).click();
      await expect.poll(() => page.evaluate(() => navigator.clipboard.readText())).toBe(await page.getByLabel("预览链接").inputValue());
      await expect(page.getByRole("status")).toContainText("链接已复制");
    } else if (module === "data_table_users") {
      const rows = page.locator("tbody tr");
      await expect(rows).toHaveCount(4);
      await expect(rows.first()).toContainText("Ada Lovelace");
      if (customize) await checkCustomization(page, module);
      await page.getByRole("button", { name: "年龄" }).click();
      await expect(rows.first()).toContainText("Grace Hopper");
      await page.getByLabel("按姓名筛选").fill("ada");
      await expect(rows).toHaveCount(1);
      const checkbox = page.getByRole("checkbox", { name: "选择 Ada Lovelace" });
      await expect(checkbox).toHaveCSS("appearance", "none");
      await checkbox.click();
      await expect(rows.first()).toHaveAttribute("data-selected", "true");
      await expect(page.getByRole("status")).toHaveText("已选 1 行，共 4 行");
      await page.getByLabel("按姓名筛选").fill("张");
      await expect(page.getByRole("status")).toContainText("没有匹配的用户");
      await page.getByLabel("按姓名筛选").clear();
      await expect(rows.last()).toHaveAttribute("data-selected", "true");
    } else {
      await expect(page.locator("#main > *").first()).toBeVisible();
    }
    const fieldCount = { input_states: 4, textarea_basic: 3, native_select_basic: 1, file_input_upload: 1 }[module];
    if (fieldCount) await checkFieldFocus(page.locator("#main"), fieldCount);
    if (module === "toggle_basic" || module.startsWith("toggle_group_")) {
      await page.emulateMedia({ forcedColors: "active" });
      const pressed = page.getByRole("button", { pressed: true }).first();
      await pressed.press("Shift");
      await expect(pressed).toHaveCSS("outline-style", "solid");
      expect(await pressed.evaluate((el) => getComputedStyle(el, "::before").borderBottomWidth)).toBe("2px");
    }
    if (module === "calendar_wheel" || module === "date_time_picker_wheel") {
      await page.emulateMedia({ reducedMotion: "reduce" });
      await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
      const columns = page.getByRole("listbox");
      await expect(columns).toHaveCount(module === "calendar_wheel" ? 3 : 8);
      assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
      await expect.poll(() => columns.evaluateAll((nodes) => nodes.every((node) => {
        const option = node.querySelector('[aria-selected=true]');
        const selected = option.getBoundingClientRect();
        const range = new Range();
        range.selectNodeContents(option);
        const text = range.getBoundingClientRect();
        const column = node.getBoundingClientRect();
        return text.width > 0 && text.left >= column.left && text.right <= column.right &&
          Math.abs(selected.top + selected.bottom - column.top - column.bottom) < 1;
      }))).toBe(true);
    }
    assert.deepEqual(await csp.violations(), []);
    console.log(`[${mode}] ${module} Web app passed under strict CSP${customize ? " with class overrides, both presets and motion off" : ""}`);
  } finally {
    await browser.close();
    await server.stop();
  }
}

const cli = (sourceCopy || runWeb) && buildCli();
const mode = sourceCopy ? "copy" : "crate";
const root = mkdtempSync(join(tmpdir(), "dxui-example-installs-"));
const crate = join(process.cwd(), "crates/dioxus-shadcn");
const failures = [];
try {
  // --list exercises Cargo's version parser without installing or fetching a package.
  execFileSync("cargo", ["install", "dioxus-shadcn-cli", "--version", cliVersion, "--locked", "--offline", "--list", "--root", root]);
  const copied = clipboard && examples.length ? await copiedExamples() : null;
  let wasm = 0;
  for (const example of [...examples, ...standalone]) {
    const { module, demo, features, script, block } = example;
    const cwd = join(root, demo ? "examples" : "roots", module);
    mkdirSync(join(cwd, "src"), { recursive: true });
    if (sourceCopy && !runWeb) {
      execFileSync(cli, ["init"], { cwd });
      execFileSync(cli, ["add", ...features], { cwd });
    }
    copyFileSync("Cargo.lock", join(cwd, "Cargo.lock"));
    const recipe = runWeb && block ? blockRecipe(example) : copied?.get(module);
    const path = `path = ${JSON.stringify(crate)}`;
    const dependencies = sourceCopy ? recipe?.manifest ?? sourceManifest(example) : recipe
      ? recipe.manifest.replace(`version = "${version}"`, path)
      : `[dependencies]
dioxus = "0.7"
dioxus-shadcn = { ${path}, default-features = false, features = ${JSON.stringify(features)} }${webManifest(example.web)}`;
    writeFileSync(join(cwd, "Cargo.toml"), `[package]
name = "dxui-${module.replaceAll("_", "-")}"
version = "0.0.0"
edition = "${sourceCopy && !demo ? "2021" : "2024"}"

[workspace]

${dependencies}
${runWeb ? recipe.web : ""}
`);
    if (runWeb) {
      await runApp(cwd, module, features, recipe);
      wasm++;
      continue;
    }
    const source = recipe?.body ?? (sourceCopy
      ? wiring + (example.body ?? (block ? "pub mod blocks;\n" : ""))
      : readFileSync(`site/src/examples/${module}.rs`, "utf8"));
    if (sourceCopy) assert.doesNotMatch(source, /^use dioxus_shadcn/m, module);
    const render = example.bilingual ? `|| rsx! { ${demo} {} ${demo} { zh: true } }` : demo;
    const checkDemo = demo ? `\nconst _: fn() -> dioxus::prelude::Element = ${render};\n` : "";
    writeFileSync(join(cwd, "src/lib.rs"), source + checkDemo);
    const targets = [[]];
    if (focusedCopy) {
      // The Wasm target alone leaves Dioxus web! bodies out of the build.
      targets.push(["--target", "wasm32-unknown-unknown", "--features", "dioxus/web"]);
    } else if (demo && (script || example.web.length || /\b(document|wasm_bindgen|web_sys|js_sys)::/.test(source))) {
      targets.push(["--target", "wasm32-unknown-unknown"]);
    }
    for (const target of targets) {
      const result = spawnSync("cargo", ["check", "--quiet", "--offline", "--color", "never", ...target], {
        cwd,
        env: { ...process.env, CARGO_INCREMENTAL: "0", CARGO_TARGET_DIR: process.env.CARGO_TARGET_DIR || join(root, "target") },
        encoding: "utf8",
      });
      if (result.error) throw result.error;
      if (result.status !== 0) {
        console.error(`[${mode}] ${module} (${features.join(", ")}) ${target.join(" ")}\n${result.stderr}`);
        failures.push(module);
        if (!result.stderr.includes("error[")) throw new Error(`${module}: Cargo check failed`);
        break;
      }
      if (target.length) wasm++;
    }
    if (focusedCopy && !failures.includes(module)) execFileSync(cli, ["doctor"], { cwd });
  }
  if (failures.length) throw new Error(`Isolated ${mode} installs failed: ${failures.join(", ")}`);
  console.log(`Isolated ${mode} installs passed (${examples.length}/${all.length} examples, ${wasm} WASM, ${standalone.length} roots${copied ? ", EN/ZH clipboard" : ""}${clipboard ? ", strict CSP" : ""})`);
} finally {
  rmSync(root, { recursive: true, force: true });
}
