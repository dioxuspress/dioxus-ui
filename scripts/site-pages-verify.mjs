#!/usr/bin/env node
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { expect } from "@playwright/test";
import { launchBrowser, serveSitePages, watchCspViolations } from "./browser-check-support.mjs";
import { buildDocsCatalog } from "./docs-catalog-builder.mjs";
import { renderPage, renderRobots, renderSitemap, siteEntry, siteOrigin } from "./site-pages.mjs";

const root = process.argv[2];
if (!root) throw new Error("usage: npm run verify:site-pages -- <prepared Pages directory> [--timings]");
const { base } = siteEntry(readFileSync(join(root, "index.html"), "utf8"));
const routes = new Map([
  ["", "dioxus-shadcn"], ["docs/getting-started", "Installation"], ["docs/theming", "Theming"],
  ["blocks", "Blocks"], ["missing/page", "Page not found"],
]);
for (const { slug, title } of buildDocsCatalog().catalog) routes.set("components/" + slug, title);
for (const file of readdirSync(new URL("../crates/dioxus-shadcn-cli/blocks/", import.meta.url))) {
  if (!file.endsWith(".json")) continue;
  const name = file.slice(0, -5);
  routes.set("blocks/" + name, name[0].toUpperCase() + name.slice(1));
}

const title = (name) => name === "dioxus-shadcn" ? name : name + " · dioxus-shadcn";

async function withoutScripts(browser, url) {
  const page = await browser.newPage({ javaScriptEnabled: false, viewport: { width: 320, height: 640 } });
  const special = `<&"'> $& <script>`;
  const template = '<title></title><div id="main"></div>';
  await page.setContent(renderPage(template, { base, css: "test.css", wasm: "test.wasm" },
    ["components/button", special, special], [["blocks", special]]));
  await expect(page.locator("h1")).toHaveText(special);
  await expect(page.locator("a")).toHaveText(special);
  await expect(page.locator('meta[name="description"]')).toHaveAttribute("content", special);
  await expect(page.locator('link[rel="canonical"]')).toHaveAttribute("href", `${siteOrigin}${base}/components/button/`);
  await expect(page).toHaveTitle(title(special));
  await expect(page.locator("script")).toHaveCount(1);
  assert.match(await page.locator("script").textContent(), /dxui-lang/);
  await page.setContent(renderPage(template, { base, css: "test.css", wasm: "test.wasm" },
    ["404.html", "Page not found", "Missing page."], [["", "dioxus-shadcn"]]));
  await expect(page.locator('link[rel="canonical"]')).toHaveCount(0);
  const seen = new Set();
  for (const [path, heading] of routes) {
    const response = await page.goto(url + "/" + (path ? path + "/" : ""));
    assert.equal(response.status(), path === "missing/page" ? 404 : 200, path);
    const icons = await page.locator('link[rel="icon"]').evaluateAll(nodes =>
      nodes.map(node => [node.href, node.type, node.sizes.value]));
    assert.deepEqual(icons, [
      [url + "/favicon.ico", "image/x-icon", "16x16 32x32"],
      [url + "/favicon.svg", "image/svg+xml", "any"],
    ], path);
    await expect(page).toHaveTitle(title(heading));
    await expect(page.locator("main h1")).toHaveText(heading);
    const meta = page.locator('meta[name="description"]');
    const description = await meta.getAttribute("content");
    assert.ok(description?.length > 15, path);
    await expect(page.locator("main p")).toHaveText(description);
    if (path === "missing/page") {
      await expect(page.locator('link[rel="canonical"]')).toHaveCount(0);
    } else {
      await expect(page.locator('link[rel="canonical"]')).toHaveAttribute(
        "href",
        `${siteOrigin}${base}/${path ? path + "/" : ""}`,
      );
    }
    const links = await page.locator("main nav a").evaluateAll((nodes) => nodes.map((a) => a.href));
    assert.ok(links.length, path);
    for (const link of links) {
      assert.ok(link.startsWith(url + "/") && routes.has(link.slice(url.length + 1).replace(/\/$/, "")), link);
    }
    const [css, wasm] = await Promise.all([
      page.locator('link[rel="stylesheet"]').getAttribute("href"),
      page.locator('link[rel="preload"][as="fetch"]').getAttribute("href"),
    ]);
    assert.ok(css.startsWith(base + "/assets/") && wasm.startsWith(base + "/assets/"), path);
    assert.ok(css.endsWith(".css") && wasm.endsWith(".wasm"), path);
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 320, path);
    if (!path) {
      for (const [href] of icons) {
        await page.evaluate(async src => {
          const image = new Image();
          image.src = src;
          await image.decode();
        }, href);
      }
      await page.setViewportSize({ width: 1280, height: 900 });
      const heading = await page.locator("main h1").boundingBox();
      const brand = await page.locator("header div").boundingBox();
      assert.equal(heading.x, brand.x + 16, "Home reserves no space for a sidebar before mount");
      await page.setViewportSize({ width: 320, height: 640 });
    }
    assert.match(await page.locator("head script:not([src])").textContent(), /dxui-theme/);
    seen.add(await page.title());
  }
  assert.equal(seen.size, routes.size);
  console.log(`Checked ${seen.size - 1} static routes and a 404 at ${base}/ without JS`);
  await page.close();
}

async function delayedWasm(browser, url) {
  // Keep the release module running but hold its binary until the shell is checked.
  for (const [path, query, stored, locale, lang, heading, next, override = null] of [
    ["", "?lang=ZH_tw", "en", "en-US", "zh-CN", "dioxus-shadcn", "Dialog 对话框", "zh"],
    ["docs/getting-started", "?lang=unknown", "zh", "en-US", "zh-CN", "安装指南", "Button 按钮"],
    ["docs/getting-started", "?lang=%09zh%0A", "en", "en-US", "zh-CN", "安装指南", "Button 按钮", "zh"],
    ["docs/theming", "", "zh", "en-US", "zh-CN", "主题定制", "Theme Controller 主题切换"],
    ["blocks", "", "zh", "en-US", "zh-CN", "页面区块（Blocks）", "Settings 账户设置页"],
    ["components/dialog", "", "fr", "zh-CN", "zh-CN", "Dialog 对话框", "安装指南"],
    ["blocks/settings", "?lang=zh", null, "en-US", "zh-CN", "Settings 账户设置页", "Button 按钮", "zh"],
    ["missing/page", "", null, "zh-CN", "zh-CN", "页面未找到", "dioxus-shadcn"],
    ["docs/theming", "?lang=en", "zh", "zh-CN", "en", "Theming", "Theme Controller", "en"],
    ["blocks", "", "en", "zh-CN", "en", "Blocks", "Settings"],
    ["components/dialog", "?lang=zhx", "invalid", "fr-FR", "en", "Dialog", "Installation"],
  ]) {
    const page = await browser.newPage({ locale, viewport: { width: 375, height: 812 } });
    const csp = await watchCspViolations(page);
    await page.addInitScript((value) => {
      if (value === null) {
        Object.defineProperty(window, "localStorage", { get() { throw new DOMException("Blocked", "SecurityError"); } });
      } else {
        localStorage.setItem("dxui-lang", value);
      }
    }, stored);
    let release;
    const gate = new Promise((resolve) => { release = resolve; });
    await page.route("**/*.wasm", async (route) => {
      await gate;
      await route.continue();
    });
    try {
      const target = url + "/" + (path ? path + "/" : "") + query;
      const requested = page.waitForRequest("**/*.wasm");
      await page.goto(target, { waitUntil: "domcontentloaded" });
      await requested;
      const shell = page.locator("#site-boot-shell");
      await expect(shell).toBeVisible();
      assert.equal(await page.locator("html").getAttribute("lang"), lang, target);
      await expect(shell.locator("h1")).toHaveText(heading);
      await expect(page).toHaveTitle(title(heading));
      const lead = await shell.locator("p").textContent();
      const meta = page.locator('meta[name="description"]');
      await expect(meta).toHaveAttribute("content", lead);
      assert.equal(/[\u4e00-\u9fff]/.test(lead), lang === "zh-CN", lead);
      await expect(shell.locator("nav a").first()).toHaveText(next);
      for (const href of await shell.locator("nav a").evaluateAll((links) => links.map((a) => a.href))) {
        const link = new URL(href);
        assert.equal(link.searchParams.get("lang"), override);
        assert.ok(href.startsWith(url + "/") && routes.has(link.pathname.slice(base.length + 1).replace(/\/$/, "")), href);
      }
      assert.equal(page.url(), target);
      release();
      await expect(shell).toHaveCount(0);
      await expect(page.locator("html")).toHaveAttribute("lang", lang);
      await expect(page).toHaveTitle(title(heading));
      const h1 = page.locator("#site-main > article h1").first();
      await expect(h1).toHaveText(heading);
      const summary = await h1.evaluate((node) => node.nextElementSibling.textContent);
      if (path === "missing/page") assert.match(summary, /路径 .*missing\/page.* 不存在/);
      else assert.equal(summary, lead, target);
      await expect(meta).toHaveAttribute("content", summary);
      const label = path === "missing/page" ? "返回首页简介" : next;
      const links = page.locator(path && path !== "missing/page" ? "aside a" : "main a");
      await expect(links.filter({ hasText: label }).first()).toBeAttached();
      assert.deepEqual(await csp.violations(), []);
    } finally {
      release();
      await page.close();
    }
  }
  console.log("Boot and mounted languages matched with Wasm delayed");
}

async function mounted(browser, url) {
  const page = await browser.newPage({ locale: "en-US" });
  const errors = [];
  const csp = await watchCspViolations(page);
  page.on("response", (response) => {
    if (response.status() >= 400 && response.url() !== url + "/missing/page/") errors.push(response.url());
  });
  async function check(heading) {
    await expect(page.locator("#site-boot-shell")).toHaveCount(0);
    await expect(page.locator("#site-main > article h1").first()).toHaveText(heading);
    await expect(page).toHaveTitle(title(heading));
    const lead = await page.locator("#site-main > article h1 + p").first().textContent();
    await expect(page.locator('meta[name="description"]')).toHaveAttribute("content", lead);
    await expect(page.locator("main")).toHaveCount(1);
    const assets = await page.evaluate(() => performance.getEntriesByType("resource")
      .map((entry) => new URL(entry.name).pathname));
    for (const ext of [".wasm", ".css", ".js"]) {
      assert.equal(assets.filter((name) => name.endsWith(ext)).length, 1, "one " + ext + " request per document");
    }
    assert.deepEqual(await csp.violations(), []);
  }
  for (const path of ["", "docs/getting-started", "docs/theming", "blocks", "blocks/settings", "missing/page", "components/dialog"]) {
    const response = await page.goto(url + "/" + (path ? path + "/" : ""));
    assert.match(response.headers()["content-security-policy"], /script-src 'self' 'wasm-unsafe-eval'/);
    await check(routes.get(path));
  }
  await page.locator('aside a[href$="/blocks/dashboard"]').click();
  await check("Dashboard");
  await page.goBack();
  await check("Dialog");
  await page.goForward();
  await check("Dashboard");
  await page.locator("[data-site-lang-toggle]").click();
  await check("Dashboard 数据看板");
  await page.locator('aside a[href$="/components/dialog"]').click();
  await check("Dialog 对话框");
  await expect(page.locator("html")).toHaveAttribute("lang", "zh-CN");
  await page.locator('[data-example-module="dialog_form"]').getByRole("button", { name: "重命名项目" }).click();
  await expect(page.getByRole("dialog", { name: "重命名项目" })).toBeVisible();
  await expect(page.locator("#dialog-form-name")).toBeFocused();
  assert.deepEqual(await csp.violations(), []);
  assert.deepEqual(errors, []);
  console.log("Mounted routes, assets, history, language and Dialog passed");
  await page.close();
}

async function timings(browser, url, width, height) {
  const runs = { cold: [], warm: [] };
  for (let i = 0; i < 5; i++) {
    const context = await browser.newContext({ viewport: { width, height } });
    for (const set of Object.values(runs)) {
      const page = await context.newPage();
      await page.goto(url + "/components/dialog/", { waitUntil: "domcontentloaded" });
      const result = await page.evaluate(async () => {
        const frame = () => new Promise(requestAnimationFrame);
        const start = performance.now();
        const trigger = () => document.querySelector('[data-example-module="dialog_form"] button[aria-haspopup="dialog"]');
        while (!trigger() && performance.now() - start < 10000) await frame();
        const ready = performance.now();
        const button = trigger();
        if (!button) throw new Error("Dialog trigger did not mount within 10 seconds");
        const rect = button.getBoundingClientRect();
        if (!button.contains(document.elementFromPoint(rect.x + rect.width / 2, rect.y + rect.height / 2))) {
          throw new Error("Dialog trigger is not reachable");
        }
        button.click();
        while (document.activeElement.id !== "dialog-form-name") {
          if (performance.now() - ready > 2000) throw new Error("Dialog did not focus the field");
          await frame();
        }
        const focused = performance.now();
        const entries = performance.getEntriesByType("resource").concat(performance.getEntriesByType("navigation"));
        return { ready, focused, bytes: entries.reduce((sum, entry) => sum + entry.transferSize, 0) };
      });
      if (i === 0 && set === runs.cold) {
        const sizes = await page.evaluate(() => performance.getEntriesByType("resource")
          .map((entry) => [new URL(entry.name).pathname, entry.encodedBodySize])
          .filter(([path]) => /\.(css|js|wasm)$/.test(path)));
        console.log("gzip asset bytes", JSON.stringify(sizes));
      }
      set.push(result);
      await page.close();
    }
    await context.close();
  }
  console.log(browser.version(), `${width}x${height} loopback gzip, five paired runs`, JSON.stringify(runs));
  for (const [label, samples] of Object.entries(runs)) {
    const median = (field) => samples.map((run) => run[field]).sort((a, b) => a - b)[2];
    console.log(label, "median", median("ready").toFixed(1), "ms to trigger,", median("focused").toFixed(1), "ms to focus,", median("bytes"), "bytes transferred");
  }
}

async function crawlMetadata(url) {
  for (const [file, type] of [["favicon.svg", "image/svg+xml"], ["favicon.ico", "image/x-icon"]]) {
    const icon = await fetch(url + "/" + file);
    assert.equal(icon.status, 200, file);
    assert.equal(icon.headers.get("content-type")?.split(";")[0], type);
    const bytes = Buffer.from(await icon.arrayBuffer());
    if (file.endsWith(".ico")) {
      assert.equal(bytes.readUInt16LE(2), 1);
      assert.equal(bytes.readUInt16LE(4), 2);
      assert.deepEqual([bytes[6], bytes[7], bytes[22], bytes[23]], [16, 16, 32, 32]);
    }
  }
  const sampleSitemap = renderSitemap(base, [
    ["", "dioxus-shadcn"],
    ["404.html", "Page not found"],
    ["components/dialog", "Dialog"],
  ]);
  assert.doesNotMatch(sampleSitemap, /404\.html/);
  assert.match(sampleSitemap, new RegExp(`<loc>${siteOrigin}${base}/components/dialog/</loc>`));

  const robotsRes = await fetch(url + "/robots.txt");
  assert.equal(robotsRes.status, 200, "robots.txt status");
  assert.match(robotsRes.headers.get("content-type") ?? "", /text\/plain/);
  const robotsBody = await robotsRes.text();
  assert.equal(robotsBody, renderRobots(base));
  assert.match(robotsBody, new RegExp(`^Sitemap: ${siteOrigin}${base}/sitemap\\.xml$`, "m"));

  const sitemapRes = await fetch(url + "/sitemap.xml");
  assert.equal(sitemapRes.status, 200, "sitemap.xml status");
  assert.match(sitemapRes.headers.get("content-type") ?? "", /application\/xml/);
  const sitemapBody = await sitemapRes.text();
  assert.ok(sitemapBody.startsWith('<?xml version="1.0" encoding="UTF-8"?>\n'));
  assert.doesNotMatch(sitemapBody, /404\.html|ui\.dioxuspress\.dev/);
  const locs = [...sitemapBody.matchAll(/<loc>([^<]+)<\/loc>/g)].map((match) => match[1]);
  const expected = [...routes.keys()]
    .filter((path) => path !== "missing/page")
    .map((path) => `${siteOrigin}${base}/${path ? path + "/" : ""}`);
  assert.equal(locs.length, expected.length, "sitemap URL count");
  assert.equal(new Set(locs).size, locs.length, "sitemap URLs must be unique");
  assert.deepEqual([...locs].sort(), [...expected].sort(), "sitemap URLs must match static routes");

  const missingMetadata = await fetch(url + "/missing.xml");
  assert.equal(missingMetadata.status, 404, "unknown dotted files still return 404");
  console.log(`Checked robots.txt and sitemap.xml (${locs.length} URLs) at ${base}/`);
}

const server = await serveSitePages(root, base);
try {
  const browser = await launchBrowser("scripts/site-pages-verify.mjs");
  try {
    await crawlMetadata(server.url);
    await withoutScripts(browser, server.url);
    await delayedWasm(browser, server.url);
    await mounted(browser, server.url);
    if (process.argv.includes("--timings")) {
      await timings(browser, server.url, 1280, 900);
      await timings(browser, server.url, 375, 812);
    }
  } finally {
    await browser.close();
  }
} finally {
  await server.stop();
}
