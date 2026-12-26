#!/usr/bin/env node
// Exercise the same controls from a Cargo feature and from a fresh dxui copy.
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect } from "@playwright/test";
import { launchBrowser, serveDioxusWebWithStrictCsp, watchCspViolations } from "./browser-check-support.mjs";
import { compilePreviewCss } from "./preview-tailwind.mjs";
import { buildDocsCatalog } from "./docs-catalog-builder.mjs";

function copyFixture(root) {
  const dxui = (...args) => execFileSync("cargo", ["run", "-q", "-p", "dioxus-shadcn-cli", "--", ...args, "--root", root]);
  dxui("init");
  dxui("add", "text-rotate", "color-picker", "number-input");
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
  color_picker::{ColorPicker, ColorPickerSize, ColorSwatchOption}, density::DensityProvider,
  number_input::{NumberInput, NumberInputSize}, text_rotate::TextRotate, utils::UiDensity,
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

// Check the area a user can actually reach, including rounded or clipped edges.
function hitGrid(control) {
  control.scrollIntoView({ block: "center", inline: "center", behavior: "instant" });
  const box = control.getBoundingClientRect();
  const points = [];
  const misses = [];
  for (const dx of [-21, 0, 21]) {
    for (const dy of [-21, 0, 21]) {
      const x = Math.floor(box.left + box.width / 2) + dx;
      const y = Math.floor(box.top + box.height / 2) + dy;
      const hit = document.elementFromPoint(x, y);
      const label = hit?.closest("label");
      if (!control.contains(hit) && label?.control !== control) misses.push([dx, dy]);
      points.push([x, y]);
    }
  }
  const name = control.ariaLabel || control.type || control.role || control.tagName;
  return { name, width: box.width, height: box.height, points, misses };
}

async function checkTouch(page) {
  await page.setViewportSize({ width: 390, height: 844 });
  const fields = page.locator("#targets");
  const controls = fields.locator("input, button");
  await expect(controls).toHaveCount(15);
  const heights = () => fields.locator("input[type=text]").evaluateAll(
    (inputs) => inputs.map((el) => el.parentElement.getBoundingClientRect().height),
  );
  expect(await heights()).toEqual([32, 40, 28, 32, 40]);
  await page.locator("#touch").click();
  await expect(fields.locator("button").first()).toHaveCSS("min-height", /4[48]px/);
  const failures = [];
  for (const control of await controls.all()) {
    const { points, misses, ...info } = await control.evaluate(hitGrid);
    if (misses.length) failures.push({ ...info, misses: misses.length });
  }
  expect(failures, "44px touch area").toEqual([]);

  await fields.evaluate((root) => {
    root.addEventListener("click", (event) => {
      window.lastTap = event.target.closest("input, button");
      // Observe the trusted activation without opening the OS picker.
      if (window.lastTap?.type === "color") event.preventDefault();
    }, true);
  });
  for (const control of await controls.all()) {
    const { points, name } = await control.evaluate(hitGrid);
    for (const [x, y] of points) {
      await page.evaluate(() => { window.lastTap = null; });
      await page.touchscreen.tap(x, y);
      expect(await control.evaluate((el) => window.lastTap === el), `${name} at ${x}, ${y}`).toBe(true);
    }
  }
  await page.locator("#touch").click();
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
    for (const { slug } of buildDocsCatalog().catalog) {
      await page.locator(`aside a[href$="/components/${slug}"]`).first().evaluate((link) => link.click());
      const article = page.locator(`main article[data-component="${slug}"]`);
      await article.waitFor();
      const previews = article.locator("[data-site-example-preview]");
      const samples = await previews.count();
      if (!samples) throw new Error(`Missing preview for ${slug}`);
      const touch = article.locator("[data-site-density-controls] button").filter({ hasText: /^Touch$/ });
      await touch.evaluateAll((buttons) => buttons.forEach((button) => button.click()));
      await expect(article.locator('[data-site-density-controls] button[aria-pressed="true"]').filter({ hasText: /^Touch$/ })).toHaveCount(samples);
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
