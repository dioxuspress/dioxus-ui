#!/usr/bin/env node
// Exercise the same controls from a Cargo feature and from a fresh dxui copy.
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect } from "@playwright/test";
import { hitGrid, tapTargets, launchBrowser, serveDioxusWebWithStrictCsp, watchCspViolations } from "./browser-check-support.mjs";
import { compilePreviewCss } from "./preview-tailwind.mjs";
import { buildDocsCatalog, sourceCopies } from "./docs-catalog-builder.mjs";

function copyFixture(root) {
  const dxui = (...args) => execFileSync("cargo", ["run", "-q", "-p", "dioxus-shadcn-cli", "--", ...args, "--root", root]);
  dxui("init");
  dxui("add", "text-rotate", "color-picker", "number-input", "radio-group", "carousel", "calendar", "join",
    "toggle", "toggle-group", "toolbar");
  // Use the same self-contained HTML. The dx fallback imports Google Fonts.
  copyFileSync("examples/web-demo/index.html", join(root, "index.html"));
  writeFileSync(join(root, "Cargo.toml"), `[package]
name = "dxui-copied-controls"
version = "0.0.0"
edition = "2024"

[dependencies]
dioxus = { version = "0.7", features = ["web"] }
serde = "1"
serde_json = "1"
wasm-bindgen = "0.2"
`);
  writeFileSync(join(root, "src/components/mod.rs"), "pub mod ui;\n");
  const fixture = readFileSync("examples/web-demo/src/bin/controls.rs", "utf8");
  writeFileSync(join(root, "src/main.rs"), fixture.replace(
    /use dioxus_shadcn::\{[^}]+\};/,
    `mod components;
use components::ui::{
  calendar::{Calendar, CalendarDate, CalendarDay, CalendarGrid, CalendarHead, CalendarHeadCell, CalendarRow, CalendarSelect, CalendarWeekday, calendar_move_date},
  carousel::{Carousel, CarouselIndicator},
  color_picker::{ColorPicker, ColorPickerSize, ColorSwatchOption}, density::DensityProvider,
  join::{Join, JoinOrientation},
  number_input::{NumberInput, NumberInputSize}, radio_group::{NavigationOrientation, RadioGroup, RadioGroupItem},
  text_rotate::TextRotate, toggle::{Toggle, ToggleVariant}, toggle_group::{ToggleGroup, ToggleGroupItem},
  toolbar::{Toolbar, ToolbarButton, ToolbarToggle}, utils::UiDensity,
};`,
  ));
}

// Track real browser work, including intervals whose component has gone away.
function trackRotation() {
  const timers = new Map();
  const listeners = new Set();
  let ticks = 0;
  const start = window.setInterval;
  const stop = window.clearInterval;
  window.setInterval = (fn, ms, ...args) => {
    if (![160, 210, 270, 2500].includes(ms)) return start(fn, ms, ...args);
    const id = start(() => { ticks++; fn(...args); }, ms);
    timers.set(id, ms);
    return id;
  };
  window.clearInterval = (id) => {
    timers.delete(id);
    stop(id);
  };
  for (const method of ["addEventListener", "removeEventListener"]) {
    const original = EventTarget.prototype[method];
    EventTarget.prototype[method] = function (type, fn, ...args) {
      if ((this === document && type === "visibilitychange") ||
          (this instanceof MediaQueryList && this.media.includes("prefers-reduced-motion") && type === "change")) {
        if (method === "addEventListener") listeners.add(fn);
        else listeners.delete(fn);
      }
      return original.call(this, type, fn, ...args);
    };
  }
  window.rotation = () => ({ timers: [...timers.values()].sort(), ticks, listeners: listeners.size });
}

async function checkRotation(page) {
  const primary = page.locator("#primary");
  const click = (id) => page.locator("#" + id).click();
  const state = () => page.evaluate(() => window.rotation());
  const timers = (...expected) => expect.poll(async () => (await state()).timers).toEqual(expected);
  const idle = async () => {
    await timers();
    const before = await state();
    await page.waitForTimeout(320);
    expect(await state()).toEqual(before);
  };
  await page.locator("#visit").waitFor();
  const baseline = await state();
  for (let visit = 0; visit < 3; visit++) {
    await click("visit");
    await timers(210);
    await expect(primary).toHaveAttribute("data-active-index", "1");
    if (visit === 0) {
      await click("second");
      await timers(160, 210);
    }
    await click("visit");
    await expect(primary).toHaveCount(0);
    if (visit === 0) {
      await timers(160);
      const other = page.locator("#other");
      await expect(other).not.toHaveAttribute("data-active-index", await other.getAttribute("data-active-index"));
      await click("second");
      await expect(other).toHaveCount(0);
    }
    expect((await state()).timers).toEqual([]);
    expect((await state()).listeners).toBe(baseline.listeners);
    await idle();
  }

  await click("visit");
  await primary.hover();
  await idle();
  await page.locator("#hover").evaluate((button) => button.click());
  await timers(210);
  await click("delay-270");
  await timers(270);
  await click("delay-0");
  await idle();
  await click("delay-210");
  await click("items-3");
  await expect(primary).toHaveAttribute("data-active-index", "2");
  await click("control");
  await expect(primary).toHaveAttribute("data-active-index", "1");
  await idle();
  await click("control");
  await timers(210);
  for (const n of [1, 0]) {
    await click("items-" + n);
    await expect(primary.locator("span")).toHaveCount(n);
    await idle();
  }
  await click("items-2");
  await timers(210);
  for (const hidden of [true, false]) {
    await page.evaluate((value) => {
      Object.defineProperty(document, "hidden", { configurable: true, value });
      document.dispatchEvent(new Event("visibilitychange"));
    }, hidden);
    if (hidden) await idle();
    else await timers(210);
  }
  await page.emulateMedia({ reducedMotion: "reduce" });
  await idle();
  await expect(primary.locator("span").first()).toHaveCSS("transition-property", "none");
  await page.locator("#scope").evaluate((el) => el.dataset.dxuiMotion = "off");
  await page.emulateMedia({ reducedMotion: "no-preference" });
  await idle();
  await expect(primary.locator("span").first()).toHaveCSS("transition-property", "none");
  await page.locator("#scope").evaluate((el) => delete el.dataset.dxuiMotion);
  await timers(210);
  await click("visit");
  await idle();
}

async function checkColor(page) {
  const hex = page.locator("#hex");
  const preview = page.locator("#preview");
  const commits = page.locator("#commits");
  await expect(hex).toHaveValue("#112233");
  await hex.fill("");
  await hex.pressSequentially("#abc", { delay: 40 });
  await expect(preview).toHaveText("#AABBCC");
  await hex.dispatchEvent("keydown", { key: "Enter", isComposing: true });
  await expect(hex).toHaveValue("#abc");
  await expect(commits).toHaveText("0");
  await hex.pressSequentially("def", { delay: 40 });
  await expect(hex).toHaveValue("#abcdef");
  expect(await hex.evaluate((el) => el.selectionStart)).toBe(7);
  await expect(preview).toHaveText("#ABCDEF");
  await expect(commits).toHaveText("0");
  await hex.press("Enter");
  await expect(hex).toHaveValue("#ABCDEF");
  await hex.blur();
  await hex.focus();
  await hex.blur();
  await expect(commits).toHaveText("1 #ABCDEF");

  await hex.fill("#0fA");
  await expect(preview).toHaveText("#00FFAA");
  await expect(hex).toHaveValue("#0fA");
  await hex.blur();
  await expect(hex).toHaveValue("#00FFAA");
  await expect(commits).toHaveText("2 #ABCDEF,#00FFAA");
  await hex.fill("#bad-x");
  await hex.press("Enter");
  await hex.blur();
  await expect(hex).toHaveValue("#bad-x");
  await expect(hex).toHaveAttribute("aria-invalid", "true");
  await hex.fill("");
  await hex.blur();
  await expect(hex).toHaveValue("#00FFAA");
  await expect(commits).toHaveText("2 #ABCDEF,#00FFAA");

  await hex.fill("#13");
  await hex.evaluate((el) => el.setSelectionRange(2, 2));
  await hex.press("2");
  await expect(preview).toHaveText("#112233");
  await expect(hex).toHaveValue("#123");
  expect(await hex.evaluate((el) => el.selectionStart)).toBe(3);
  await page.locator("#reset").evaluate((button) => button.click());
  await expect(hex).toHaveValue("#778899");
  await hex.blur();
  await expect(commits).toHaveText("2 #ABCDEF,#00FFAA");
  await page.locator("#clearable").click();
  await hex.fill("");
  await hex.press("Enter");
  await hex.blur();
  await expect(commits).toHaveText("3 #ABCDEF,#00FFAA,");
  await expect(hex).toHaveAttribute("aria-invalid", "false");

  await page.context().grantPermissions(["clipboard-read", "clipboard-write"]);
  await page.evaluate(() => navigator.clipboard.writeText("#cd12EF"));
  await hex.focus();
  await hex.press("ControlOrMeta+v");
  await expect(preview).toHaveText("#CD12EF");
  await hex.blur();
  await page.getByRole("button", { name: "Red", exact: true }).click();
  await expect(hex).toHaveValue("#FF0000");
  const native = page.locator('#editor input[type="color"]');
  await native.evaluate((input) => {
    input.value = "#fab456";
    input.dispatchEvent(new Event("input", { bubbles: true }));
  });
  await expect(preview).toHaveText("#FAB456");
  await expect(commits).toHaveText("5 #ABCDEF,#00FFAA,,#CD12EF,#FF0000");
  await native.dispatchEvent("change");
  await expect(commits).toHaveText("6 #ABCDEF,#00FFAA,,#CD12EF,#FF0000,#FAB456");
}

async function checkJoin(page) {
  const root = page.locator("#joined");
  await root.scrollIntoViewIfNeeded();
  for (const [orientation, dir, edge, dx, dy] of [
    ["horizontal", "ltr", "left", 21, 0],
    ["vertical", "ltr", "top", 0, 21],
    ["horizontal", "rtl", "right", -21, 0],
  ]) {
    const group = root.locator(`[data-orientation="${orientation}"]`);
    await group.evaluate((node, dir) => { node.dir = dir; }, dir);
    const buttons = group.getByRole("button");
    const first = buttons.first();
    const second = buttons.last();
    await second.tap();
    await expect(second).toHaveAttribute("aria-pressed", "true");
    const { x, y } = await first.boundingBox();
    await page.touchscreen.tap(x + 22 + dx, y + 22 + dy);
    await expect(first).toHaveAttribute("aria-pressed", "true");
    await expect(second).toHaveCSS(`border-${edge}-width`, "0px");
    await expect(first).toHaveCSS(`border-${edge}-width`, "1px");
    await first.press("Tab");
    await expect(second).toBeFocused();
    await expect(second).toHaveCSS("z-index", "10");
  }
}

async function checkTouch(page) {
  await page.setViewportSize({ width: 390, height: 844 });
  const fields = page.locator("#targets");
  const controls = fields.locator("input, button:enabled:not([role=gridcell])");
  await expect(controls).toHaveCount(29);
  const short = fields.locator("#short-toggles button, [role=toolbar] button");
  const sizes = () => short.evaluateAll((items) => items.map((el) => [el.offsetWidth, el.offsetHeight]));
  const comfortable = await sizes();
  const grid = fields.getByRole("grid");
  const days = grid.getByRole("gridcell");
  await expect(days).toHaveCount(7);
  await expect(days.first()).toHaveCSS("width", "32px");
  const heights = () => fields.locator("input[type=text]").evaluateAll(
    (inputs) => inputs.map((el) => el.parentElement.getBoundingClientRect().height),
  );
  expect(await heights()).toEqual([32, 40, 28, 32, 40]);
  const spin = fields.getByRole("spinbutton").first();
  await spin.fill("2.");
  for (const key of ["ArrowUp", "ArrowDown", "Enter"]) {
    await spin.dispatchEvent("keydown", { key, isComposing: true });
    await expect(spin).toHaveValue("2.");
  }
  await spin.press("ArrowUp");
  await expect(spin).toHaveValue("3");
  await expect(fields).toHaveAttribute("data-number-commits", "1");
  await spin.fill("-");
  await spin.locator("..").getByRole("button", { name: "Increase" }).tap();
  await expect(spin).toHaveValue("4");
  await expect(fields).toHaveAttribute("data-number-commits", "2");
  await expect(spin).toBeFocused();
  await spin.press("Tab");
  await expect(fields).toHaveAttribute("data-number-commits", "3");
  await expect(fields.getByRole("spinbutton").nth(1)).toBeFocused();
  const checkRows = async () => {
    const widths = await fields.evaluate((root) => {
      document.documentElement.style.fontSize = "200%";
      root.style.gridTemplateColumns = "206px";
      const result = [...root.querySelectorAll("input[type=text]")].map((field) => {
        const row = field.parentElement;
        return [row.offsetWidth, row.scrollWidth - row.clientWidth, field.scrollWidth - field.clientWidth];
      });
      root.style.gridTemplateColumns = "";
      document.documentElement.style.fontSize = "";
      return result;
    });
    expect(widths).toEqual(Array(5).fill([206, 0, 0]));
  };
  await checkRows();
  await page.locator("#touch").click();
  await expect(fields.locator("button").first()).toHaveCSS("min-height", /4[48]px/);
  await checkRows();
  for (const field of await fields.getByRole("spinbutton").all()) {
    const row = field.locator("..");
    await row.evaluate((el) => el.style.setProperty("--radius", "1rem"));
    await row.scrollIntoViewIfNeeded();
    for (const button of await row.getByRole("button").all()) {
      expect((await button.evaluate(hitGrid)).misses).toEqual([]);
    }
  }
  expect(await sizes()).toEqual([
    [44, 44], [44, 44], [44, 44], [64, 44], [44, 44], [44, 44], [64, 44],
  ]);
  await tapTargets(page, fields, controls);
  await expect(fields.locator("#short-toggles button").last()).toHaveAttribute("aria-pressed", "true");
  // The Touch target must stay inside its own column even after it narrows.
  for (const width of ["390px", "294px"]) {
    await fields.evaluate((el, width) => { el.style.width = width; }, width);
    await grid.evaluate((el) => el.scrollIntoView({ block: "center", behavior: "instant" }));
    const headers = grid.getByRole("columnheader");
    for (const [index, day] of (await days.all()).entries()) {
      const box = await day.boundingBox();
      const heading = await headers.nth(index).boundingBox();
      expect(box.height).toBe(44);
      expect(Math.floor(box.width)).toBe(width === "390px" ? 44 : 30);
      if (box.width >= 44) expect((await day.evaluate(hitGrid, false)).misses).toEqual([]);
      for (const x of [Math.ceil(box.x + 1), Math.floor(box.x + box.width - 1)]) {
        await page.touchscreen.tap(x, box.y + box.height / 2);
        await expect(day).toHaveAttribute("aria-selected", "true");
      }
      expect(Math.abs(heading.x + heading.width / 2 - box.x - box.width / 2)).toBeLessThan(1);
    }
    expect(await grid.evaluate((el) => el.scrollWidth - el.clientWidth)).toBe(0);
  }
  await fields.evaluate((el) => el.style.removeProperty("width"));
  const select = fields.getByRole("combobox");
  await expect(select).toHaveCSS("height", "44px");
  await days.last().press("Home");
  await expect(days.first()).toBeFocused();
  await expect(days.first()).toHaveCSS("outline-style", "solid");
  await days.first().press("Home");
  await select.focus();
  await select.selectOption("3");
  await expect(days.nth(2)).toHaveAttribute("tabindex", "0");
  await expect(select).toBeFocused();
  await days.nth(2).press("ArrowLeft");
  await expect(days.nth(1)).toBeFocused();
  const dots = fields.getByRole("region", { name: "Steps" }).getByRole("button");
  await expect(dots.last()).toHaveAttribute("aria-current", "true");
  await dots.first().tap();
  await expect(dots.first()).toHaveAttribute("aria-current", "true");
  await expect(dots.first()).toHaveCSS("width", "8px");
  for (const group of await fields.getByRole("radiogroup").all()) {
    const disabled = group.getByRole("radio", { name: "Disabled" });
    await expect(disabled).toBeDisabled();
    expect((await disabled.evaluate(hitGrid)).misses).toEqual([]);
    const horizontal = await group.getAttribute("aria-orientation") === "horizontal";
    await group.getByRole("radio", { name: "First" }).press(horizontal ? "ArrowRight" : "ArrowDown");
    await expect(group.getByRole("radio", { name: "Last" })).toBeChecked();
  }
  await page.locator("#touch").click();
  await expect(fields.getByRole("radiogroup").first()).toHaveCSS("gap", "8px");
  await expect(dots.first()).toHaveCSS("margin", "0px");
  expect(await sizes()).toEqual(comfortable);
  expect(await short.evaluateAll((items) => items.map((el) => getComputedStyle(el, "::after").content)))
    .toEqual(comfortable.map(() => "none"));
  await expect.poll(heights).toEqual([32, 40, 28, 32, 40]);
}

// Survey the initially visible controls separately from the activation gate.
// Report misses to investigate, including example-specific overrides.
async function auditSite(browser) {
  const server = serveDioxusWebWithStrictCsp({ packageName: "dioxus-ui-site", port: 45248 });
  const page = await browser.newPage({ viewport: { width: 390, height: 844 }, hasTouch: true });
  const report = [];
  try {
    await server.ready();
    await page.goto(server.url);
    const selectors = [
      "button", "input", "select", "textarea", "a[href]", "[tabindex]",
      "[role=button]", "[role=menuitem]", "[role=option]", "[role=slider]",
    ].join(",");
    const { examples } = sourceCopies();
    for (const { slug } of buildDocsCatalog().catalog) {
      await page.locator(`aside a[href$="/components/${slug}"]`).first().evaluate((link) => link.click());
      const article = page.locator(`main article[data-component="${slug}"]`);
      await article.waitFor();
      const previews = article.locator("[data-site-example-preview]");
      const samples = await previews.count();
      if (!samples) throw new Error(`Missing preview for ${slug}`);
      const touch = article.locator("[data-site-density-controls] button").filter({ hasText: /^Touch$/ });
      await touch.evaluateAll((buttons) => buttons.forEach((button) => button.click()));
      const adjustable = examples.filter((example) => example.slug === slug && example.density).length;
      await expect(article.locator('[data-site-density-controls] button[aria-pressed="true"]').filter({ hasText: /^Touch$/ })).toHaveCount(adjustable);
      await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
      const candidates = previews.locator(`:is(${selectors}):visible:not(:disabled):not([aria-disabled=true]):not([role=tabpanel])`);
      const misses = [];
      const controls = await candidates.all();
      for (const control of controls) {
        const { points, ...result } = await control.evaluate(hitGrid);
        if (result.misses.length) misses.push(result);
      }
      report.push({ slug, samples, checked: controls.length, misses });
    }
    console.log(JSON.stringify(report));
  } finally {
    await page.close();
    await server.stop();
  }
}

async function verify(browser, config) {
  const server = serveDioxusWebWithStrictCsp({ ...config, port: 45247 });
  const page = await browser.newPage({ hasTouch: true });
  try {
    await server.ready();
    const csp = await watchCspViolations(page);
    await page.addInitScript(trackRotation);
    await page.goto(server.url);
    await page.addStyleTag({ content: await compilePreviewCss() });
    await checkJoin(page);
    await checkTouch(page);
    await checkColor(page);
    await checkRotation(page);
    expect(await csp.violations()).toEqual([]);
    console.log(config.packageName, "controls passed under strict CSP");
  } finally {
    await page.close();
    await server.stop();
  }
}

const browser = await launchBrowser("scripts/controls-verify.mjs");
const root = mkdtempSync(join(tmpdir(), "dxui-controls-"));
try {
  if (process.argv.includes("--audit-site")) {
    await auditSite(browser);
  } else {
    await verify(browser, { packageName: "dioxus-ui-web-demo", bin: "controls" });
    copyFixture(root);
    await verify(browser, { packageName: "dxui-copied-controls", cwd: root });
  }
} finally {
  await browser.close();
  rmSync(root, { recursive: true, force: true });
}
