#!/usr/bin/env node
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { parseArgs } from "node:util";
import assert from "node:assert/strict";
import { expect, webkit } from "@playwright/test";
import { buildDocsCatalog, readWorkspaceVersion, siteExamples } from "./docs-catalog-builder.mjs";
import {
  accessibilityViolations,
  buttonLabelOverflow,
  checkAlertActions,
  checkAlertDialogFocus,
  checkAlertMessages,
  checkAspectRatioExample,
  checkAttachmentGallery,
  checkAttachmentStates,
  checkBadgeComposition,
  checkBadgeLabels,
  checkButtonGroupEdges,
  checkCalendarFocus,
  checkDatePickerFocus,
  checkChatComposer,
  checkCodeTabsExample,
  checkColorPickerFocus,
  checkDialogCloseFocus,
  checkDiffExample,
  checkDirectionExample,
  checkDocumentPicker,
  checkDropzone,
  checkEarlyDialogClose,
  checkExampleOutline,
  checkExampleRing,
  checkFabExample,
  checkFilterExample,
  checkForcedCommand,
  checkFieldFocus,
  checkForcedListbox,
  checkHero,
  checkHoverGalleryExample,
  checkStackExample,
  checkIndicator,
  checkInputGroupFocus,
  checkLinkExample,
  checkMarker,
  checkMenuButtonGap,
  checkMenuIndicators,
  checkMessageScrollerExample,
  checkNarrowAction,
  checkNumberInputFocus,
  checkOtpSelection,
  checkPhoneDock,
  checkRatingStars,
  checkResizableExample,
  checkSidebar,
  checkSliderExample,
  checkStatusExample,
  checkToastExample,
  emptyOverflow,
  focusEarlyDialogAction,
  hitGrid,
  launchBrowser,
  lowContrastText,
  messageOverflow,
  navigationOverflow,
  previewTextOverflow,
  serveDioxusWebWithStrictCsp,
  serveSitePages,
  setDarkTheme,
} from "./browser-check-support.mjs";

// Visits every component site route (RFC 0052) and fails on a console error,
// a route that renders the not found page, low text contrast or an axe-core
// violation (RFC 0054) in either theme, or horizontal overflow at 320 or 375px. Every
// theme preset (RFC 0057) gets the same contrast and axe-core checks on the
// pages in `presetPages`, chosen through the header theme menu.
const flag = { type: "boolean" };
const { values: options } = parseArgs({ options: {
  artifact: { type: "string" }, pr: flag, csp: flag, navigation: flag, contrast: flag,
  "webkit-search": flag, "fat-binary": flag,
} });
const { artifact, pr, csp: scriptsOnly, navigation: navigationOnly, contrast: contrastOnly } = options;
if ([pr, scriptsOnly, navigationOnly, contrastOnly].filter(Boolean).length > 1) {
  throw new Error("Choose one site check or omit the subset flag for the complete suite");
}
if (artifact !== undefined && (!artifact || !existsSync(join(artifact, "404.html")))) {
  throw new Error("Expected a prepared Pages artifact with 404.html");
}
const server = artifact
  ? await serveSitePages(artifact, "")
  : serveDioxusWebWithStrictCsp({ packageName: "dioxus-ui-site", port: 45241 });
const viewport = { width: 1280, height: 900 };
const cliInstall = `cargo install dioxus-shadcn-cli --version "${readWorkspaceVersion()}" --locked`;
// Blocks (RFC 0073), one route each.
const blockNames = readdirSync(new URL("../crates/dioxus-shadcn-cli/blocks/", import.meta.url))
  .filter((file) => file.endsWith(".json"))
  .map((file) => file.replace(/\.json$/, ""))
  .sort();
const routes = [
  { path: "/", page: "home" },
  { path: "/docs/getting-started", page: "getting-started" },
  { path: "/docs/theming", page: "theming" },
  ...buildDocsCatalog().catalog.map((item) => ({ path: `/components/${item.slug}`, page: "component", slug: item.slug })),
  { path: "/blocks", page: "blocks" },
  ...blockNames.map((name) => ({ path: `/blocks/${name}`, page: "block", block: name })),
];
const missingRoutes = ["/no-such-page", "/components/no-such-component"];
const prPaths = ["/", "/components/dialog", "/components/data-table", "/blocks/dashboard"];
const presets = readdirSync(new URL("../crates/dioxus-shadcn-cli/themes/", import.meta.url))
  .filter((file) => file.endsWith(".css"))
  .map((file) => file.replace(/\.css$/, ""))
  .sort();
// Pages with the most token pairs: the variants, status colors, and muted text.
const presetPages = ["/", "/components/button", "/components/alert", "/components/attachment", "/components/badge", "/components/code-tabs", "/components/item", "/components/link", "/components/tabs", "/components/toast", "/blocks/dashboard"];
// The examples each page should show, from the site's example list.
const examples = siteExamples();

async function visit(page, path) {
  const response = await page.goto(`${server.url}${path}`, { waitUntil: "domcontentloaded", timeout: 30000 });
  assert.equal(response?.status(), artifact && missingRoutes.includes(path) ? 404 : 200, path);
  const policy = response?.headers()["content-security-policy"] ?? "";
  assert.match(policy, /script-src 'self' 'wasm-unsafe-eval'/);
  assert.doesNotMatch(policy, /'unsafe-eval'/);
  const article = page.locator("main [data-site-page]");
  await article.waitFor({ state: "attached", timeout: 60000 });
  if (missingRoutes.includes(path)) await expect(article).toHaveAttribute("data-site-page", "not-found");
  const heading = await article.locator("h1").first().textContent();
  await expect(page).toHaveTitle(heading === "dioxus-shadcn" ? heading : heading + " · dioxus-shadcn");
  return article;
}

async function expectReadable(page, label, { audit = false } = {}) {
  for (const dark of [false, true]) {
    await setDarkTheme(page, dark);
    const theme = dark ? "dark" : "light";
    const failures = await page.evaluate(lowContrastText);
    if (failures.length > 0) {
      throw new Error(`${label} (${theme} theme): low contrast text: ${failures.slice(0, 5).join("; ")}`);
    }
    const violations = audit ? await accessibilityViolations(page) : [];
    if (violations.length > 0) {
      throw new Error(`${label} (${theme} theme): accessibility violations: ${violations.join("; ")}`);
    }
  }
  await setDarkTheme(page, false);
}

// Re-read computed colors after style/layout. A transition may start after
// the first frame, restart or be cancelled without settling its old promise.
async function settle(page, timeout = 3000) {
  await page.evaluate((timeout) => new Promise((resolve, reject) => {
    let previous = new Map();
    let stable = 0;
    let frames = 0;
    let frame;
    let lastChange = "no frames";
    let active = [];
    const describe = (element) =>
      `${element.localName}#${element.id} "${element.textContent.trim().slice(0, 35)}"`;
    const deadline = setTimeout(() => {
      cancelAnimationFrame(frame);
      reject(new Error(`${location.pathname} theme=${document.documentElement.dataset.theme}: ` +
        `unstable colors after ${timeout}ms (${frames} samples, ${stable} stable), ${lastChange}, transitions: ${active.slice(0, 4).join(", ") || "none"}`));
    }, timeout);
    function sample() {
      frames++;
      const colors = new Map();
      const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
      let changed = false;
      while (walker.nextNode()) {
        const node = walker.currentNode;
        if (!node.textContent.trim() || !node.parentElement?.getClientRects().length) continue;
        for (let el = node.parentElement; el && !colors.has(el); el = el.parentElement) {
          const style = getComputedStyle(el);
          const value = `${style.color} on ${style.backgroundColor} opacity=${style.opacity}`;
          colors.set(el, value);
          if (previous.get(el) !== value) {
            changed = true;
            lastChange = `${describe(el)} ${value}`;
          }
        }
      }
      active = document.getAnimations()
        .filter((animation) => animation instanceof CSSTransition &&
          (animation.pending || animation.playState === "running") && colors.has(animation.effect?.target))
        .map((animation) => `${describe(animation.effect.target)} ${colors.get(animation.effect.target)} ${animation.transitionProperty}`);
      stable = changed || active.length || previous.size !== colors.size ? 0 : stable + 1;
      previous = colors;
      if (stable >= 2) {
        clearTimeout(deadline);
        resolve();
      } else {
        frame = requestAnimationFrame(sample);
      }
    }
    frame = requestAnimationFrame(sample);
  }), timeout);
}

// A parent's transition can schedule another transition on a nested badge.
// Run this separately from the contrast check so removing motion cannot pass it.
async function checkThemeTransition(page) {
  await page.setContent(`
    <style>
      body { background: white; }
      #parent { background-color: white; transition: background-color 100ms; }
      #child { color: white; transition: color 120ms 50ms; }
    </style>
    <div id="parent"><span id="child">9+</span></div>
  `);
  await page.evaluate(() => {
    const parent = document.getElementById("parent");
    const child = document.getElementById("child");
    void getComputedStyle(parent).backgroundColor;
    parent.addEventListener("transitionend", () => {
      child.style.color = "black";
    }, { once: true });
    child.addEventListener("transitionrun", () => child.dataset.moved = "yes");
    parent.style.backgroundColor = "#eee";
  });
  await settle(page);
  const badge = page.locator("#child");
  assert.equal(await badge.evaluate((el) => getComputedStyle(el).color), "rgb(0, 0, 0)");
  assert.equal(await badge.getAttribute("data-moved"), "yes");
  assert.deepEqual(await page.evaluate(lowContrastText), []);

  await badge.evaluate((el) => { el.style.color = "#eee"; });
  await settle(page);
  assert.match((await page.evaluate(lowContrastText)).join(" "), /"9\+" 1\.00:1/);

  await badge.evaluate((el) => {
    el.style.transition = "color 60s";
    el.style.color = "black";
  });
  await assert.rejects(settle(page, 400), /unstable colors.*transitions: .*#child.*9\+.*color/);
}

async function expectNoSidewaysScroll(page, label) {
  await page.setViewportSize({ width: 375, height: 800 });
  const widths = await page.evaluate(() => [document.documentElement.scrollWidth, document.documentElement.clientWidth]);
  await page.setViewportSize(viewport);
  if (widths[0] > widths[1]) {
    throw new Error(`${label} at 375px: page is ${widths[0]}px wide in a ${widths[1]}px viewport`);
  }
}

// Every listed example renders a preview, and its Code tab shows the source
// that defines the rendered demo component.
async function expectExamples(page, route) {
  const listed = examples.filter((example) => example.slug === route.slug);
  const expected = listed.map((example) => example.title);
  const sections = page.locator("main [data-site-example]");
  await expect(page.locator("main [data-example-mode]")).toHaveCount(2);
  await expect(sections.locator("[data-example-mode]")).toHaveCount(0);
  const rendered = await sections.evaluateAll((elements) => elements.map((element) => element.dataset.siteExample));
  if (JSON.stringify(rendered) !== JSON.stringify(expected)) {
    throw new Error(`${route.path}: expected examples ${JSON.stringify(expected)}, got ${JSON.stringify(rendered)}`);
  }
  for (const { title, demo, module, features, bilingual } of listed) {
    const section = page.locator(`main [data-example-module="${module}"]`);
    await expect(section).toHaveAttribute("data-example-features", features.join(","));
    // A hidden transition can otherwise stall the first light/dark round trip.
    const hiddenTransitions = await section.locator("[data-example-cargo]:not([open]) [data-site-copy]").evaluateAll(
      (buttons) => buttons.filter((button) => getComputedStyle(button).transitionProperty !== "none").length,
    );
    if (hiddenTransitions) throw new Error(`${module}: hidden Copy buttons transition on theme changes`);
    // Scope to the card's own tabs; an example may render tabs of its own.
    const tabs = section.getByRole("tablist", { name: `${title} example`, exact: true });
    const preview = section.locator("[data-site-example-preview]");
    await expect(preview).toBeVisible();
    const drawn = await preview.evaluate((element) =>
      [...element.querySelectorAll("*")].some((child) => child.getBoundingClientRect().width > 0),
    );
    if (!drawn) {
      throw new Error(`${route.path}: the ${title} example renders nothing`);
    }
    await tabs.getByRole("tab", { name: "Code" }).click();
    const source = section.locator("[data-site-example-source]");
    await expect(source).toBeVisible();
    const args = bilingual ? "#[props(default)] zh: bool" : "";
    const signature = (await source.textContent())?.split(`fn ${demo}(`)[1]?.split(") -> Element")[0]?.trim();
    const configurable = module === "textarea_form" || module === "dialog_form";
    if (configurable ? !signature?.startsWith(args + ",") : signature !== args) {
      throw new Error(`${route.path}: the ${title} example has no source`);
    }
    await expectReadable(page, `${route.path} ${title} source`);
    await tabs.getByRole("tab", { name: "Preview" }).click();
    await expect(preview).toBeVisible();
  }
}

// A block page shows the block in a preview frame, its copied source on the
// Code tab, and its docs page.
async function expectBlock(page, route) {
  const preview = page.locator("main [data-site-block-preview]");
  await expect(preview).toBeVisible();
  const drawn = await preview.evaluate((element) =>
    [...element.querySelectorAll("*")].some((child) => child.getBoundingClientRect().width > 0),
  );
  if (!drawn) {
    throw new Error(`${route.path}: the block renders nothing`);
  }
  const component = route.block.split("-").map((part) => part[0].toUpperCase() + part.slice(1)).join("");
  const tabs = page.getByRole("tablist", { name: /block$/ });
  await tabs.getByRole("tab", { name: "Code" }).click();
  await expect(page.locator("main [data-site-block-source]")).toContainText(`pub fn ${component}Block(`);
  await tabs.getByRole("tab", { name: "Preview" }).click();
  await expect(page.locator("main [data-site-reference]").getByRole("heading", { name: "Behavior" })).toHaveCount(1);
}

async function checkField(page) {
  const form = page.locator('[data-example-module="field_basic"]');
  const email = form.getByRole("textbox", { name: "Email" });
  const username = form.getByRole("textbox", { name: "Username" });
  await expect(email).toHaveAccessibleDescription("We never share your email.");
  await expect(username).toHaveAccessibleDescription("Use at least 3 characters.");
  await username.fill("Ada");
  await expect(username).toHaveAttribute("aria-invalid", "false");
  await expect(username).not.toHaveAttribute("aria-describedby");
  await expect(username).toHaveAccessibleDescription("");
  await username.fill("ab");
  await expect(username).toHaveAttribute("aria-invalid", "true");
  await expect(username).toHaveAccessibleDescription("Use at least 3 characters.");
}

async function checkMetrics(page) {
  const preview = page.locator("[data-site-block-preview]");
  const metrics = preview.locator('dl[aria-label="Key metrics"]');
  const search = preview.getByRole("searchbox", { name: "Search customers" });
  await expect(metrics.getByRole("term")).toHaveText(["Revenue", "Orders", "Customers", "Refund rate"]);
  // At 768 the site and dashboard sidebars are both expanded.
  for (const width of [1280, 768, 375, 320]) {
    await page.setViewportSize({ ...viewport, width });
    await expect.poll(() => preview.evaluate((frame) => frame.scrollHeight - frame.clientHeight),
      { message: `Nested Dashboard scroll at ${width}px` }).toBe(0);
    await expect.poll(() => search.evaluate((input) => input.clientWidth),
      { message: `Clipped customer search at ${width}px` }).toBeGreaterThanOrEqual(160);
    await expect.poll(() => metrics.evaluate((list) => list.scrollWidth - list.clientWidth),
      { message: `Dashboard metrics overflow at ${width}px` }).toBe(0);
    // Scroll the article to the preview, never the metrics to one value.
    await preview.scrollIntoViewIfNeeded();
    await expect(metrics).toBeInViewport({ ratio: 1 });
    await expect(metrics.getByText("Refund rate")).toBeInViewport({ ratio: 1 });
    await expect(metrics.getByText("1.4%")).toBeInViewport({ ratio: 1 });
  }
  await page.setViewportSize(viewport);
}

async function checkPresets(page, paths) {
  const root = page.locator("html");
  const themeMenu = page.getByRole("combobox", { name: "Theme", exact: true });
  // Each preset sets data-theme on the root, overrides the default :root
  // semantic tokens, brings its own color scheme, stays readable, and passes
  // axe-core.
  const defaultLightPrimary = await page.evaluate(() => {
    document.documentElement.removeAttribute("data-theme");
    document.documentElement.classList.remove("dark");
    return getComputedStyle(document.documentElement).getPropertyValue("--primary").trim();
  });
  for (const path of paths) {
    await visit(page, path);
    if (path === "/components/badge") {
      await expect(page.getByText("9+", { exact: true })).toBeVisible();
    }
    const example = {
      "/components/alert": "alert_actions",
      "/components/attachment": "attachment_states",
      "/components/toast": "toast_variants",
    }[path];
    const card = example && page.locator(`[data-example-module="${example}"]`);
    if (card) {
      await card.locator("[data-site-density-controls] button").last().click();
    }
    for (const preset of presets) {
      await themeMenu.selectOption(preset);
      await expect(root).toHaveAttribute("data-theme", preset);
      await expect(root).not.toHaveClass(/\bdark\b/);
      await settle(page);
      if (preset === "corporate") {
        const activePrimary = await page.evaluate(() =>
          getComputedStyle(document.documentElement).getPropertyValue("--primary").trim(),
        );
        if (!activePrimary || activePrimary === defaultLightPrimary) {
          throw new Error(
            `${path} (${preset} preset): --primary remained ${activePrimary} (overridden by :root)`,
          );
        }
      }
      const label = `${path} (${preset} preset)`;
      if (card) {
        // Large preset radii can cut into a short label's Touch target.
        const buttons = card.locator("[data-site-example-preview] button");
        if (example === "toast_variants") {
          const info = buttons.nth(1);
          assert.deepEqual((await info.evaluate(hitGrid)).misses, [], label);
          await info.press("Enter");
          const close = card.locator('[data-site-example-preview] [role="status"] button');
          await close.focus();
          assert.deepEqual((await close.evaluate(hitGrid, false)).misses, [], label);
        } else {
          const target = example === "alert_actions" ? buttons.last() : buttons.first();
          assert.deepEqual((await target.evaluate(hitGrid)).misses, [], label);
        }
      }
      const failures = await page.evaluate(lowContrastText);
      if (failures.length > 0) {
        throw new Error(`${label}: low contrast text: ${failures.slice(0, 5).join("; ")}`);
      }
      const violations = await accessibilityViolations(page);
      if (violations.length > 0) {
        throw new Error(`${label}: accessibility violations: ${violations.join("; ")}`);
      }
    }
    await themeMenu.selectOption("system");
    await expect(root).not.toHaveAttribute("data-theme");
    console.log(`${path}: passed ${presets.length} theme presets`);
  }
}

// Install before navigation. A full navigation discards JS state in the
// document, so retain policy failures in the same log as page errors.
async function watchSite(page) {
  // A debug dx build connects to the development socket even when served
  // statically. Keep that one connection idle without masking console errors.
  await page.routeWebSocket((url) => url.host === new URL(server.url).host && url.pathname === "/_dioxus", () => {});
  const errors = [];
  page.on("console", (message) => {
    if (artifact && message.text().startsWith("Failed to load resource: the server responded with a status of 404")
      && missingRoutes.some((path) => message.location().url === server.url + path)) return;
    if (message.type() === "error") errors.push(message.text());
  });
  page.on("pageerror", (error) => errors.push(String(error)));
  await page.exposeFunction("reportSiteViolation", (issue) => errors.push(issue));
  await page.addInitScript(() => {
    document.addEventListener("securitypolicyviolation", (event) => {
      window.reportSiteViolation(`${location.pathname}: ${event.violatedDirective} refused ${event.blockedURI} (${event.sourceFile}:${event.lineNumber})`);
    });
  });
  return errors;
}

async function checkFadeRecipes(page) {
  for (const [slug, module, action, expected] of [
    ["textarea", "textarea_form", "Submit feedback", "Sent"],
    ["table", "table_status", "Inspect", "Ada Lovelace"],
  ]) {
    await visit(page, "/components/" + slug);
    const view = page.locator(`[data-example-module="${module}"] [data-site-example-preview]`);
    await view.evaluate((node) => node.style.setProperty("--dxui-duration-fast", "3s"));
    const submit = view.getByRole("button", { name: action });
    const status = view.getByRole("status");
    const preset = view.getByRole("button", { name: "Preset 1" });
    if (slug === "textarea") await preset.press("Enter");
    await submit.first().press("Enter");
    await expect(status).toContainText(expected);
    await expect(submit.first()).toBeFocused();
    const message = slug === "textarea" ? status.locator("p") : status;
    const fade = await message.evaluateHandle((node) => node.getAnimations().find((a) => a.transitionProperty === "opacity"));
    assert.equal(await fade.evaluate((animation) => animation?.playState), "running", module);
    if (slug === "textarea") {
      await preset.press("Enter");
      await expect(status).toBeEmpty();
      await view.evaluate((node) => node.dataset.dxuiMotion = "off");
      await submit.press("Enter");
    } else {
      await submit.nth(1).press("Enter");
      await expect(status).toContainText("Grace Hopper");
      await expect(submit.nth(1)).toBeFocused();
      await page.emulateMedia({ reducedMotion: "reduce" });
    }
    await expect.poll(() => fade.evaluate((animation) => animation.playState)).toBe("idle");
    await fade.dispose();
    await expect(message).toHaveCSS("opacity", "1");
    assert.equal(await message.evaluate((node) => node.getAnimations().length), 0);
  }
  await page.emulateMedia({ reducedMotion: "no-preference" });
  console.log("Status fade recipes passed on the feedback and member screens");
}

async function checkSiteScripts(page, errors) {
  // Measure a live timeout, including cancellation on client-side navigation.
  await page.addInitScript(() => {
    const start = window.setTimeout;
    const stop = window.clearTimeout;
    const live = new Set();
    window.countdownTimers = live;
    window.setTimeout = (callback, ms, ...args) => {
      if (ms !== 1000) return start(callback, ms, ...args);
      const id = start(() => { live.delete(id); callback(...args); }, ms);
      live.add(id);
      return id;
    };
    window.clearTimeout = (id) => { live.delete(id); stop(id); };
  });
  await visit(page, "/components/countdown");
  const timer = page.locator('[data-example-module="countdown_sale"] span[role="timer"]');
  const clock = () => page.evaluate(() => window.countdownTimers.size);
  const origin = await page.evaluate(() => performance.timeOrigin);
  const initial = await timer.textContent();
  await expect.poll(async () => errors.length > 0 || (await timer.textContent()) !== initial).toBe(true);
  assert.deepEqual(errors, []);
  await expect.poll(clock).toBe(1);
  await page.locator("#site-theme").selectOption("dark");
  await expect(page.locator("html")).toHaveClass(/\bdark\b/);
  await expect(timer).not.toHaveText(await timer.textContent());
  await expect.poll(clock).toBe(1);
  await page.locator("#site-theme").selectOption("system");
  await page.locator('aside a[href$="/components/dialog"]').click();
  await expect(timer).toHaveCount(0);
  assert.equal(await page.evaluate(() => performance.timeOrigin), origin);
  assert.equal(await clock(), 0, "leaving Countdown must cancel its pending timer");

  const clipboard = () => page.evaluate(() => navigator.clipboard.readText());
  const code = page.getByRole("button", { name: "Copy code", exact: true }).first();
  await page.evaluate(() => navigator.clipboard.writeText("pending"));
  await code.click();
  await expect(code).toHaveText("Copied");
  await expect.poll(clipboard).toBe("dxui add dialog");
  const share = page.locator('[data-example-module="dialog_share"]');
  const dialog = page.getByRole("dialog", { name: "Share link" });
  const openShare = () => share.getByRole("button", { name: "Share preview" }).click();
  await openShare();
  const url = await dialog.getByLabel("Preview URL").inputValue();
  await dialog.getByRole("button", { name: "Copy", exact: true }).click();
  await expect.poll(clipboard).toBe(url);
  await expect(dialog.getByRole("status")).toContainText("Link ready to paste");
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();

  await page.context().clearPermissions();
  await page.context().grantPermissions(["clipboard-read"]);
  await code.click();
  await expect(code).toHaveText("Failed");
  await expect(code.locator("..").getByRole("status")).toContainText("Select the text");
  await expect.poll(clipboard).toBe(url);
  await openShare();
  await dialog.getByRole("button", { name: "Copy", exact: true }).click();
  await expect(dialog.getByRole("status")).toContainText("Select the link");
  await expect(dialog.getByLabel("Preview URL")).toHaveValue(url);
  await expect.poll(clipboard).toBe(url);
  await page.keyboard.press("Escape");
  await page.locator("[data-site-lang-toggle]").click();
  await share.getByRole("button", { name: "分享预览" }).click();
  const translated = share.getByRole("dialog", { name: "分享链接" });
  await translated.getByRole("button", { name: "复制", exact: true }).click();
  await expect(translated.getByRole("status")).toContainText("请选中链接并手动复制");
  await expect(translated.getByLabel("预览链接")).toHaveValue(url);
  await page.context().grantPermissions(["clipboard-read", "clipboard-write"]);
  await page.keyboard.press("Escape");
  await page.locator("[data-site-lang-toggle]").click();
  await code.click();
  await expect.poll(clipboard).toBe("dxui add dialog");
  await expect(code).toHaveText("Copied");
  await checkFadeRecipes(page);
  assert.deepEqual(errors, []);
}

async function checkEvalRefused(browser) {
  const probe = await browser.newPage();
  try {
    const errors = await watchSite(probe);
    await visit(probe, "/");
    assert.deepEqual(errors, []);
    // Execute in the page's own script context. DevTools evaluation bypasses CSP.
    const url = server.url + "/blocked-script.js";
    await probe.route(url, (route) => route.fulfill({
      contentType: "text/javascript", body: 'try { eval("void 0"); } catch {}',
    }));
    await probe.addScriptTag({ url });
    await expect.poll(() => errors.join("\n")).toContain("script-src refused eval");
  } finally {
    await probe.close();
  }
}

async function checkGallery(page, zh, activate) {
  const { catalog } = buildDocsCatalog();
  const gallery = page.locator("[data-site-gallery]");
  const links = gallery.getByRole("link");
  const filter = gallery.getByRole("combobox", { name: zh ? "组件分类" : "Component category" });
  const checkRoutes = async (items) => {
    await expect(links).toHaveCount(items.length);
    assert.deepEqual(await links.evaluateAll((nodes) => nodes.map((a) => a.pathname).sort()),
      items.map(({ slug }) => "/components/" + slug).sort());
  };
  await checkRoutes(catalog);
  const drawings = await links.locator('svg[aria-hidden="true"]').evaluateAll((nodes) => nodes.map((svg) => {
    const { x, y, width, height } = svg.getBBox();
    const box = svg.viewBox.baseVal;
    return width > 0 && height > 0 && x >= 0 && y >= 0 && x + width <= box.width && y + height <= box.height
      ? svg.innerHTML : null;
  }));
  assert.ok(!drawings.includes(null), "blank or clipped thumbnail");
  assert.equal(new Set(drawings).size, catalog.length, "one distinct diagram per component");
  await expect(links.locator("button, input, a, [tabindex]")).toHaveCount(0);
  await filter.selectOption("overlays");
  const overlays = catalog.filter((item) => item.category === "overlays");
  await checkRoutes(overlays);
  const list = gallery.getByRole("button", { name: zh ? "列表视图" : "List view" });
  await activate(list);
  await expect(list).toHaveAttribute("aria-pressed", "true");
  await checkRoutes(overlays);
  await expect(links.locator("svg")).toHaveCount(0);
  await filter.selectOption("all");
  await checkRoutes(catalog);
  await activate(gallery.getByRole("button", { name: zh ? "网格视图" : "Grid view" }));
  await expect(links.locator("svg")).toHaveCount(catalog.length);
  await activate(gallery.getByRole("link", { name: zh ? "Dialog 对话框" : "Dialog", exact: true }));
  await expect(page.locator('[data-component="dialog"]')).toBeVisible();
}

async function checkHomeReflow(page, home) {
  const original = page.viewportSize();
  await page.evaluate(() => document.documentElement.style.fontSize = "200%");
  for (const width of [320, 375]) {
    await page.setViewportSize({ width, height: 760 });
    for (const dir of ["ltr", "rtl"]) {
      await home.evaluate((node, dir) => node.dir = dir, dir);
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), width, dir + " home at 200%");
      const controls = home.locator(".settings, .settings button, [data-site-gallery] select, [data-site-gallery] button");
      assert.ok(await controls.evaluateAll((nodes) => nodes.every((node) => {
        const { left, right } = node.getBoundingClientRect();
        return left >= 0 && right <= innerWidth && node.scrollWidth <= node.clientWidth + 1;
      })), dir + " settings and gallery controls at 200%");
      const languages = home.getByText(/^(bash|rust)$/);
      await expect(languages).toHaveCount(2);
      assert.ok(await languages.evaluateAll((labels) => labels.every((label) => {
        const text = label.getBoundingClientRect();
        const copy = label.parentElement.querySelector("[data-site-copy]").getBoundingClientRect();
        return text.bottom <= copy.top || text.right <= copy.left || copy.right <= text.left;
      })), dir + " visible language next to Copy");
      const labels = home.locator("#catalog, [data-example-mode]").or(languages);
      const broken = await labels.evaluateAll((nodes) => nodes.flatMap((node) => {
        const text = node.firstChild;
        return Array.from(text.data.matchAll(/[A-Za-z]+/g), (match) => {
          const word = new Range();
          word.setStart(text, match.index);
          word.setEnd(text, match.index + match[0].length);
          return word.getClientRects().length > 1 ? match[0] : null;
        }).filter(Boolean);
      }));
      assert.deepEqual(broken, [], dir + " whole words in home labels at 200%");
    }
  }
  await home.evaluate((node) => node.removeAttribute("dir"));
  await page.evaluate(() => document.documentElement.style.removeProperty("font-size"));
  await page.setViewportSize(original);
}

async function checkHome(browser) {
  for (const touch of [false, true]) {
    const page = await browser.newPage({ hasTouch: touch, viewport: touch ? { width: 320, height: 740 } : viewport });
    const errors = await watchSite(page);
    const activate = (item) => touch ? item.tap() : item.press("Enter");
    for (const zh of [false, true]) {
      const home = await visit(page, zh ? "/?lang=zh" : "/?lang=en");
      await expect(page.locator("aside[data-site-catalog]")).toHaveCount(0);
      const toggle = home.getByRole("switch", { name: zh ? "每周摘要" : "Weekly digest" });
      const save = home.getByRole("button", { name: zh ? "保存" : "Save", exact: true });
      const dialog = home.getByRole("dialog");
      await expect(toggle).toBeInViewport();
      await activate(toggle);
      await expect(toggle).toBeChecked();
      const dracula = home.getByRole("button", { name: "Dracula", exact: true });
      await activate(dracula);
      await expect(page.locator("#site-theme")).toHaveValue("dracula");
      await expect(page.locator("html")).toHaveAttribute("data-theme", "dracula");
      await expect(dracula).toHaveAttribute("aria-pressed", "true");
      await expect(toggle).toBeChecked();
      await page.locator("#site-theme").selectOption("system");
      await expect(dracula).toHaveAttribute("aria-pressed", "false");
      await expect(toggle).toBeChecked();
      await activate(save);
      await expect(dialog).toContainText(zh ? "每周摘要开启" : "Weekly digestOn");
      const cancel = dialog.getByRole("button", { name: zh ? "取消" : "Cancel" });
      // locator.press would move focus itself, racing the dialog's first frame.
      if (touch) await cancel.tap();
      else {
        await expect(cancel).toBeFocused();
        await page.keyboard.press("Enter");
      }
      await expect(dialog).toBeHidden();
      if (!touch) await expect(save).toBeFocused();
      await expect(home.locator(".settings [role=status]")).toHaveText(zh ? "未保存" : "Unsaved");
      await activate(save);
      const confirm = dialog.getByRole("button", { name: zh ? "确认" : "Confirm" });
      if (touch) await confirm.tap();
      else {
        await expect(cancel).toBeFocused();
        await page.keyboard.press("Tab");
        await expect(confirm).toBeFocused();
        await page.keyboard.press("Enter");
      }
      await expect(home.locator(".settings [role=status]")).toHaveText(zh ? "已保存" : "Saved");
      await activate(toggle);
      await activate(home.getByRole("button", { name: zh ? "重置" : "Reset" }));
      await expect(toggle).toBeChecked();
      await activate(home.locator("summary"));
      for (const mode of ["source", "crate"]) {
        await activate(home.locator('[data-example-mode="' + mode + '"]'));
        const local = mode === "source";
        await expect(home.locator("code.language-bash")).toContainText(cliInstall);
        await expect(home.locator("code.language-bash")).toContainText(local ? "dxui add badge button card dialog switch" : "--features badge,button,card,dialog,switch");
        const source = home.locator("code.language-rust");
        await expect(source).toContainText(local ? "use crate::components::ui" : "use dioxus_shadcn::");
        await expect(source).toContainText("fn NotificationSettings");
        await expect(source).toContainText("fn main()");
      }
      await expect(home.locator('a[href="/blocks/settings"]')).toBeVisible();
      await activate(home.getByRole("link", { name: zh ? "浏览组件" : "Browse components" }));
      await expect(home.locator("#catalog")).toBeFocused();
      await expect(home.locator("#catalog")).toBeInViewport({ ratio: 1 });
      if (touch) await checkHomeReflow(page, home);
      await checkGallery(page, zh, activate);
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), page.viewportSize().width);
    }
    assert.deepEqual(errors, []);
    await page.close();
  }
  console.log("Home settings, both quick starts and catalog passed in EN/ZH by keyboard and touch");
}

async function checkTreeNavigation(page) {
  await page.setViewportSize({ width: 320, height: 568 });
  const article = await visit(page, "/components/tree?lang=en");
  const tree = article.getByRole("tree");
  const src = tree.getByRole("treeitem").first();
  const main = tree.locator('[aria-selected="true"]');
  const folder = tree.locator('[aria-level="2"][aria-expanded]');
  await expect(main).toHaveAttribute("tabindex", "0");
  await main.focus();
  for (const guard of [{ isComposing: true }, { keyCode: 229 }]) {
    for (const key of ["ArrowDown", "c", "Enter"]) {
      const accepted = await main.evaluate((node, init) =>
        node.dispatchEvent(new KeyboardEvent("keydown", { bubbles: true, cancelable: true, ...init })),
      { key, ...guard });
      assert.ok(accepted, `Tree intercepted ${key} during composition`);
      await expect(main).toBeFocused();
    }
  }
  await src.evaluate((node) => node.setAttribute("aria-disabled", "true"));
  await page.keyboard.press("ArrowLeft");
  await expect(main).toBeFocused();
  await src.evaluate((node) => node.removeAttribute("aria-disabled"));
  await page.keyboard.press("ArrowLeft");
  await expect(src).toBeFocused();
  await src.evaluate((node) => node.setAttribute("aria-disabled", "true"));
  await expect(main).toHaveAttribute("tabindex", "0");
  await src.evaluate((node) => node.removeAttribute("aria-disabled"));
  await page.keyboard.press("c");
  await expect(folder).toBeFocused();
  await tree.evaluate((node) => { node.dir = "rtl"; });
  const arrow = folder.locator(":scope > div svg").first();
  await expect(arrow).toHaveCSS("rotate", "180deg");
  await page.keyboard.press("ArrowLeft");
  await expect(folder).toHaveAttribute("aria-expanded", "true");
  await expect(arrow).toHaveCSS("rotate", "90deg");
  await page.keyboard.press("ArrowRight");
  await expect(folder).toHaveAttribute("aria-expanded", "false");
  await expect(main).toHaveText("main.rs");
  await expect(tree.locator('[tabindex="0"]')).toHaveCount(1);
}

async function checkMonthReflow(page) {
  await page.setViewportSize({ width: 320, height: 640 });
  for (const lang of ["en", "zh"]) {
    for (const slug of ["calendar", "date-picker", "date-time-picker"]) {
      const article = await visit(page, "/components/" + slug + "?lang=" + lang);
      const examples = article.locator("[data-site-example-preview]").filter({ has: page.locator("[data-date]") });
      await expect(examples).toHaveCount(slug === "date-time-picker" ? 1 : 2);
      for (const button of await article.locator("[data-site-density-controls] button:last-child").all()) {
        await button.click();
      }
      for (const size of [100, 200]) {
        await page.evaluate((size) => { document.documentElement.style.fontSize = size + "%"; }, size);
        for (const example of await examples.all()) {
          const trigger = example.locator("[aria-haspopup=dialog]");
          if (slug !== "calendar") {
            if (size === 100) assert.ok((await trigger.boundingBox()).height >= 44);
            await trigger.press("Enter");
          }
          const grid = example.getByRole("grid");
          await expect(grid).toBeVisible();
          const issues = await grid.evaluate((node, size) => {
            const headers = [...node.querySelectorAll("[role=columnheader]")];
            const days = [...node.querySelectorAll("[data-date]")];
            const failures = [];
            if (days.length !== 42 || headers.length !== 7) failures.push("incomplete month");
            const dialog = node.closest('[role=dialog]');
            if ((size === 100 || dialog) && node.scrollWidth > node.clientWidth) failures.push("week clipped");
            let previous;
            for (const [i, day] of days.entries()) {
              const rect = day.getBoundingClientRect();
              const head = headers[i % 7].getBoundingClientRect();
              if (Math.abs(head.x + head.width / 2 - rect.x - rect.width / 2) > 1) failures.push("misaligned");
              // The sr-only prefix is a separate node. Measure just the visible number.
              const range = new Range();
              range.selectNodeContents([...day.childNodes].find((n) => n.nodeType === 3 && n.textContent.trim()));
              const text = range.getBoundingClientRect();
              if (i % 7 && text.left < previous.right) failures.push(day.dataset.date + " overlaps");
              previous = text;
            }
            return failures;
          }, size);
          assert.deepEqual(issues, [], `${slug} ${lang} at ${size}%`);
          if (size === 200) {
            const stop = grid.locator('[tabindex="0"]');
            if (slug === "calendar") await stop.focus();
            await expect(stop).toBeFocused();
            await expect(stop).toBeInViewport({ ratio: 0.99 });
            for (const [key, date] of [["End", 17], ["ArrowLeft", 16], ["ArrowLeft", 15], ["ArrowLeft", 14], ["Home", 11]]) {
              await page.keyboard.press(key);
              await expect(stop).toHaveAttribute("data-date", "2026-10-" + date);
              await expect(stop).toBeFocused();
              await expect(stop).toHaveCSS("outline-style", "solid");
              await expect(stop).toBeInViewport({ ratio: 0.99 });
              await expect.poll(() => stop.evaluate((el) => {
                const grid = el.closest("[role=grid]").getBoundingClientRect();
                const box = el.getBoundingClientRect();
                return Math.min(box.left - grid.left, grid.right - box.right);
              })).toBeGreaterThanOrEqual(1.5);
            }
          }
          if (slug !== "calendar") {
            assert.ok(await example.getByRole("dialog").evaluate((el) => el.scrollWidth <= el.clientWidth),
              "Keep the picker inside its dialog");
            await page.keyboard.press("Escape");
            await expect(trigger).toBeFocused();
            const value = trigger.locator("[data-placeholder]");
            if (await value.count()) {
              assert.ok(await value.evaluate((el) => el.scrollWidth <= el.clientWidth && el.scrollHeight <= el.clientHeight),
                "Keep the picker value readable");
            }
          }
        }
      }
      await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
    }
  }
}

async function checkWheelPositions(page) {
  await page.setViewportSize({ width: 1024, height: 768 });
  for (const [slug, count] of [["calendar", 3], ["date-time-picker", 8]]) {
    const article = await visit(page, "/components/" + slug + "?lang=en");
    // The closed picker mounts two more columns without layout boxes.
    const wheels = article.locator("[data-site-example-preview]").getByRole("listbox");
    await expect(wheels).toHaveCount(count);
    const offsets = () => wheels.evaluateAll((nodes) => nodes.map((node) => {
      const row = node.querySelector('[aria-selected=true]').getBoundingClientRect();
      const mark = node.querySelector('[aria-hidden=true]').getBoundingClientRect();
      return Math.round(Math.abs(row.top + row.height / 2 - mark.top - mark.height / 2));
    }));
    const centered = Array(count).fill(0);
    assert.deepEqual(await offsets(), centered);
    await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
    assert.deepEqual(await offsets(), centered, slug + " at double text size");
    await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
    await article.evaluate((node) => node.style.setProperty("--spacing", "5px"));
    await wheels.evaluateAll((nodes) => nodes.forEach((node) => { node.style.height = "152px"; }));
    assert.deepEqual(await offsets(), centered, slug + " with custom spacing and height");
    const year = wheels.first();
    const stack = year.locator('[aria-selected=true]').locator("..");
    await page.emulateMedia({ reducedMotion: "no-preference" });
    await expect(stack).toHaveCSS("transition-property", /transform/);
    await expect(stack).toHaveCSS("transition-duration", "0.15s");
    await year.press("End");
    await expect(year).toHaveCSS("outline-style", "solid");
    await expect(year.getByRole("option").last()).toHaveAttribute("aria-selected", "true");
    await expect.poll(offsets).toEqual(centered);
    await page.emulateMedia({ reducedMotion: "reduce" });
    await expect(stack).toHaveCSS("transition-property", "none");
    await year.press("Home");
    await expect(year.getByRole("option").first()).toHaveAttribute("aria-selected", "true");
    assert.deepEqual(await offsets(), centered);
    await article.evaluate((node) => { node.dataset.dxuiMotion = "off"; });
    await page.emulateMedia({ reducedMotion: "no-preference" });
    await expect(stack).toHaveCSS("transition-property", "none");
    await year.press("ArrowDown");
    await expect(year.getByRole("option").nth(1)).toHaveAttribute("aria-selected", "true");
    assert.deepEqual(await offsets(), centered);
    await page.emulateMedia({ reducedMotion: null });
  }
  await page.setViewportSize({ width: 320, height: 640 });
  for (const lang of ["en", "zh"]) {
    for (const [slug, groups] of [["calendar", [3]], ["date-time-picker", [3, 2, 3]]]) {
      const article = await visit(page, `/components/${slug}?lang=${lang}`);
      const preview = article.locator("[data-site-example-preview]").last();
      const columns = preview.getByRole("listbox");
      await expect(columns).toHaveCount(groups.reduce((sum, n) => sum + n, 0));
      for (const size of [100, 150, 200]) {
        await page.evaluate((size) => { document.documentElement.style.fontSize = size + "%"; }, size);
        assert.ok(await preview.evaluate((el) =>
          el.scrollWidth <= el.clientWidth && document.documentElement.scrollWidth <= innerWidth
        ), `${slug} ${lang} overflows at ${size}%`);
        const measurements = await columns.evaluateAll((nodes) => nodes.map((node) => {
          const column = node.getBoundingClientRect();
          const range = new Range();
          range.selectNodeContents(node.querySelector('[aria-selected=true]'));
          const text = range.getBoundingClientRect();
          return {
            top: Math.round(column.top),
            fits: text.width > 0 && text.left >= column.left && text.right <= column.right,
          };
        }));
        for (const count of groups) {
          const group = measurements.splice(0, count);
          assert.ok(group.every((c) => c.fits && c.top === group[0].top), JSON.stringify(group));
        }
      }
      if (slug === "calendar") {
        // Replacing keyed dates above a wheel must not move it under the pointer.
        const year = columns.first();
        for (const [density, expected] of [[1, "2027"], [2, "2028"]]) {
          await article.locator("[data-site-density-controls]").last().locator("button").nth(density).click();
          await year.focus();
          const top = await year.evaluate((el) => {
            el.scrollIntoView({ block: "center", behavior: "instant" });
            return el.getBoundingClientRect().top;
          });
          await page.keyboard.press("ArrowDown");
          await expect(year.locator("[aria-selected=true]")).toHaveText(expected);
          assert.ok(Math.abs((await year.boundingBox()).y - top) < 1, "Changing years moved the wheel");
        }
      }
      await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
    }
  }
}

async function checkStatLayout(page) {
  await page.setViewportSize({ width: 320, height: 680 });
  const safari = page.context().browser().browserType() === webkit;
  const tab = process.platform === "darwin" && safari ? "Alt+Tab" : "Tab";
  for (const lang of ["en", "zh"]) {
    const article = await visit(page, "/components/stat?lang=" + lang);
    const lists = article.locator("[data-site-example-preview] dl");
    await expect(lists).toHaveCount(3);
    await article.locator("[data-site-density-controls] button:last-child").click();
    for (const size of ["100%", "200%"]) {
      await page.evaluate((size) => { document.documentElement.style.fontSize = size; }, size);
      const [revenue, vertical, actions] = await lists.all();
      if (size === "100%") {
        // A partial amount at a snap point can look like a separate reading.
        for (const [width, columns] of [[1366, 3], [530, 2], [320, 1]]) {
          await page.setViewportSize({ width, height: 680 });
          assert.ok(await revenue.evaluate((list, count) =>
            [...list.children].every((stat) =>
              Math.abs(stat.getBoundingClientRect().width * count - list.clientWidth) < 1
            ), columns), `Expected ${columns} complete metrics at ${width}px`);
        }
      }
      const forced = !safari && size === "200%";
      if (forced) await page.emulateMedia({ forcedColors: "active" });
      await expect(vertical).not.toHaveAttribute("tabindex");
      const fits = await vertical.evaluate((list) => document.documentElement.scrollWidth <= innerWidth &&
        list.scrollWidth === list.clientWidth);
      assert.ok(fits, `Vertical stats at ${size} in ${lang}`);
      const values = await lists.locator("dt + dd").evaluateAll((nodes) => nodes.filter((el) =>
        el.clientHeight > parseFloat(getComputedStyle(el).lineHeight) + 1 || el.scrollWidth > el.clientWidth
      ).map((el) => el.innerText));
      assert.deepEqual(values, [], "Keep each reading on one line");
      for (const list of [revenue, actions]) {
        await expect(list).toHaveAttribute("tabindex", "0");
        const bounded = await list.evaluate((el) => el.scrollWidth > el.clientWidth &&
          [...el.children].every((stat) => stat.offsetWidth <= el.clientWidth + 1));
        assert.ok(bounded, `One stat must fit the scroll area at ${size} in ${lang}`);
        await list.evaluate((el) => { el.scrollLeft = 0; });
        await list.focus();
        await expect(list).toBeFocused();
        for (const stat of (await list.locator(":scope > div").all()).slice(1)) {
          await page.keyboard.press("ArrowRight");
          // The next item can be fully visible before the native snap ends.
          await expect.poll(() => stat.evaluate((node) => {
            const group = node.parentElement;
            const item = node.getBoundingClientRect();
            const list = group.getBoundingClientRect();
            return node.nextElementSibling
              ? Math.abs(item.left - list.left - group.clientLeft)
              : Math.abs(item.right - list.right + group.clientLeft);
          })).toBeLessThan(1);
          await expect(list).toHaveCSS("outline-style", "solid");
          await expect(list).toHaveCSS("outline-width", "2px");
        }
      }
      // Tab can leave a partially visible button clipped. Check before
      // hitGrid scrolls it into view for the touch test.
      const buttons = await actions.getByRole("button").all();
      await actions.evaluate((el) => { el.scrollLeft = 0; });
      for (const button of buttons) {
        await page.keyboard.press(tab);
        await expect(button).toBeFocused();
        await expect(actions).toHaveCSS("outline-style", "none");
        if (forced) await expect(button).toHaveCSS("outline-style", "solid");
        await expect.poll(() => button.evaluate((el) => {
          const box = el.getBoundingClientRect();
          const list = el.closest("dl").getBoundingClientRect();
          return box.left >= list.left + 2 && box.right <= list.right - 2;
        })).toBe(true);
      }
      await page.keyboard.press("Shift+" + tab);
      await expect(buttons[1]).toBeFocused();
      await expect.poll(() => actions.evaluate((el) => el.scrollLeft)).toBe(0);
      await page.keyboard.press("Shift+" + tab);
      await page.keyboard.press("Shift+" + tab);
      await expect(actions).toBeFocused();
      await expect(actions).toHaveCSS("outline-style", "solid");
      for (const button of buttons) {
        assert.deepEqual((await button.evaluate(hitGrid)).misses, []);
      }
      await actions.getByRole("button").last().tap();
      await expect(actions.locator("dt + dd").last()).toHaveText(size === "100%" ? "$0" : "$860");
      if (forced) await page.emulateMedia({ forcedColors: "none" });
    }
    await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
  }
}

async function checkStatActions(page) {
  await page.setViewportSize(viewport);
  const article = await visit(page, "/components/stat?lang=en");
  const lists = article.locator("[data-site-example-preview] dl");
  const demo = lists.last();
  const values = demo.locator("dt + dd");
  const usage = demo.getByRole("button").nth(1);
  await demo.getByRole("button", { name: "Add $100" }).press("Enter");
  await expect(values).toHaveText(["$1340", "$860"]);
  await usage.press("Space");
  await expect(usage).toHaveAttribute("aria-expanded", "true");
  await expect(demo).toContainText("$60 used this month");
  await demo.getByRole("button", { name: "Withdraw" }).press("Enter");
  await expect(values).toHaveText(["$1340", "$0"]);
  await page.locator("[data-site-lang-toggle]").click();
  await expect(lists.locator("dt")).toHaveText([
    "营收", "订阅数", "流失率", "活跃节点", "构建耗时", "剩余错误预算", "算力余额", "模拟提现",
  ]);
  await expect(values).toHaveText(["$1340", "$0"]);
  await expect(demo).toContainText("本月已用 $60");
  await demo.getByRole("button", { name: "撤销" }).press("Space");
  await expect(values).toHaveText(["$1340", "$860"]);
  await usage.press("Enter");
  await expect(usage).toHaveAttribute("aria-expanded", "false");
  await expect(demo).not.toContainText("本月已用");
}

async function checkFieldLayout(page) {
  await page.setViewportSize({ width: 320, height: 680 });
  for (const slug of ["color-picker", "number-input"]) {
    for (const lang of ["en", "zh"]) {
      const article = await visit(page, "/components/" + slug + "?lang=" + lang);
      const preview = article.locator("[data-site-example-preview]");
      const color = slug === "color-picker";
      await article.locator("[data-site-density-controls] button").last().click();
      const input = preview.locator("input[type=text]").first();
      for (const size of ["100%", "200%"]) {
        await page.evaluate((size) => { document.documentElement.style.fontSize = size; }, size);
        const red = color && size === "200%";
        await preview.locator("button").nth(red ? 4 : 1).tap();
        const expected = color ? (red ? "#DC2626" : "#059669") : (size === "100%" ? "2" : "3");
        await expect(input).toHaveValue(expected);
        await checkTouchTargets(article, color ? 7 : 6, "button:enabled, input");
        // A clipped stepper can disappear without changing the document width.
        const fits = await preview.evaluate((root) => document.documentElement.scrollWidth <= innerWidth &&
          [root, ...root.querySelectorAll("button, input, [role=status], code")].every((el) => {
            const bounds = el.getBoundingClientRect();
            const parent = el.parentElement.getBoundingClientRect();
            return bounds.left >= parent.left - 1 && bounds.right <= parent.right + 1 &&
              el.scrollWidth <= el.clientWidth + 1 && el.scrollLeft === 0;
          }));
        assert.ok(fits, [slug, lang, size].join(" "));
        if (!color && lang === "zh") {
          const lines = await preview.locator("label").last().evaluate((label) => {
            const text = label.firstChild;
            const unit = document.createRange();
            unit.setStart(text, text.textContent.indexOf("（"));
            unit.setEnd(text, text.length);
            return unit.getClientRects().length;
          });
          assert.equal(lines, 1, "Keep the weight unit together");
        }
      }
      await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
    }
  }
}

async function checkColorEdits(page) {
  await page.setViewportSize(viewport);
  const article = await visit(page, "/components/color-picker?lang=en");
  const preview = article.locator("[data-site-example-preview]");
  await checkColorPickerFocus(preview);
  const group = preview.getByRole("group");
  const field = preview.locator("input[type=text]");
  const native = preview.locator("input[type=color]");
  const readings = preview.getByRole("status").locator("code");
  const toggle = page.locator("[data-site-lang-toggle]");
  await expect(group).toHaveAccessibleName("Preset colors");
  await expect(group.getByRole("button")).toHaveText(["Blue", "Green", "Purple", "Amber", "Red"]);
  await expect(field).toHaveAccessibleName("Accent hex color");
  await expect(native).toHaveAccessibleName("Pick accent color");
  await field.fill("#abc");
  await field.dispatchEvent("keydown", { key: "Enter", isComposing: true });
  await expect(field).toHaveValue("#abc");
  await expect(readings).toHaveText(["#AABBCC", "#2563EB"]);
  await field.press("Enter");
  await expect(field).toHaveValue("#AABBCC");
  await expect(readings).toHaveText(["#AABBCC", "#AABBCC"]);
  await field.fill("#xyz");
  await field.press("Enter");
  await toggle.click();
  await expect(field).toHaveAccessibleName("强调色十六进制值");
  await expect(native).toHaveAccessibleName("选择强调色");
  await expect(group).toHaveAccessibleName("预设颜色");
  await expect(group.getByRole("button")).toHaveText(["蓝色", "绿色", "紫色", "琥珀色", "红色"]);
  await expect(field).toHaveValue("#xyz");
  await expect(field).toHaveAttribute("aria-invalid", "true");
  await expect(readings).toHaveText(["#AABBCC", "#AABBCC"]);
  const purple = group.getByRole("button", { name: "紫色" });
  await purple.press("Space");
  await expect(purple).toHaveAttribute("aria-pressed", "true");
  await expect(field).toHaveAttribute("aria-invalid", "false");
  await expect(readings).toHaveText(["#7C3AED", "#7C3AED"]);
  await field.fill("#fff");
  await toggle.click();
  await expect(field).toHaveAccessibleName("Accent hex color");
  await expect(readings).toHaveText(["#FFFFFF", "#FFFFFF"]);
}

async function checkCartEdits(page) {
  await page.setViewportSize(viewport);
  const article = await visit(page, "/components/number-input?lang=en");
  const preview = article.locator("[data-site-example-preview]");
  await checkNumberInputFocus(preview);
  const fields = preview.getByRole("spinbutton");
  const [quantity, weight] = [fields.first(), fields.last()];
  const buttons = preview.getByRole("button");
  const toggle = page.locator("[data-site-lang-toggle]");
  for (const zh of [false, true]) {
    const names = zh ? ["减少数量", "增加数量", "减少单件重量", "增加单件重量"]
      : ["Decrease quantity", "Increase quantity", "Decrease weight", "Increase weight"];
    for (const [i, name] of names.entries()) await expect(buttons.nth(i)).toHaveAccessibleName(name);
    await expect(quantity).toHaveAccessibleName(zh ? "数量" : "Quantity");
    await expect(weight).toHaveAccessibleName(zh ? "单件重量（千克）" : "Weight (kg)");
    await preview.locator("label").first().click();
    await expect(quantity).toBeFocused();
    await quantity.fill("12");
    await expect(preview.getByRole("status")).toContainText(zh ? "整数" : "whole quantity");
    await quantity.press("Enter");
    await expect(quantity).toHaveValue("10");
    await quantity.press("ArrowDown");
    await expect(quantity).toHaveValue("9");
    await quantity.press("End");
    await quantity.press("ArrowUp");
    await expect(quantity).toHaveValue("10");
    await expect(buttons.nth(1)).toBeDisabled();
    await quantity.press("Home");
    await quantity.press("ArrowDown");
    await expect(quantity).toHaveValue("1");
    await expect(buttons.first()).toBeDisabled();
    await quantity.press("ArrowUp");
    await weight.fill("-1");
    await expect(preview.getByRole("status")).toContainText(zh ? "请检查" : "Check");
    await weight.press("Enter");
    await expect(weight).toHaveValue("0");
    await expect(buttons.nth(2)).toBeDisabled();
    await weight.fill("0.2");
    await weight.dispatchEvent("keydown", { key: "ArrowUp", isComposing: true });
    await expect(weight).toHaveValue("0.2");
    await weight.press("ArrowUp");
    await expect(weight).toHaveValue("0.3");
    await expect(weight).toHaveAttribute("aria-valuenow", "0.3");
    await weight.fill("-");
    await toggle.click();
    await expect(weight).toHaveValue("0.3");
    await expect(quantity).toHaveValue("2");
    await expect(preview.getByRole("status")).toContainText(zh ? "0.6 kg" : "0.6 千克");
  }
}

async function checkChartLayout(page) {
  await page.setViewportSize({ width: 320, height: 680 });
  for (const lang of ["en", "zh"]) {
    const article = await visit(page, "/components/chart?lang=" + lang);
    const previews = article.locator("[data-site-example-preview]");
    await expect(previews.getByRole("table")).toHaveCount(3);
    await checkTouchTargets(article, 6, "button");
    for (const size of ["100%", "200%"]) {
      const fits = await previews.evaluateAll((nodes, size) => {
        document.documentElement.style.fontSize = size;
        return nodes.map((node) => {
          const svg = node.querySelector("svg").getBoundingClientRect();
          const total = node.querySelector("[data-chart-total]");
          if (total) {
            const text = document.createRange();
            text.selectNodeContents(total);
            const { left, right, top, bottom } = text.getBoundingClientRect();
            const dx = Math.max(right - svg.left, svg.right - left) - svg.width / 2;
            const dy = Math.max(bottom - svg.top, svg.bottom - top) - svg.height / 2;
            if (size === "100%" ? Math.hypot(dx, dy) > svg.width * 0.3 : top < svg.bottom) return false;
          }
          const tip = node.querySelector('[data-visible="true"]');
          if (tip && tip.getBoundingClientRect().top < svg.bottom - 1) return false;
          return svg.width > 0 && node.scrollWidth <= node.clientWidth &&
            [...node.querySelectorAll("td, th, button, [role=status] span")].every((cell) => {
              const range = document.createRange();
              range.selectNodeContents(cell);
              return (cell.tagName === "TH" || range.getClientRects().length === 1) &&
                cell.scrollWidth <= cell.clientWidth + 1 && cell.clientWidth > 0;
            });
        });
      }, size);
      assert.deepEqual(fits, [true, true, true], "Revenue, traffic and sessions " + [lang, size]);
      if (size === "200%") {
        // Longer names can wrap. Keep the short months and values intact.
        const intact = await previews.locator("table").evaluateAll((tables) => tables.every((table) => {
          table.style.letterSpacing = "0.12em";
          const fits = table.scrollWidth <= table.closest("[data-site-example-preview]").clientWidth &&
            [...table.querySelectorAll("td")].every((cell) => {
              const text = document.createRange();
              text.selectNodeContents(cell);
              return text.getClientRects().length === 1;
            });
          table.style.letterSpacing = "";
          return fits;
        }));
        assert.ok(intact, "Keep numbers intact with extra letter spacing");
      }
      assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
      const month = previews.getByRole("button").nth(size === "100%" ? 0 : 4);
      await month.tap();
      await expect(month).toHaveAttribute("aria-pressed", "true");
    }
    await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
  }
}

async function checkChartLanguage(page) {
  await page.setViewportSize(viewport);
  const article = await visit(page, "/components/chart?lang=en");
  const previews = article.locator("[data-site-example-preview]");
  const tables = previews.getByRole("table");
  const buttons = previews.getByRole("button");
  const pressed = buttons.and(page.locator('[aria-pressed="true"]'));
  const tip = previews.getByRole("status");
  const toggle = page.locator("[data-site-lang-toggle]");
  for (const zh of [false, true]) {
    const months = zh ? ["1月", "2月", "3月", "4月", "5月"] : ["Jan", "Feb", "Mar", "Apr", "May"];
    const labels = zh ? ["月收入", "访问来源", "每月会话数"] : ["Revenue", "Traffic sources", "Monthly sessions"];
    const images = previews.getByRole("img");
    for (const [index, label] of labels.entries()) {
      await expect(images.nth(index)).toHaveAccessibleName(new RegExp("^" + label + " .+"));
    }
    const amount = (n) => zh ? n / 10 + "万" : n + "k";
    await expect(tables.first().locator("td:first-of-type")).toHaveText(months);
    await expect(tables.first().locator("td:last-of-type")).toHaveText([12, 18, 15, 24, 22].map(amount));
    await expect(previews.locator("[data-chart-total]")).toContainText("10200");
    await expect(tables.nth(1).locator("th")).toHaveText(zh
      ? ["直接", "搜索", "社交", "邮件", "其他"] : ["Direct", "Search", "Social", "Email", "Other"]);
    await expect(tables.nth(1).locator("td:last-of-type")).toHaveText(["4200", "3100", "1600", "900", "400"]);
    await expect(pressed).toHaveText(zh ? "5月" : "Apr");
    await expect(tables.last().locator("tr")).toHaveCount(10);
    for (const [i, month] of months.entries()) {
      const button = buttons.nth(i);
      await button.press(i % 2 ? "Space" : "Enter");
      await expect(button).toBeFocused();
      await expect(pressed).toHaveText(month);
      await expect(tip).toContainText(month);
      const series = zh ? ["桌面端", "移动端"] : ["Desktop", "Mobile"];
      const values = [[18, 26, 21, 32, 29][i], [11, 15, 19, 24, 22][i]];
      for (const [j, name] of series.entries()) {
        const row = tables.last().locator("tr").nth(2 * i + j);
        await expect(row.locator("th,td")).toHaveText([name, month, amount(values[j])]);
        await expect(tip).toContainText(name + " " + amount(values[j]));
      }
      const bounds = await tip.boundingBox();
      const plot = await images.last().boundingBox();
      assert.ok(bounds.y >= plot.y + plot.height - 1, "Keep selected values clear of the bars");
    }
    await toggle.click();
  }
  await expect(pressed).toHaveText("May");
  await buttons.last().press("Space");
  await expect(pressed).toHaveCount(0);
  await expect(tip).toHaveText("");
  await expect(tables.last().locator("tr")).toHaveCount(10);
}

async function checkStepsLayout(page) {
  await page.setViewportSize({ width: 320, height: 568 });
  for (const lang of ["en", "zh"]) {
    const article = await visit(page, "/components/steps?lang=" + lang);
    const previews = article.locator("[data-site-example-preview]");
    await expect(previews.locator("ol")).toHaveCount(4);
    await checkTouchTargets(article, 3, "ol button");
    for (const size of ["100%", "200%"]) {
      await page.evaluate((size) => { document.documentElement.style.fontSize = size; }, size);
      for (const dir of ["ltr", "rtl"]) {
        const fits = await previews.evaluateAll((nodes, dir) => nodes.map((node) => {
          node.dir = dir;
          const lists = [...node.querySelectorAll("ol")];
          return node.scrollWidth <= node.clientWidth && lists.every((list) => {
            const vertical = list.dataset.orientation === "vertical";
            const steps = [...list.children];
            const circles = steps.map((step) => step.querySelector('[aria-hidden] span').getBoundingClientRect());
            return list.scrollWidth <= list.clientWidth && steps.every((step, i) => {
              const dot = circles[i];
              const prev = circles[i - 1];
              const button = step.querySelector("button");
              if (button) {
                const text = document.createRange();
                text.selectNodeContents(button);
                if (text.getBoundingClientRect().height > parseFloat(getComputedStyle(button).lineHeight)) return false;
              }
              if (step.scrollWidth > step.clientWidth || !dot.width || dot.width !== dot.height) return false;
              if (vertical) {
                const text = step.lastElementChild.getBoundingClientRect();
                return (!prev || prev.bottom < dot.top) && (dir === "rtl" ? text.right < dot.left : text.left > dot.right);
              }
              return !prev || (dir === "rtl" ? dot.right < prev.left : prev.right < dot.left);
            });
          });
        }), dir);
        assert.deepEqual(fits, [true, true, true], "Checkout, milestones and onboarding " + [lang, size, dir]);
        assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
      }
    }
    await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
  }
}

async function checkSkeletonLayout(page) {
  await page.setViewportSize({ width: 320, height: 568 });
  const article = await visit(page, "/components/skeleton?lang=en");
  const previews = article.locator("[data-site-example-preview]");
  const shapes = previews.locator('[aria-hidden="true"]');
  await expect(shapes).toHaveCount(35);
  for (const size of ["100%", "200%"]) {
    await page.evaluate((size) => { document.documentElement.style.fontSize = size; }, size);
    for (const dir of ["ltr", "rtl"]) {
      await previews.evaluateAll((nodes, dir) => nodes.forEach((node) => { node.dir = dir; }), dir);
      const fits = await previews.evaluateAll((nodes) => nodes.map((node) => {
        const box = node.getBoundingClientRect();
        const bars = [...node.querySelectorAll('[aria-hidden="true"]')].map((el) => el.getBoundingClientRect());
        return bars.every((bar, i) => bar.width > 0 && bar.height > 0 &&
          bar.left >= box.left && bar.right <= box.right &&
          bars.slice(i + 1).every((other) => bar.right <= other.left || other.right <= bar.left ||
            bar.bottom <= other.top || other.bottom <= bar.top));
      }));
      assert.deepEqual(fits, [true, true, true], `Skeleton profile, feed and table at ${size} ${dir}`);
      assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
    }
  }
  await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
  const animations = () => shapes.evaluateAll((nodes) =>
    [...new Set(nodes.map((node) => getComputedStyle(node).animationName))]);
  await page.emulateMedia({ reducedMotion: "no-preference" });
  assert.deepEqual(await animations(), ["pulse"]);
  await page.emulateMedia({ reducedMotion: "reduce" });
  assert.deepEqual(await animations(), ["none"]);
  await page.emulateMedia({ reducedMotion: "no-preference" });
  await article.evaluate((node) => { node.dataset.dxuiMotion = "off"; });
  assert.deepEqual(await animations(), ["none"]);
  const [surface, pulse] = await shapes.first().evaluate((bar) => {
    const context = document.createElement("canvas").getContext("2d");
    bar.parentElement.style.backgroundColor = "var(--muted)";
    context.fillStyle = getComputedStyle(bar.parentElement).backgroundColor;
    bar.parentElement.style.backgroundColor = "";
    context.fillRect(0, 0, 2, 1);
    // Sample the faintest point of the pulse without waiting for a frame.
    context.globalAlpha = 0.5;
    context.fillStyle = getComputedStyle(bar).backgroundColor;
    context.fillRect(1, 0, 1, 1);
    const pixels = context.getImageData(0, 0, 2, 1).data;
    return [pixels.slice(0, 3), pixels.slice(4, 7)];
  });
  assert.notDeepEqual(pulse, surface, "Skeleton must remain visible on muted backgrounds");
  await page.emulateMedia({ reducedMotion: null });
}

async function checkTreeTargets(page) {
  await page.setViewportSize({ width: 320, height: 568 });
  const article = await visit(page, "/components/tree?lang=en");
  const tree = article.getByRole("tree");
  const main = tree.locator('[aria-selected="true"] > [data-dxui-tree-row]');
  await expect(main).toHaveCSS("height", "32px");
  await checkTouchTargets(article, 5, "[data-dxui-tree-row]:visible");
  await checkTouchTargets(article, 3, "[data-dxui-tree-chevron]:visible");
  // Chrome can redirect taps on an open branch to its first child.
  const src = tree.getByRole("treeitem").first();
  const arrow = src.locator(":scope > div > [data-dxui-tree-chevron]");
  const corner = await arrow.evaluate(hitGrid);
  await page.touchscreen.tap(...corner.points[2]);
  await expect(src).toHaveAttribute("aria-expanded", "false");
  await arrow.tap();
  await expect(src).toHaveAttribute("aria-expanded", "true");
  const folder = tree.locator('[aria-level="2"][aria-expanded]');
  const chevron = folder.locator("[data-dxui-tree-chevron]");
  const { points } = await chevron.evaluate(hitGrid);
  await page.touchscreen.tap(...points[8]);
  await expect(folder).toHaveAttribute("aria-expanded", "true");
  await expect(main).toHaveText("main.rs");
  const file = folder.getByRole("treeitem").first();
  const row = file.locator("[data-dxui-tree-row]");
  await row.evaluate((node) => { node.lastChild.textContent = "x".repeat(80); });
  await expect(row).toHaveText("x".repeat(80));
  assert.ok(await row.evaluate((node) => node.scrollWidth <= node.clientWidth));
  const hit = await row.evaluate(hitGrid);
  await page.touchscreen.tap(...hit.points[1]);
  await expect(file).toHaveAttribute("aria-selected", "true");
  // Reserve space for text as well as the arrow at large font sizes.
  await tree.evaluate((node) => {
    document.documentElement.style.fontSize = "200%";
    node.style.width = "206px";
  });
  await expect(chevron).toHaveCSS("width", "44px");
  assert.ok(await row.evaluate((node) =>
    parseFloat(getComputedStyle(node).paddingInlineStart) >
    parseFloat(getComputedStyle(node.closest('[role="group"]').previousElementSibling).paddingInlineStart)));
  await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
}

async function checkRatingTargets(page) {
  await page.setViewportSize({ width: 320, height: 568 });
  const article = await visit(page, "/components/rating?lang=en");
  const preview = article.locator("[data-site-example-preview]");
  await checkTouchTargets(article, 15, "input[type=radio]");
  const service = preview.getByRole("radiogroup").last();
  const five = service.getByRole("radio", { name: "5 of 10", exact: true });
  const six = service.getByRole("radio", { name: "6 of 10", exact: true });
  await expect(five).toHaveCSS("width", "44px");
  await expect(five).toHaveCSS("mask-size", /^24px(?: auto)?$/);
  // Chrome can redirect the actual tap even if elementFromPoint sees the right label.
  const { points } = await five.evaluate(hitGrid);
  await page.touchscreen.tap(...points[8]);
  await expect(five).toBeChecked();
  await five.press("ArrowDown");
  await expect(six).toBeFocused();
  await expect(six).toBeChecked();
  await expect(service.locator('[data-filled="true"]')).toHaveCount(6);
  const target = service.locator("label").nth(5);
  await checkRatingStars(preview);
  await six.press("ArrowUp");
  await expect(five).toBeFocused();
  await expect(target).toHaveCSS("outline-style", "none");
  await expect(service.locator("label").nth(4)).toHaveCSS("outline-style", "solid");
  await five.blur();
  await expect(service.locator("label").nth(4)).toHaveCSS("outline-style", "none");
  await expect(preview.getByRole("radio", { name: "4 of 5" })).toBeChecked();
  await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
  await checkTouchTargets(article, 15, "input[type=radio]");
  assert.ok(await preview.evaluate((node) => node.scrollWidth <= node.clientWidth &&
    document.documentElement.scrollWidth <= innerWidth), "Rating must fit at double text size");
  await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
}

async function checkBreadcrumbWrapping(page) {
  await page.setViewportSize({ width: 320, height: 480 });
  const article = await visit(page, "/components/breadcrumb?lang=en");
  const trail = article.locator('[data-example-module="breadcrumb_basic"] [data-site-example-preview] ol');
  // Pastel's 12 px corners cut into the short links' 44 px targets.
  const theme = page.locator("#site-theme");
  const previous = await theme.inputValue();
  await theme.selectOption("pastel");
  await checkTouchTargets(article, 6, "a");
  const first = trail.locator("a").first();
  const tab = process.platform === "darwin" && page.context().browser().browserType() === webkit
    ? "Alt+Tab" : "Tab";
  await first.press(tab);
  const second = trail.locator("a").nth(1);
  await expect(second).toBeFocused();
  await expect(second).toHaveCSS("transition-property", "none");
  await expect(second).toHaveCSS("outline-width", "2px");
  await theme.selectOption(previous);
  for (const selector of ["a", '[aria-current="page"]']) {
    const fits = await trail.evaluate((list, selector) => {
      const label = list.querySelector(selector);
      const original = label.textContent;
      label.textContent = "x".repeat(80);
      const fits = list.scrollWidth <= list.clientWidth &&
        document.documentElement.scrollWidth <= innerWidth && label.scrollWidth <= label.clientWidth;
      label.textContent = original;
      return fits;
    }, selector);
    assert.ok(fits, `Long breadcrumb label overflows at 320 px (${selector})`);
  }
}

async function checkTooltipPanel(page) {
  await page.setViewportSize({ width: 1366, height: 820 });
  const article = await visit(page, "/components/tooltip?lang=en");
  const sides = article.locator('[data-example-module="tooltip_sides"] [data-site-example-preview]');
  await page.mouse.move(1, 1);
  const buttons = sides.locator("button");
  await expect(buttons).toHaveCount(4);
  // After Escape the trigger retains focus, masking touch-generated focus.
  // The first tap must start with the button unfocused.
  const top = buttons.first();
  await expect(top).not.toBeFocused();
  await top.tap();
  await expect(top).toHaveAttribute("aria-pressed", "false");
  await page.waitForTimeout(200);
  await expect(sides.getByRole("tooltip")).toBeHidden();
  await page.mouse.move(1, 1);
  for (const [index, side] of [[1, "right"], [3, "left"]]) {
    const trigger = buttons.nth(index);
    await trigger.evaluate((el) => el.scrollIntoView({ block: "center" }));
    await trigger.focus();
    await expect(sides.getByRole("tooltip")).toHaveAttribute("data-side", side);
    await trigger.press("Escape");
    await expect(sides.getByRole("tooltip")).toBeHidden();
  }
  await page.setViewportSize({ width: 320, height: 380 });
  await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
  for (const preview of await article.locator("[data-site-example-preview]").all()) {
    assert.ok(await preview.evaluate((el) => el.scrollWidth <= el.clientWidth), "Tooltip preview must fit at 200% text");
  }
  for (const trigger of await buttons.all()) {
    await trigger.evaluate((el) => el.scrollIntoView({ block: "center" }));
    await trigger.focus();
    const tip = sides.getByRole("tooltip");
    await expect(tip).toHaveCSS("position", "fixed");
    await expect(trigger).toHaveAttribute("aria-describedby", await tip.getAttribute("id"));
    const separated = () => tip.evaluate((el) => {
      const r = el.getBoundingClientRect();
      const b = el.parentElement.querySelector("button").getBoundingClientRect();
      const gap = { top: b.top - r.bottom, bottom: r.top - b.bottom, left: b.left - r.right, right: r.left - b.right };
      return gap[el.dataset.side] >= 3 && r.left >= 7 && r.right <= innerWidth - 7 &&
        r.top >= 7 && r.bottom <= innerHeight - 7 && el.scrollWidth <= el.clientWidth;
    });
    await expect.poll(separated).toBe(true);
    await tip.evaluate((el) => { el.textContent = "Dioxus".repeat(40); });
    await expect(tip).toHaveAttribute("data-side", /^(top|bottom)$/);
    await expect.poll(separated).toBe(true);
    await trigger.evaluate((el) => el.addEventListener("keydown", (e) => e.preventDefault(), { once: true }));
    await page.keyboard.press("Escape");
    await trigger.dispatchEvent("keydown", { key: "Escape", isComposing: true });
    await page.waitForTimeout(100);
    await expect(tip).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(tip).toBeHidden();
    await expect(trigger).toBeFocused();
    await expect(trigger).not.toHaveAttribute("aria-describedby", /./);
  }
  await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
  await buttons.first().evaluate((el) => { el.focus(); el.blur(); });
  await page.waitForTimeout(100);
  await expect(sides.getByRole("tooltip")).toBeHidden();
  // Chrome gives overflowing text its own tab stop. WebKit skips it.
  const right = buttons.nth(1);
  await right.evaluate((el) => el.scrollIntoView({ block: "center" }));
  await right.focus();
  const scroller = sides.getByRole("tooltip");
  await expect(scroller).toHaveCSS("position", "fixed");
  await scroller.evaluate((el) => { el.textContent = "Dioxus".repeat(200); });
  await expect.poll(() => scroller.evaluate((el) => el.scrollHeight > el.clientHeight)).toBe(true);
  const macWebKit = process.platform === "darwin" && page.context().browser().browserType() === webkit;
  await page.keyboard.press(macWebKit ? "Alt+Tab" : "Tab");
  const destination = await sides.locator(":focus").getAttribute("role") === "tooltip" ? right : buttons.nth(2);
  await expect(sides.getByRole("tooltip")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(scroller).toBeHidden();
  await expect(destination).toBeFocused();
  await page.waitForTimeout(200);
  await expect(scroller).toBeHidden();
}

async function checkHoverCardPanel(page) {
  await page.setViewportSize({ width: 320, height: 380 });
  const article = await visit(page, "/components/hover-card?lang=en");
  const preview = article.locator("[data-site-example-preview]");
  const trigger = preview.locator("[data-dxui-hover-trigger]");
  const panel = preview.locator("[data-dxui-hover-content]");
  await page.mouse.move(1, 1);
  await trigger.evaluate((el) => el.scrollIntoView({ block: "center" }));
  await trigger.focus();
  await expect(panel).toHaveCSS("position", "fixed");
  const fits = () => preview.evaluate((el) => {
    const card = el.querySelector("[data-dxui-hover-content]");
    const link = el.querySelector("[data-dxui-hover-trigger]").getBoundingClientRect();
    const r = card.getBoundingClientRect();
    return r.left >= 7 && r.right <= innerWidth - 7 && r.top >= 7 &&
      r.bottom <= innerHeight - 7 && card.scrollWidth <= card.clientWidth &&
      (r.top >= link.bottom + 3 || r.bottom <= link.top - 3);
  });
  await expect.poll(fits).toBe(true);
  const safari = page.context().browser().browserType() === webkit;
  const tab = safari && process.platform === "darwin" ? "Alt+Tab" : "Tab";
  await page.keyboard.press(tab);
  await expect(preview.locator("summary")).toBeFocused();
  await expect(panel).toBeHidden();
  // Chromium adds a native Tab stop only when the preview scrolls.
  if (!safari) {
    await page.setViewportSize({ width: 320, height: 320 });
    await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
    await trigger.evaluate((el) => el.scrollIntoView({ block: "center", behavior: "instant" }));
    await trigger.focus();
    await expect(panel).toHaveCSS("position", "fixed");
    await expect.poll(() => panel.evaluate((el) => el.scrollHeight > el.clientHeight)).toBe(true);
    await page.keyboard.press(tab);
    await expect(panel).toBeFocused();
    for (const colorScheme of ["dark", "light"]) {
      await page.emulateMedia({ forcedColors: "active", colorScheme });
      await expect(panel).toHaveCSS("outline-style", "solid");
      await expect(panel).toHaveCSS("outline-width", "2px");
    }
    await page.keyboard.press("End");
    await expect.poll(() => panel.evaluate((el) =>
      el.scrollTop > 0 && el.scrollTop + el.clientHeight >= el.scrollHeight - 1)).toBe(true);
    await page.keyboard.press("Escape");
    await expect(panel).toBeHidden();
    await expect(trigger).toBeFocused();
    await page.emulateMedia({ forcedColors: "none", colorScheme: "light" });
    await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
    await page.setViewportSize({ width: 320, height: 380 });
    await trigger.evaluate((el) => el.blur());
  }
  await trigger.focus();
  await expect(panel).toBeVisible();
  await trigger.hover();
  await page.mouse.move(1, 1);
  await page.waitForTimeout(400);
  await expect(trigger).toBeFocused();
  await expect(panel).toBeVisible();
  // Restoring the same link in one turn must not leave a stale close request.
  await trigger.evaluate((el) => { el.blur(); el.focus(); });
  await page.waitForTimeout(100);
  await expect(panel).toBeVisible();
  await trigger.evaluate((el) => el.addEventListener("keydown", (e) => e.preventDefault(), { once: true }));
  await page.keyboard.press("Escape");
  await trigger.dispatchEvent("keydown", { key: "Escape", isComposing: true });
  await trigger.dispatchEvent("keydown", { key: "Escape", keyCode: 229 });
  await preview.evaluate((el) => {
    el.dir = "rtl";
    document.documentElement.style.fontSize = "200%";
    el.querySelector("[data-dxui-hover-trigger]").scrollIntoView({ block: "center" });
  });
  await panel.locator("p").first().evaluate((el) => { el.textContent = "Dioxus".repeat(40); });
  await expect.poll(fits).toBe(true);
  await expect(panel).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(panel).toBeHidden();
  await expect(trigger).toBeFocused();
  await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
}

async function checkPopoverPanel(page) {
  await page.setViewportSize({ width: 320, height: 380 });
  const article = await visit(page, "/components/popover?lang=en");
  await checkTouchTargets(article, 2, "button[aria-haspopup=dialog]");
  const previews = article.locator("[data-site-example-preview]");
  const macWebKit = process.platform === "darwin" && page.context().browser().browserType() === webkit;
  for (const preview of await previews.all()) {
    const trigger = preview.locator("button[aria-haspopup=dialog]");
    const panel = preview.locator("[role=dialog]");
    const input = panel.locator("input").first();
    await trigger.evaluate((el) => el.scrollIntoView({ block: "center" }));
    await trigger.press("Enter");
    await expect(panel).toHaveCSS("position", "fixed");
    await expect(trigger).toBeFocused();
    await page.keyboard.press(macWebKit ? "Alt+Tab" : "Tab");
    await expect(input).toBeFocused();
    await input.evaluate((el) => el.addEventListener("keydown", (e) => e.preventDefault(), { once: true }));
    await page.keyboard.press("Escape");
    for (const guard of [{ isComposing: true }, { keyCode: 229 }]) {
      await input.dispatchEvent("keydown", { key: "Escape", ...guard });
    }
    await page.keyboard.press(macWebKit ? "Alt+Shift+Tab" : "Shift+Tab");
    await expect(trigger).toBeFocused();
    await expect(panel).toBeVisible();
    await page.keyboard.press(macWebKit ? "Alt+Tab" : "Tab");
    await expect(input).toBeFocused();
    for (const box of await panel.getByRole("checkbox").all()) {
      assert.deepEqual((await box.evaluate(hitGrid)).misses, [], "Each filter needs its own Touch target");
    }
    await page.keyboard.press("Escape");
    await expect(panel).toBeHidden();
    await expect(trigger).toBeFocused();

    await preview.evaluate((el) => { el.dir = "rtl"; });
    await trigger.press("Enter");
    await expect(panel).toHaveCSS("position", "fixed");
    await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
    await expect.poll(() => panel.evaluate((el) => {
      const r = el.getBoundingClientRect();
      return r.left >= 7 && r.right <= innerWidth - 7 && r.top >= 7 &&
        r.bottom <= innerHeight - 7 && el.scrollWidth <= el.clientWidth;
    })).toBe(true);
    const last = panel.locator("input,button").last();
    await last.focus();
    await expect(last).toBeInViewport({ ratio: 0.99 });
    const outside = article.locator("[data-site-density-controls] button").first();
    await outside.focus();
    await expect(panel).toBeHidden();
    await expect(outside).toBeFocused();
    await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
  }
}

async function checkPopoverPointer(page) {
  await page.setViewportSize({ width: 390, height: 700 });
  const article = await visit(page, "/components/popover?lang=en");
  const filter = article.locator('[data-example-module="popover_filter"] [data-site-example-preview]');
  const trigger = filter.locator("[aria-haspopup=dialog]");
  const panel = filter.locator("[role=dialog]");
  const paused = panel.getByLabel("Paused");
  const reset = panel.getByRole("button", { name: "Reset" });
  const apply = panel.getByRole("button", { name: "Apply" });
  await trigger.evaluate((el) => el.scrollIntoView({ block: "center" }));
  await trigger.click();
  await expect(panel).toHaveCSS("position", "fixed");
  await paused.press("Space");
  await expect(paused).toBeChecked();
  await reset.click();
  await expect(panel).toBeVisible();
  await expect(panel.getByRole("checkbox", { checked: true })).toHaveCount(0);
  await page.keyboard.press("Escape");
  await expect(trigger).toBeFocused();
  await trigger.click();
  await expect(panel).toHaveCSS("position", "fixed");
  await paused.press("Space");
  if (page.context().browser().browserType() === webkit) await apply.tap();
  else await apply.click();
  await expect(filter.getByRole("listitem")).toHaveCount(3);
  await expect(trigger).toBeFocused();
  await trigger.press("Enter");
  await expect(panel).toHaveCSS("position", "fixed");
  await paused.focus();
  await filter.evaluate((el) => el.closest('[role="tabpanel"]').focus());
  await expect(panel).toBeHidden();
  await expect(trigger).not.toBeFocused();
  await trigger.press("Enter");
  await expect(panel).toHaveCSS("position", "fixed");
  await paused.focus();
  await page.mouse.click(2, 300);
  await expect(panel).toBeHidden();
  await expect(trigger).not.toBeFocused();
}

async function checkContextMenuReposition(page) {
  await page.setViewportSize(viewport);
  const article = await visit(page, "/components/context-menu?lang=en");
  const file = article.locator("[data-site-example-preview]").first();
  const area = file.locator("[data-dxui-context-trigger]");
  const menu = file.getByRole("menu");
  const button = file.getByRole("button");
  await area.evaluate((el) => el.scrollIntoView({ block: "center" }));
  // Dispatch the second press before placement, without a browser round trip.
  await button.evaluate(async (el) => {
    el.focus();
    el.click();
    await new Promise(requestAnimationFrame);
    const menu = el.closest("[data-site-example-preview]").querySelector('[role="menu"]');
    if (menu.hidden || menu.style.position) throw new Error("Missed the opening frame");
    el.parentElement.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true, pointerType: "mouse" }));
  });
  await expect(button).toHaveAttribute("aria-expanded", "false");
  await expect(button).toBeFocused();
  await button.click();
  await expect(menu).toHaveCSS("position", "fixed");
  await expect(menu).toHaveCSS("--dxui-available-height", /^\d+px$/);
  const hidden = await menu.evaluateHandle((el) => {
    const changes = [];
    const observer = new MutationObserver((records) => changes.push(...records));
    observer.observe(el, { attributes: true, attributeFilter: ["hidden"] });
    return { changes, observer };
  });
  const box = await area.boundingBox();
  for (const x of [90, 15]) {
    await area.click({ button: "right", position: { x, y: 15 } });
    await expect.poll(async () => {
      const panel = await menu.boundingBox();
      return panel ? Math.max(Math.abs(panel.x - box.x - x), Math.abs(panel.y - box.y - 15)) : Infinity;
    }).toBeLessThanOrEqual(1);
    await expect(menu).toHaveCSS("--dxui-available-height", "");
    await expect(menu.getByRole("menuitem").first()).toBeFocused();
  }
  assert.equal(await hidden.evaluate(({ changes, observer }) => {
    observer.disconnect();
    return changes.length;
  }), 0, "A repeated context click must move the existing menu");
  await area.click({ position: { x: 6, y: 6 } });
  await expect(menu).toBeHidden();
}

async function checkContextMenuPanel(page) {
  await page.setViewportSize({ width: 320, height: 640 });
  const article = await visit(page, "/components/context-menu?lang=en");
  await checkTouchTargets(article, 2, "button[aria-haspopup=menu]");
  const previews = article.locator("[data-site-example-preview]");
  await expect(previews).toHaveCount(2);
  for (const preview of await previews.all()) {
    const button = preview.getByRole("button");
    const { points } = await button.evaluate(hitGrid);
    const menu = preview.locator('[role="menu"]').first();
    // Exercise touch dismissal in WebKit and mouse dismissal in Chromium.
    const [x, y] = points[5];
    const press = page.context().browser().browserType() === webkit
      ? () => page.touchscreen.tap(x, y) : () => page.mouse.click(x, y);
    await press();
    await expect(menu).toHaveCSS("position", "fixed");
    await press();
    await expect(menu).toBeHidden();
    await expect(button).toBeFocused();
  }
  await expect(previews.first().getByRole("status")).not.toContainText("copy");
  await page.setViewportSize({ width: 320, height: 380 });
  const bounded = async (panel) => {
    await expect(panel).toHaveCSS("position", "fixed");
    await expect.poll(() => panel.evaluate((el) => {
      const r = el.getBoundingClientRect();
      return r.left >= 7 && r.right <= innerWidth - 7 && r.top >= 7 &&
        r.bottom <= innerHeight - 7 && el.scrollWidth <= el.clientWidth;
    })).toBe(true);
  };
  await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
  const macWebKit = process.platform === "darwin" && page.context().browser().browserType() === webkit;
  for (const preview of await previews.all()) {
    await preview.evaluate((el) => { el.dir = "rtl"; });
    const trigger = preview.getByRole("button");
    const menu = preview.locator('[role="menu"]').first();
    await preview.evaluate((el) => el.closest('[role="tabpanel"]').focus());
    await page.keyboard.press(macWebKit ? "Alt+Tab" : "Tab");
    await expect(trigger).toBeFocused();
    await trigger.evaluate((el) => el.scrollIntoView({ block: "center" }));
    const scroll = await page.evaluate(() => scrollY);
    await trigger.click();
    await bounded(menu);
    await checkMenuButtonGap(trigger, menu);
    assert.equal(await page.evaluate(() => scrollY), scroll);
    await page.keyboard.press("Escape");
    await expect(trigger).toBeFocused();
    const intact = await preview.evaluate((el) => {
      const range = document.createRange();
      for (const label of el.querySelectorAll("p")) {
        const text = label.firstChild;
        if (!text || text.nodeType !== Node.TEXT_NODE) continue;
        for (const match of text.data.matchAll(/[a-zA-Z]+|\d+%/g)) {
          range.setStart(text, match.index);
          range.setEnd(text, match.index + match[0].length);
          if (range.getClientRects().length > 1) return false;
        }
      }
      return true;
    });
    assert.ok(intact, "Keep words and zoom percentages intact at 200%");
    for (const guard of [{ isComposing: true }, { keyCode: 229 }, { ctrlKey: true }]) {
      const untouched = await trigger.evaluate((el, guard) => el.dispatchEvent(
        new KeyboardEvent("keydown", { key: "F10", shiftKey: true, bubbles: true, cancelable: true, ...guard }),
      ), guard);
      assert.ok(untouched, `Context Menu consumed guarded Shift+F10 ${JSON.stringify(guard)}`);
      await expect(menu).toBeHidden();
    }
    await trigger.press("Shift+F10");
    await bounded(menu);
    const markFits = await menu.locator("[aria-checked]").first().evaluate((el) => {
      const mark = getComputedStyle(el, "::before");
      return parseFloat(getComputedStyle(el).paddingInlineStart) >=
        parseFloat(mark.insetInlineStart) + parseFloat(mark.width);
    });
    assert.ok(markFits, "Context Menu mark clears its RTL label");
    const sub = menu.locator("[data-dxui-submenu]");
    if (await sub.count()) {
      const opener = menu.locator('[aria-haspopup="menu"]');
      await sub.locator("[role=menuitem]").first().evaluate((el) => { el.textContent = "longfilename1234567890.svg"; });
      await expect(opener).toBeFocused();
      await page.keyboard.press("ArrowLeft");
      await bounded(sub);
      await expect(sub.getByRole("menuitem").first()).toBeFocused();
      await page.keyboard.press("Escape");
      await expect(opener).toBeFocused();
    }
    await page.keyboard.press("Escape");
    await expect(menu).toBeHidden();
    await expect(trigger).toBeFocused();
  }
}

async function checkMenubarScroll(page) {
  await page.setViewportSize({ width: 390, height: 700 });
  const article = await visit(page, "/components/menubar?lang=en");
  const workspace = article.getByRole("menubar", { name: "Workspace" });
  const item = (name) => workspace.getByRole("menuitem", { name, exact: true });
  const project = item("Project");
  const open = item("Open");
  const show = async () => {
    await project.evaluate((el) => el.scrollIntoView({ block: "center", behavior: "instant" }));
    await project.press("ArrowDown");
    await expect(open).toBeFocused();
  };
  await page.mouse.move(2, 2);
  for (const name of ["Reset", "Layout"]) {
    await show();
    const target = item(name);
    const box = await target.boundingBox();
    await page.keyboard.press("Escape");
    await expect(project).toBeFocused();
    await page.evaluate(() => window.scrollTo({ top: 0, behavior: "instant" }));
    await page.mouse.move(box.x + box.width / 2 - 5, box.y + box.height / 2);
    await show();
    // WebKit can send a delayed pointermove about 100 ms after scrolling.
    await page.waitForTimeout(200);
    await expect(open).toBeFocused();
    await target.hover();
    await expect(name === "Layout" ? workspace.getByRole("menuitemradio").first() : target).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(workspace.getByRole("menu")).toHaveCount(0);
    await page.mouse.move(2, 2);
  }
}

async function checkMenubarKeys(page) {
  const article = await visit(page, "/components/menubar?lang=en");
  const editor = article.getByRole("menubar").first();
  const buttons = editor.locator("[data-dxui-menubar-trigger]");
  const file = buttons.first();
  const stop = editor.locator('button:enabled[tabindex="0"]');
  await file.focus();
  for (const guard of [{ isComposing: true }, { keyCode: 229 }]) {
    for (const key of ["ArrowRight", "End", "ArrowDown"]) {
      await file.dispatchEvent("keydown", { key, ...guard });
      await expect(file).toBeFocused();
      await expect(file).toHaveAttribute("aria-expanded", "false");
    }
  }
  await file.press("ArrowDown");
  const first = editor.getByRole("menu").getByRole("menuitem").first();
  await expect(first).toBeFocused();
  await first.dispatchEvent("keydown", { key: "ArrowRight", isComposing: true });
  await page.keyboard.press("Escape");
  await expect(file).toBeFocused();

  // Remove and restore a trigger while the widget stays mounted.
  await file.evaluate((el) => { el.disabled = true; });
  await expect(stop).toHaveCount(1);
  await expect(buttons.nth(1)).toHaveAttribute("tabindex", "0");
  await file.evaluate((el) => { el.disabled = false; });
  await expect(stop).toHaveCount(1);
  await buttons.nth(1).evaluate((el) => {
    const parent = el.parentNode;
    el.remove();
    requestAnimationFrame(() => parent.prepend(el));
  });
  await expect(file).toHaveAttribute("tabindex", "0");
  await expect(buttons).toHaveCount(3);
  await expect(stop).toHaveCount(1);
}

async function checkMenubarPanel(page) {
  await page.setViewportSize({ width: 320, height: 380 });
  const article = await visit(page, "/components/menubar?lang=en");
  const bars = article.getByRole("menubar");
  const editor = bars.first();
  const buttons = editor.locator("[data-dxui-menubar-trigger]");
  await checkTouchTargets(article, 5, "[data-dxui-menubar-trigger]");
  for (const size of [100, 150, 200]) {
    await page.evaluate((pc) => { document.documentElement.style.fontSize = pc + "%"; }, size);
    for (const bar of await bars.all()) {
      const fits = await bar.evaluate((node) => {
        const rect = node.getBoundingClientRect();
        return document.documentElement.scrollWidth <= innerWidth &&
          [...node.querySelectorAll("button")].every((el) => {
            const b = el.getBoundingClientRect();
            return b.left >= rect.left && b.right <= rect.right && b.top >= rect.top && b.bottom <= rect.bottom;
          });
      });
      assert.ok(fits, `Menubar must contain each Touch target at ${size}%`);
    }
    const rows = await buttons.evaluateAll((nodes) => new Set(nodes.map((el) => el.getBoundingClientRect().top)).size);
    assert.ok(rows <= (size === 200 ? 2 : 1), `Editor took ${rows} rows at ${size}%`);
  }

  await editor.evaluate((el) => { el.dir = "rtl"; el.scrollIntoView({ block: "center" }); });
  await buttons.first().press("ArrowRight");
  await expect(buttons.last()).toBeFocused();
  await page.keyboard.press("ArrowDown");
  const check = editor.getByRole("menuitemcheckbox");
  await expect(check).toBeFocused();
  await expect(editor.getByRole("menu")).toBeInViewport({ ratio: 1 });
  assert.ok(await check.evaluate((el) => {
    const mark = getComputedStyle(el, "::before");
    return parseFloat(getComputedStyle(el).paddingInlineStart) >=
      parseFloat(mark.insetInlineStart) + parseFloat(mark.width);
  }), "RTL check clears its label");
  await page.keyboard.press("Escape");
  await expect(buttons.last()).toBeFocused();

  const workspace = bars.last();
  const project = workspace.locator("[data-dxui-menubar-trigger]").first();
  const sub = workspace.locator("[data-dxui-submenu]");
  await sub.locator("[role=menuitem]").first().evaluate((el) => { el.textContent = "longprojectname1234567890"; });
  await project.evaluate((el) => el.scrollIntoView({ block: "center" }));
  await project.press("ArrowDown");
  const open = workspace.locator('[role=menu] [aria-haspopup="menu"]');
  await expect(open).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await expect(sub.getByRole("menuitem").first()).toBeFocused();
  await expect(sub).toHaveCSS("position", "fixed");
  await expect.poll(() => sub.evaluate((el) => {
    const rect = el.getBoundingClientRect();
    return rect.left >= 7 && rect.right <= innerWidth - 7 && el.scrollWidth <= el.clientWidth;
  })).toBe(true);
  await page.keyboard.press("ArrowLeft");
  await expect(open).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(project).toBeFocused();
}

async function checkDropdownHandoff(page) {
  await page.setViewportSize({ width: 390, height: 700 });
  const article = await visit(page, "/components/dropdown?lang=en");
  const actions = article.locator('[data-example-module="dropdown_actions"] [data-site-example-preview]');
  const trigger = actions.getByRole("button");
  const menu = actions.getByRole("menu").first();
  const pin = actions.getByRole("menuitem", { name: "Pin", exact: true });
  const share = actions.getByRole("menuitem", { name: "Share", exact: true });
  const macWebKit = process.platform === "darwin" && page.context().browser().browserType() === webkit;
  await trigger.evaluate((el) => el.scrollIntoView({ block: "center" }));
  await trigger.click();
  await expect(pin).toBeFocused();
  await page.keyboard.press(macWebKit ? "Shift+Alt+Tab" : "Shift+Tab");
  await expect(trigger).toBeFocused();
  await expect(menu).toBeHidden();

  await trigger.click();
  await expect(pin).toBeFocused();
  await share.hover();
  const sub = actions.locator("[data-dxui-submenu]");
  await expect(sub).toHaveCSS("position", "fixed");
  await expect(share).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await expect(sub.getByRole("menuitem").first()).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await expect(sub.getByRole("menuitem").last()).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(share).toBeFocused();
  await trigger.click();
  await expect(menu).toBeHidden();
}

async function checkDropdownPanel(page) {
  await page.setViewportSize({ width: 320, height: 380 });
  const article = await visit(page, "/components/dropdown?lang=en");
  await checkTouchTargets(article, 2, "button[aria-haspopup=menu]");
  const options = article.locator('[data-example-module="dropdown_options"] [data-site-example-preview]');
  const view = options.getByRole("button");
  const menu = options.getByRole("menu");
  const fits = async (panel) => {
    await expect(panel).toHaveAttribute("data-side", /.+/);
    await expect.poll(() => panel.evaluate((node) => {
      const rect = node.getBoundingClientRect();
      return rect.left >= 7 && rect.right <= innerWidth - 7 && node.scrollWidth <= node.clientWidth;
    })).toBe(true);
  };
  await options.evaluate((el) => {
    document.documentElement.style.fontSize = "200%";
    el.dir = "rtl";
  });
  await view.evaluate((el) => el.scrollIntoView({ block: "center" }));
  const offset = await page.evaluate(() => scrollY);
  await view.click();
  await fits(menu);
  const first = menu.getByRole("menuitemcheckbox").first();
  await expect(first).toBeFocused();
  assert.ok(await first.evaluate((item) => {
    const mark = getComputedStyle(item, "::before");
    return parseFloat(getComputedStyle(item).paddingInlineStart) >=
      parseFloat(mark.insetInlineStart) + parseFloat(mark.width);
  }), "The check must clear the label in RTL");
  await expect(first.getByText("Ctrl+/")).toBeInViewport({ ratio: 1 });
  await page.keyboard.press("End");
  const last = menu.getByRole("menuitemradio").last();
  await expect(last).toBeFocused();
  await expect(last).toBeInViewport({ ratio: 1 });
  await page.keyboard.press("Home");
  await expect(first).toBeInViewport({ ratio: 1 });
  assert.equal(await page.evaluate(() => scrollY), offset);
  await page.keyboard.press("Escape");
  await expect(view).toBeFocused();

  const actions = article.locator('[data-example-module="dropdown_actions"] [data-site-example-preview]');
  const trigger = actions.getByRole("button");
  const share = actions.getByRole("menuitem", { name: "Share" });
  const sub = actions.locator("[data-dxui-submenu]");
  await trigger.evaluate((el) => el.scrollIntoView({ block: "center" }));
  await trigger.click();
  await fits(actions.getByRole("menu").first());
  // Exercise a long unbroken label without imposing it on the example.
  await sub.locator("[role=menuitem]").first().evaluate((item) => {
    item.textContent = "longprojectname1234567890";
  });
  await expect(actions.getByRole("menuitem").first()).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await expect(share).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await fits(sub);
  await expect(sub.getByRole("menuitem").first()).toBeFocused();
  await page.keyboard.press("ArrowLeft");
  await expect(share).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(trigger).toBeFocused();
}

async function checkComboboxPanel(page) {
  await page.setViewportSize({ width: 320, height: 380 });
  const article = await visit(page, "/components/combobox?lang=en");
  await checkTouchTargets(article, 2, "[role=combobox]");
  const trigger = article.locator("#combobox-groups-trigger");
  const panel = article.locator('[data-example-module="combobox_groups"] [data-dxui-anchored]');
  await trigger.evaluate((el) => {
    document.documentElement.style.fontSize = "200%";
    el.scrollIntoView({ block: "center" });
  });
  const offset = await page.evaluate(() => scrollY);
  await trigger.click();
  await expect(panel).toHaveAttribute("data-side", /.+/);
  await expect(trigger).toBeFocused();
  await expect(panel).toBeInViewport({ ratio: 1 });
  const active = panel.locator("[data-highlighted]");
  await expect(active).toHaveCount(0);
  for (const [key, id] of [["ArrowUp", "gemma"], ["Home", "r1"], ["End", "gemma"]]) {
    await page.keyboard.press(key);
    await expect(active).toHaveAttribute("data-value", id);
    await expect(active).toBeInViewport({ ratio: 1 });
    assert.equal(await page.evaluate(() => scrollY), offset, key);
  }
  await page.keyboard.press("Space");
  await expect(panel).toBeHidden();
  await expect(trigger).toContainText("Gemma");
  await trigger.press("ArrowDown");
  await expect(panel).toBeVisible();
  await page.keyboard.press("q");
  await expect(active).toHaveAttribute("data-value", "qwen");
  await page.keyboard.press("Escape");
  await expect(panel).toBeHidden();
  await expect(trigger).toBeFocused();

  const input = article.locator("#combobox-search-input");
  const results = article.locator('[data-example-module="combobox_search"] [data-dxui-anchored]');
  await input.evaluate((el) => el.scrollIntoView({ block: "center" }));
  await input.fill("y");
  await expect(results).toHaveAttribute("data-side", /.+/);
  await checkExampleRing(input);
  await page.keyboard.press("ArrowDown");
  await expect(results.locator("[data-highlighted]")).toHaveText("Yew");
  await input.fill("");
  await expect(results.getByRole("option")).toHaveCount(5);
  await expect(results.locator("[data-highlighted]")).toBeInViewport({ ratio: 1 });
  await page.keyboard.press("ArrowDown");
  await expect(results.locator("[data-highlighted]")).toHaveText("Sycamore");
  const target = await input.getAttribute("aria-activedescendant");
  await expect(page.locator(`[id="${target}"]`)).toHaveText("Sycamore");
  for (const key of ["ArrowDown", "Enter", "Escape"]) {
    await input.dispatchEvent("keydown", { key, isComposing: true });
  }
  await expect(results.locator("[data-highlighted]")).toHaveText("Sycamore");
  await expect(results).toBeVisible();
  await input.fill("dio");
  await expect(results.getByRole("option")).toHaveCount(1);
  await expect(input).not.toHaveAttribute("aria-activedescendant", /./);
  await expect.poll(() => results.evaluate((el) => {
    const field = document.querySelector("#combobox-search-input").getBoundingClientRect();
    const box = el.getBoundingClientRect();
    return Math.min(Math.abs(field.top - box.bottom), Math.abs(box.top - field.bottom));
  })).toBeCloseTo(4, 0);
  // Native Home and End can scroll the document on macOS.
  for (const key of ["Home", "End"]) {
    assert.ok(await input.evaluate((el, key) =>
      el.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true })), key));
  }
  await input.press("ArrowLeft");
  await input.press("Space");
  await input.press("ArrowRight");
  await input.press("x");
  await expect(input).toHaveValue("di ox");
  await input.press("Escape");
  await expect(results).toBeHidden();
  await expect(input).toBeFocused();
  await input.fill("");
  await expect(results).toHaveCSS("position", "fixed");
  await page.keyboard.press("Tab");
  await expect(results).toBeHidden();
  await expect(input).not.toBeFocused();

  // A narrow viewport with enlarged text leaves less room than CSS zoom
  // on the wider viewport in the search check.
  const header = page.locator("header").first();
  const language = header.locator("[data-site-lang-toggle]");
  for (const name of ["框架", "Framework"]) {
    const controls = header.locator("a:visible, button:visible, select:visible");
    await expect(controls).toHaveCount(5);
    for (const control of await controls.all()) {
      await expect(control).toBeInViewport({ ratio: 1 });
    }
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 320);
    await language.click();
    await expect(input).toHaveAccessibleName(name);
  }
}

async function checkSelectPanel(page) {
  await page.setViewportSize({ width: 320, height: 380 });
  const article = await visit(page, "/components/select?lang=en");
  const card = article.locator('[data-example-module="select_basic"]');
  await card.locator("[data-site-density-controls] button").last().click();
  const trigger = card.getByRole("combobox");
  const list = card.getByRole("listbox");
  await trigger.evaluate((el) => {
    document.documentElement.style.fontSize = "200%";
    el.scrollIntoView({ block: "center" });
  });
  const offset = await page.evaluate(() => scrollY);
  await trigger.click();
  await expect(list).toHaveAttribute("data-side", /.+/);
  await expect(trigger).toBeFocused();
  await expect(list).toBeInViewport({ ratio: 1 });
  await expect(list).toHaveCSS("overflow-y", "auto");
  assert.deepEqual(await accessibilityViolations(page), []);
  for (const [key, value] of [["End", "none"], ["Home", "apple"], ["ArrowDown", "banana"], ["ArrowDown", "grape"]]) {
    await page.keyboard.press(key);
    const active = list.locator("[data-highlighted]");
    await expect(active).toHaveAttribute("data-value", value);
    await expect(active).toBeInViewport({ ratio: 1 });
    assert.equal(await page.evaluate(() => scrollY), offset, key);
  }
  await page.keyboard.press("Enter");
  await expect(list).toBeHidden();
  await expect(trigger).toBeFocused();
  await page.keyboard.press("ArrowUp");
  await expect(list.locator("[data-highlighted]")).toHaveAttribute("data-value", "grape");
  await expect(list.locator("[data-highlighted]")).toBeInViewport({ ratio: 1 });
  await page.keyboard.press("Escape");
  await expect(list).toBeHidden();
  await expect(trigger).not.toHaveAttribute("aria-activedescendant", /./);
}

async function checkHeaderLinks(page) {
  await visit(page, "/components/join?lang=en");
  const header = page.locator("header").first();
  const templates = header.locator('a[href="https://dxcraft.dev/"]');
  const toggle = header.locator("[data-site-lang-toggle]");
  for (const name of ["DxCraft ↗", "DxCraft 模板 ↗"]) {
    for (const width of [320, 768, 896, 1024, 1152]) {
      await page.setViewportSize({ width, height: 800 });
      for (const control of [header.locator("#site-theme"), toggle]) {
        await expect(control).toBeInViewport({ ratio: 1 });
      }
      // The select itself can fit while padding clips the selected text.
      assert.ok(await header.locator("#site-theme").evaluate((el) => {
        const style = getComputedStyle(el);
        const line = document.createElement("span");
        line.style.cssText = "position:absolute;visibility:hidden;white-space:nowrap";
        line.style.font = style.font;
        line.textContent = el.selectedOptions[0].text;
        document.body.append(line);
        const height = line.offsetHeight;
        line.remove();
        return el.clientHeight - parseFloat(style.paddingTop) - parseFloat(style.paddingBottom) >= height;
      }), "Theme label must fit vertically at " + width);
      if (width < 896) {
        await expect(templates).toBeHidden();
        continue;
      }
      await expect(templates).toHaveAccessibleName(name);
      await expect(templates).toBeInViewport({ ratio: 1 });
      assert.ok(await templates.evaluate((link) => link.offsetHeight <= parseFloat(getComputedStyle(link).lineHeight)),
        "DxCraft link must fit on one line at " + width);
    }
    await toggle.click();
  }
  await page.setViewportSize(viewport);
}

async function checkCommandHeader(dialog) {
  const page = dialog.page();
  const previous = page.viewportSize();
  await page.setViewportSize({ width: 320, height: 860 });
  await expect(dialog).toHaveCSS("opacity", "1");
  const field = dialog.getByRole("combobox");
  await checkExampleOutline(field, "-2px");
  const close = dialog.getByRole("button");
  for (const target of [field, close]) {
    assert.deepEqual((await target.evaluate(hitGrid, false)).misses, []);
  }
  await page.evaluate(() => document.documentElement.style.fontSize = "200%");
  const input = await field.boundingBox();
  const button = await close.boundingBox();
  const list = dialog.getByRole("listbox");
  assert.ok(await list.evaluate((el) => el.scrollWidth <= el.clientWidth + 1), "Clipped command results");
  await page.touchscreen.tap(input.x + input.width / 2, input.y + input.height / 2);
  await expect(field).toBeFocused();
  assert.ok(input.x + input.width <= button.x, "The close button overlaps the Command input");
  await page.touchscreen.tap(button.x + button.width / 2, button.y + button.height / 2);
  await expect(dialog).toBeHidden();
  await page.evaluate(() => document.documentElement.style.fontSize = "");
  await page.setViewportSize(previous);
}

async function checkSearch(browser) {
  const page = await browser.newPage({ hasTouch: true, viewport });
  const errors = await watchSite(page);
  await checkHeaderLinks(page);
  await checkAccordionLanguage(page);
  await checkCountdownAndCollapsible(page);
  await checkMegamenu(page);
  await checkCarouselReflow(page);
  await checkEmptyLanguage(page);
  await checkMessageReflow(page);
  await checkDisplayPreviews(page);
  await visit(page, "/blocks/chat?lang=en");
  await checkChatComposer(page.locator("main [data-site-block-preview]"));
  await checkNavbarAndFooter(page);
  await checkSwapAndTextRotateLanguage(page);
  await checkItemAndKbdLanguage(page);
  await checkNavigationAndProgress(page);
  await checkAvatarAndMaskLanguage(page);
  await checkAuraLanguage(page);
  await checkJoinLanguage(page);
  await checkSelectPanel(page);
  await checkComboboxPanel(page);
  await checkDropdownPanel(page);
  await checkDropdownHandoff(page);
  await checkMenubarScroll(page);
  await checkMenubarKeys(page);
  await checkMenubarPanel(page);
  await checkContextMenuReposition(page);
  await checkContextMenuPanel(page);
  await checkPopoverPanel(page);
  await checkPopoverPointer(page);
  await checkTooltipPanel(page);
  await checkHoverCardPanel(page);
  await checkBreadcrumbWrapping(page);
  await checkRatingTargets(page);
  await checkTreeNavigation(page);
  await checkTreeTargets(page);
  await checkSkeletonLayout(page);
  await checkStepsLayout(page);
  await checkChartLayout(page);
  await checkChartLanguage(page);
  await checkStatLayout(page);
  await checkStatActions(page);
  await checkTabsLanguage(page);
  await checkHover3dExamples(page);
  await checkScrollAreaExample(page);
  await checkTimelineLayout(page);
  await checkCardSurfaces(page);
  await checkCardExamples(page);
  await checkFieldLayout(page);
  await checkColorEdits(page);
  await checkCartEdits(page);
  await checkMonthReflow(page);
  await checkWheelPositions(page);
  await page.setViewportSize({ width: 320, height: 480 });
  await visit(page, "/components/command?lang=en");
  const inline = page.locator('[data-example-module="command_palette"] [data-site-example-preview]');
  const input = inline.getByRole("combobox");
  await expect(input).toHaveAttribute("aria-activedescendant", /calendar/);
  assert.equal(await page.evaluate(() => scrollY), 0, "An inline Command must not scroll the page on mount");
  await input.tap();
  await expect(input).toBeFocused();
  await page.setViewportSize(viewport);
  const list = inline.getByRole("listbox");
  await list.evaluate((el) => {
    el.style.maxHeight = "100px";
    el.style.zoom = "200%";
    el.scrollIntoView({ block: "center" });
  });
  const offset = await page.evaluate(() => scrollY);
  for (const key of ["ArrowDown", "End", "Home"]) {
    await page.keyboard.press(key);
    await expect(list.locator("[data-highlighted]")).toBeInViewport({ ratio: 1 });
    assert.equal(await page.evaluate(() => scrollY), offset);
  }
  await list.evaluate((el) => {
    el.style.removeProperty("zoom");
    el.style.removeProperty("max-height");
  });
  const demo = page.locator('[data-example-module="command_dialog"]');
  await page.locator("#site-theme").selectOption("pastel");
  const openPalette = demo.getByRole("button", { name: "Open command palette", exact: true });
  await openPalette.press("Enter");
  const field = demo.getByRole("combobox");
  await expect(field).toBeFocused();
  await checkCommandHeader(demo.getByRole("dialog"));
  await expect(openPalette).toBeFocused();
  await openPalette.press("Enter");
  await expect(field).toBeFocused();
  await field.fill("theme");
  await expect(field).toHaveAttribute("aria-activedescendant", /themes/);
  for (const key of ["ArrowDown", "Enter", "Escape"]) {
    await field.dispatchEvent("keydown", { key, isComposing: true });
  }
  await expect(demo.getByRole("dialog")).toBeVisible();
  await field.press("Escape");
  await expect(openPalette).toBeFocused();
  await openPalette.press("Enter");
  await expect(field).toBeFocused();
  await expect(field).toHaveValue("");
  await demo.getByRole("option", { name: /Theme controller/ }).tap();
  await expect(demo.locator("[data-site-example-preview]").getByRole("status")).toContainText("dxui add theme-controller");
  await visit(page, "/components/input?lang=en");
  const editor = page.locator("[data-site-example-preview] input").first();
  const trigger = page.locator("#site-search");
  const search = page.getByRole("dialog");
  const query = search.getByRole("combobox");
  await trigger.press("Enter");
  await expect(query).toBeFocused();
  await checkCommandHeader(search);
  await expect(trigger).toBeFocused();
  await editor.press("Control+k");
  await expect(editor).toBeFocused();
  await expect(search).toBeHidden();
  await page.locator("#site-theme").selectOption("dark");
  const start = page.locator('[data-example-mode="source"]').first();
  await start.click();
  await start.dispatchEvent("keydown", { key: "k", ctrlKey: true, isComposing: true });
  await expect(search).toBeHidden();
  await start.press("Control+k");
  await expect(query).toBeFocused();
  await expect(search).toHaveCSS("opacity", "1");
  assert.deepEqual(await accessibilityViolations(page), []);
  await query.fill("no-such-result");
  await expect(search).toContainText("No results");
  assert.deepEqual(await accessibilityViolations(page), []);
  await query.press("Enter");
  await query.press("Escape");
  await expect(start).toBeFocused();
  await start.press("Meta+k");
  await expect(query).toBeFocused();
  await expect(query).toHaveValue("");
  await checkForcedCommand(query, "search-component-button", "search-component-button-group");
  const results = search.getByRole("option");
  await query.press("End");
  await expect(results.last()).toBeInViewport({ ratio: 1 });
  await query.press("Home");
  await expect(results.first()).toBeInViewport({ ratio: 1 });
  await query.fill("dialog");
  await expect(query).toHaveAttribute("aria-activedescendant", "search-component-dialog");
  await query.press("ArrowDown");
  await expect(query).toHaveAttribute("aria-activedescendant", "search-component-alert-dialog");
  await query.press("ArrowUp");
  await query.press("Enter");
  await expect(page.locator('[data-component="dialog"]')).toBeVisible();
  await expect(page.locator('[data-example-mode="source"]').first()).toHaveAttribute("aria-pressed", "true");
  await page.evaluate(() => document.body.style.zoom = "200%");
  for (const width of [640, 1024]) {
    await page.setViewportSize({ width, height: 800 });
    await expect(page.locator("aside[data-site-catalog]")).toBeHidden();
    await expect(page.getByRole("button", { name: "Open the component menu" })).toBeInViewport({ ratio: 1 });
    await expect(trigger).toBeInViewport({ ratio: 1 });
    await expect(page.locator("#site-theme")).toBeInViewport({ ratio: 1 });
    await expect(page.locator("[data-site-lang-toggle]")).toBeInViewport({ ratio: 1 });
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), width);
  }
  await page.evaluate(() => document.body.style.removeProperty("zoom"));
  await page.setViewportSize({ width: 320, height: 640 });
  await page.locator("[data-site-lang-toggle]").tap();
  await expect(trigger).toBeInViewport({ ratio: 1 });
  await trigger.tap();
  await expect(query).toBeFocused();
  await query.fill("对话框");
  await query.dispatchEvent("keydown", { key: "Enter", isComposing: true });
  await expect(search.getByRole("option").first()).toContainText("Dialog 对话框");
  await query.fill("数据看板");
  await search.getByRole("option", { name: /Dashboard/ }).tap();
  await expect(page.locator('[data-block="dashboard"]')).toBeVisible();
  await expect(page.locator("html")).toHaveClass(/\bdark\b/);
  await expect(page.locator("html")).toHaveAttribute("lang", "zh-CN");
  await trigger.tap();
  await query.fill("data-table");
  await search.getByRole("option").first().tap();
  await expect(page.locator('[data-component="data-table"]')).toBeVisible();
  await expect(page.locator('[data-example-mode="source"]').first()).toHaveAttribute("aria-pressed", "true");
  assert.deepEqual(errors, []);
  await page.close();
  console.log("Keyboard, IME and touch search passed with retained theme, language and install mode");
}

async function checkThemeExport(page, article) {
  const code = article.locator("[data-theme-wrapper]");
  const css = article.locator("[data-theme-css]");
  const command = article.locator("[data-theme-command]");
  const copy = async (snippet) => {
    const shown = await snippet.textContent();
    await page.evaluate(() => navigator.clipboard.writeText("pending"));
    await snippet.locator("..").locator("[data-site-copy]").press("Enter");
    await expect.poll(() => page.evaluate(() => navigator.clipboard.readText())).toBe(shown);
    return shown;
  };
  await expect(command).toHaveText("dxui theme add acid");
  await copy(command);
  for (const mode of ["source", "crate"]) {
    await article.locator(`[data-example-mode="${mode}"]`).press("Enter");
    const rust = await copy(code);
    assert.match(rust, mode === "source" ? /crate::components::ui/ : /dioxus_shadcn::/);
    assert.match(rust, /"data-theme": "acid"/);
    assert.match(rust, /"data-dxui-surface": "raised"/);
    assert.match(rust, /"data-dxui-motion": "off"/);
    assert.match(rust, /UiDensity::Compact/);
    assert.match(rust, /"data-dxui-project": ""/);
    assert.doesNotMatch(rust, /style:|--dxui-radius/);
    const rule = await copy(css);
    assert.match(rule, /^\[data-dxui-project\]\[data-theme="acid"\] \{/);
    assert.match(rule, /--dxui-radius-control: 14px;/);
    assert.match(rule, /--dxui-radius-surface: 28px;/);
    assert.doesNotMatch(rust, /Egret|Notes/);
  }
}

async function checkThemeEdits(page) {
  await page.setViewportSize({ width: 320, height: 740 });
  const article = await visit(page, "/docs/theming?lang=en");
  const header = page.locator("#site-theme");
  await header.selectOption("dark");
  const preview = article.locator("[data-site-theme-preview]");
  const editor = article.locator("[data-theme-edits]");
  await expect(editor).toBeAttached();
  await editor.locator("summary").press("Enter");
  const ratios = editor.getByRole("status");
  const field = (id) => editor.locator("#preview-" + id);
  const action = preview.getByRole("button", { name: /^(Preview project|预览项目)$/ });
  const primary = (target) => target.evaluate((el) => getComputedStyle(el).getPropertyValue("--primary").trim());
  const original = await primary(preview);
  const shadow = () => action.evaluate(async (el) => {
    await Promise.all(el.getAnimations().map((animation) => animation.finished.catch(() => {})));
    return getComputedStyle(el).boxShadow;
  });
  const initialShadow = await shadow();
  const project = preview.locator("#project-name");
  await project.fill("Retain me");
  for (const preset of presets) {
    await article.locator("#preview-preset").selectOption(preset);
    await expect(preview).toHaveAttribute("data-theme", preset);
    await expect(ratios).toHaveText([/Pass/, /Pass/]);
    const reference = article.locator(`[data-site-presets] [data-theme="${preset}"]`);
    assert.equal(await primary(preview), await primary(reference));
  }
  await article.locator("#preview-preset").selectOption("nord");
  await expect(preview).toHaveAttribute("data-theme", "nord");
  await field("background").fill("#fff");
  await field("foreground").fill("#777");
  await expect(ratios.first()).toContainText("4.48");
  await expect(ratios.first()).toContainText("Low");
  await field("foreground").fill("#767676");
  await expect(ratios.first()).toContainText("Pass");
  await field("primary").fill("#123");
  await field("primary-foreground").fill("#fff");
  await expect(action).toHaveCSS("background-color", "rgb(17, 34, 51)");
  await expect(action).toHaveCSS("color", "rgb(255, 255, 255)");
  await field("primary").fill("#fff");
  await expect(ratios.last()).toContainText("1.00");
  await expect(ratios.last()).toContainText("Low");
  await field("primary").fill("#000");
  await expect(ratios.last()).toContainText("21.00");
  await field("primary").fill("#abc;display:none");
  await expect(field("primary")).toHaveAttribute("aria-invalid", "true");
  assert.equal(await primary(preview), "#000000");
  const css = article.locator("[data-theme-css]");
  await expect(css).toContainText("--primary: #000000;");
  await expect(css).not.toContainText("display:none");
  await field("shadow").selectOption("soft");
  const soft = await shadow();
  await field("shadow").selectOption("deep");
  const deep = await shadow();
  await expect(css).toContainText("--dxui-depth-surface:");
  assert.equal(await css.textContent(), await article.locator("style").textContent());
  await field("shadow").selectOption("flat");
  assert.equal(new Set([initialShadow, soft, deep, await shadow()]).size, 4);
  await page.locator("[data-site-lang-toggle]").click();
  await expect(ratios.last()).toContainText("通过");
  await expect(field("shadow")).toHaveValue("flat");
  await article.locator("#preview-preset").selectOption("dracula");
  await expect(preview).toHaveAttribute("data-theme", "dracula");
  assert.equal(await primary(preview), await primary(article.locator('[data-site-presets] [data-theme="dracula"]')));
  await article.locator("#preview-preset").selectOption("nord");
  await expect(preview).toHaveAttribute("data-theme", "nord");
  assert.equal(await primary(preview), original);
  await field("foreground").fill("bad");
  await expect(field("foreground")).toHaveAttribute("aria-invalid", "true");
  await article.getByRole("button", { name: "重置外观" }).press("Enter");
  await expect(field("foreground")).toHaveAttribute("aria-invalid", "false");
  await expect(field("shadow")).toHaveValue("auto");
  await expect(css).toHaveCount(0);
  await expect.poll(shadow).toBe(initialShadow);
  await expect(project).toHaveValue("Retain me");
  await expect(header).toHaveValue("dark");
  await expect(page.locator("html")).not.toHaveAttribute("data-theme");
  await page.evaluate(() => document.documentElement.style.fontSize = "200%");
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 320);
  await page.locator("[data-site-lang-toggle]").click();
  await expect(editor.locator("summary")).toHaveText("Colors and shadows");
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 320);
  await page.evaluate(() => document.documentElement.style.fontSize = "");
  await header.selectOption("system");
  await page.setViewportSize(viewport);
}

async function checkThemePreview(page) {
  for (const zh of [false, true]) {
    await page.setViewportSize(zh ? { width: 320, height: 740 } : viewport);
    const article = await visit(page, "/docs/theming?lang=" + (zh ? "zh" : "en"));
    const menu = article.getByLabel(zh ? "预设主题" : "Preset", { exact: true });
    const preview = article.locator("[data-site-theme-preview]");
    const name = preview.getByLabel(zh ? "项目名称" : "Project name");
    const density = article.getByLabel(zh ? "密度" : "Density", { exact: true });
    const raised = article.getByRole("switch", { name: zh ? "立体外观" : "Raised" });
    const header = page.locator("#site-theme");
    await expect(menu).toBeInViewport();
    assert.deepEqual(await menu.locator("option").evaluateAll((nodes) => nodes.map((n) => n.value).sort()), presets);
    await expect(menu).toHaveValue("nord");
    await expect(name).toBeInViewport();
    await header.selectOption("dark");
    await name.fill("白鹭 / Egret");
    await preview.locator("textarea").fill("Notes");
    await preview.locator("select").selectOption("public");
    const palette = (target) => target.evaluate((node) => {
      const css = getComputedStyle(node);
      return [css.backgroundColor, css.color, css.getPropertyValue("--primary"), css.colorScheme];
    });
    for (const preset of zh ? ["dracula"] : presets) {
      await menu.selectOption(preset);
      await expect(preview).toHaveAttribute("data-theme", preset);
      const reference = article.locator(`[data-site-presets] [data-theme="${preset}"]`);
      assert.deepEqual(await palette(preview), await palette(reference), preset);
      if (artifact && !navigationOnly && !pr && !zh) {
        await settle(page);
        assert.deepEqual(await page.evaluate(lowContrastText), [], preset);
        assert.deepEqual(await accessibilityViolations(page), [], preset);
      }
      await expect(header).toHaveValue("dark");
      await expect(page.locator("html")).not.toHaveAttribute("data-theme");
    }
    await article.getByRole("button", { name: zh ? "预览 Acid" : "Preview Acid" }).press("Enter");
    await expect(menu).toBeFocused();
    await expect(menu).toBeInViewport({ ratio: 1 });
    await expect(menu).toHaveValue("acid");
    await expect(header).toHaveValue("dark");
    await expect(raised).toBeChecked();
    for (const [value, height] of [["touch", "44px"], ["comfortable", "40px"], ["compact", "32px"]]) {
      await density.selectOption(value);
      await expect(name).toHaveCSS("height", height);
      await expect(preview.locator("select")).toHaveCSS("height", height);
      await expect(preview.locator("textarea")).toHaveCSS("min-height", "64px");
    }
    const round = article.getByRole("button", { name: "14 px", exact: true });
    await round.press("Enter");
    await expect(name).toHaveCSS("border-radius", "14px");
    const reduce = article.getByRole("switch", { name: zh ? "减少动效" : "Reduce motion" });
    const picker = preview.getByRole("button", { name: zh ? /预览面板/ : /Preview panel/ });
    const show = preview.getByRole("button", { name: zh ? "预览项目" : "Preview project" });
    const panel = preview.getByRole("dialog", { name: "白鹭 / Egret" });
    const edit = panel.getByRole("button", { name: zh ? "编辑项目" : "Edit project" });
    await expect(reduce).not.toBeChecked();
    await picker.press("Enter");
    const choices = preview.getByRole("menuitemradio");
    await expect(preview.getByRole("menu")).toHaveCSS("border-radius", "14px");
    await expect(choices.first()).toBeChecked();
    await expect(choices.first()).toBeFocused();
    await page.keyboard.press("ArrowDown");
    await expect(choices.last()).toBeFocused();
    await page.keyboard.press("Enter");
    await expect(picker).toBeFocused();
    await expect(picker).toContainText(zh ? "侧边面板" : "Sheet");
    await reduce.press("Space");
    await expect(preview).toHaveAttribute("data-dxui-motion", "off");
    await expect(article).not.toHaveAttribute("data-dxui-motion");
    await show.press("Enter");
    await expect(panel).toHaveAttribute("data-side", "right");
    await expect(panel).toHaveCSS("transition-property", "none");
    await expect(edit).toBeFocused();
    await expect(panel).toContainText(zh ? "公开" : "Public");
    await expect(panel).toContainText("Notes");
    await expect(edit).toBeInViewport({ ratio: 1 });
    const box = await panel.boundingBox();
    assert.ok(box.x > 0);
    assert.ok(Math.abs(box.x + box.width - page.viewportSize().width) < 1);
    assert.ok(Math.abs(box.height - page.viewportSize().height) < 1);
    await page.keyboard.press("Escape");
    await expect(show).toBeFocused();
    await checkThemeExport(page, article);
    await raised.press("Space");
    const wrapper = article.locator("[data-theme-wrapper]");
    await expect(wrapper).not.toContainText("data-dxui-surface");
    await expect(article.locator("[data-theme-css]")).toContainText("--radius: 16px;");
    await expect(name).toHaveCSS("height", "40px");
    await expect(name).toHaveCSS("border-radius", "14px");
    await expect(preview.locator("textarea")).toHaveValue("Notes");
    await expect(preview.locator("select")).toHaveValue("public");
    await article.getByRole("button", { name: zh ? "重置外观" : "Reset appearance" }).press("Enter");
    await expect(raised).toBeChecked();
    await expect(menu).toHaveValue("nord");
    await expect(density).toHaveValue("comfortable");
    await expect(name).toHaveCSS("border-radius", "10px");
    await expect(article.locator("[data-theme-command]")).toHaveText("dxui theme add nord");
    await expect(wrapper).toContainText("UiDensity::Comfortable");
    await expect(wrapper).not.toContainText("style:");
    await expect(wrapper).not.toContainText("data-dxui-motion");
    await expect(reduce).not.toBeChecked();
    await expect(picker).toContainText(zh ? "底部抽屉" : "Drawer");
    await expect(name).toHaveValue("白鹭 / Egret");
    await page.setViewportSize({ width: 320, height: 740 });
    assert.equal((await picker.boundingBox()).y, (await show.boundingBox()).y);
    await show.press("Enter");
    await expect(panel).toHaveAttribute("data-side", "bottom");
    await expect(panel).toHaveCSS("border-top-left-radius", "20px");
    await expect(panel).toContainText("Notes");
    await expect(edit).toBeFocused();
    const drawer = await panel.boundingBox();
    assert.ok(Math.abs(drawer.y + drawer.height - page.viewportSize().height) < 1);
    await edit.press("Enter");
    await expect(show).toBeFocused();
    await expect(name).toHaveValue("白鹭 / Egret");
    await expect(preview.locator("select")).toHaveValue("public");
    await name.fill("   ");
    await expect(show).toBeDisabled();
    await name.fill("Long".repeat(80));
    await preview.locator("textarea").fill("Notes\n".repeat(100));
    await show.press("Enter");
    const long = preview.getByRole("dialog");
    await expect(long.getByRole("button")).toBeInViewport({ ratio: 1 });
    assert.ok(await long.evaluate((node) => node.scrollWidth <= node.clientWidth));
    assert.ok(await long.getByRole("region").evaluate((node) =>
      node.scrollWidth <= node.clientWidth && node.scrollHeight > node.clientHeight));
    await page.keyboard.press("Escape");
    await expect(show).toBeFocused();
    assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
    await header.selectOption("system");
  }
  await page.setViewportSize(viewport);
  console.log("Local theme preview passed for all presets, EN/ZH forms and keyboard controls");
}

async function checkCountdownAndCollapsible(page) {
  await page.setViewportSize({ width: 320, height: 760 });
  const toggle = page.locator("[data-site-lang-toggle]");
  const preview = page.locator("[data-site-example-preview]");
  await visit(page, "/components/countdown?lang=en");
  const clock = preview.locator('span[role="timer"]');
  const units = preview.locator('div[role="timer"] > div');
  const initial = await clock.textContent();
  await expect(clock).not.toHaveText(initial);
  for (const zh of [false, true]) {
    if (zh) await toggle.click();
    const label = zh ? "距活动结束" : "Sale ends in";
    await expect(preview.getByRole("timer", { name: label })).toHaveCount(2);
    await expect(units.locator(":scope > :last-child")).toHaveText(
      zh ? ["天", "时", "分", "秒"] : ["days", "hours", "min", "sec"],
    );
    assert.ok((await clock.textContent()) < initial, "Switching languages must keep elapsed time");
    for (const zoom of [100, 200]) {
      await page.evaluate((size) => document.documentElement.style.fontSize = size + "%", zoom);
      const rows = await units.evaluateAll((cells) =>
        cells.map((cell) => Math.round(cell.getBoundingClientRect().top)));
      assert.equal(new Set(rows).size, zoom === 100 ? 1 : 2);
      assert.equal(rows[0], rows[1]);
      assert.equal(rows[2], rows[3]);
      assert.ok(await preview.evaluate((node) => {
        node.style.letterSpacing = "0.12em";
        node.style.wordSpacing = "0.16em";
        const fits = node.scrollWidth <= node.clientWidth + 1;
        node.style.removeProperty("letter-spacing");
        node.style.removeProperty("word-spacing");
        return fits;
      }), "Timer must fit with extra text spacing");
    }
  }

  const article = await visit(page, "/components/collapsible?lang=en");
  await checkTouchTargets(article, 1, "button");
  const trigger = preview.getByRole("button");
  await expect(trigger).toHaveAccessibleName("Show 2 more");
  const before = await trigger.boundingBox();
  await trigger.press("Enter");
  await expect(trigger).toBeFocused();
  await expect(trigger).toHaveAttribute("aria-expanded", "true");
  assert.equal((await trigger.boundingBox()).width, before.width, "Keep the trigger stable on toggle");
  for (const zh of [false, true]) {
    if (zh) await toggle.click();
    await expect(trigger).toHaveAccessibleName(zh ? "收起" : "Show less");
    await expect(trigger).toHaveAttribute("aria-expanded", "true");
    const last = preview.getByText("tailwindcss", { exact: true });
    await expect(last).toBeVisible();
    await page.evaluate(() => document.documentElement.style.fontSize = "200%");
    // The panel can clip a long word even when the page has no horizontal scroll.
    assert.ok(await last.evaluate((node) => {
      const panel = node.closest("[data-state=open]").getBoundingClientRect();
      const text = new Range();
      text.selectNodeContents(node);
      return [...text.getClientRects()].every((r) => r.left >= panel.left - 1 && r.right <= panel.right + 1);
    }));
  }
  await trigger.press("Space");
  await expect(trigger).toHaveAccessibleName("展开另 2 个");
  await expect(trigger).toBeFocused();
  await expect(trigger).not.toHaveAttribute("aria-controls");
  await page.setViewportSize(viewport);
}

async function checkMegamenu(page) {
  await page.setViewportSize(viewport);
  const macWebKit = process.platform === "darwin" && page.context().browser().browserType() === webkit;
  const article = await visit(page, "/components/megamenu?lang=en");
  const preview = article.locator("[data-site-example-preview]");
  const trigger = preview.getByRole("button");
  const links = preview.getByRole("link");
  await trigger.evaluate((el) => el.scrollIntoView({ block: "center", behavior: "instant" }));
  const { x, y, width, height } = await trigger.boundingBox();
  for (const state of ["true", "false"]) {
    await page.mouse.click(x + width / 2, y + height / 2);
    await expect(trigger).toHaveAttribute("aria-expanded", state);
  }
  await trigger.press("Enter");
  await expect(links).toHaveCount(8);
  const panel = await trigger.getAttribute("aria-controls");
  assert.ok(panel);
  const columns = preview.locator("#" + panel + " > div");
  assert.equal(await columns.evaluateAll((els) =>
    new Set(els.map((el) => el.getBoundingClientRect().left)).size), 3);
  await page.setViewportSize({ width: 320, height: 760 });
  for (const zh of [false, true]) {
    if (zh) await page.locator("[data-site-lang-toggle]").click();
    await expect(trigger).toHaveAccessibleName(zh ? "浏览组件" : "Explore components");
    await expect(trigger).toHaveAttribute("aria-controls", panel);
    await expect(links).toHaveText(zh
      ? ["导航栏", "超级菜单", "链接", "巨幕横幅", "页脚", "组合拼接", "筛选栏", "表单校验"]
      : ["Navbar", "Megamenu", "Link", "Hero", "Footer", "Join", "Filter", "Validator"]);
    for (const size of [100, 200]) {
      await page.evaluate((zoom) => document.documentElement.style.fontSize = zoom + "%", size);
      for (const dir of ["ltr", "rtl"]) {
        await preview.evaluate((node, dir) => node.dir = dir, dir);
        assert.ok(await preview.evaluate((node) => {
          const html = document.documentElement;
          const box = node.getBoundingClientRect();
          return html.scrollWidth === html.clientWidth &&
            [...node.querySelectorAll("div,button,a")].every((el) => {
              const r = el.getBoundingClientRect();
              return r.left >= box.left - 1 && r.right <= box.right + 1 &&
                el.scrollWidth <= el.clientWidth + 1 && (!el.matches("button,a") || r.height >= 44);
            });
        }), "Megamenu bounds at " + size + "% " + dir);
      }
    }
    await trigger.focus();
    for (let i = 0; i < 8; i++) {
      await page.keyboard.press(macWebKit ? "Alt+Tab" : "Tab");
      await expect(links.nth(i)).toBeFocused();
    }
    await links.last().dispatchEvent("keydown", { key: "Escape", isComposing: true });
    await expect(links.last()).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(trigger).toBeFocused();
    await expect(trigger).not.toHaveAttribute("aria-controls");
    await expect(links).toHaveCount(0);
    await trigger.press("Space");
    await expect(trigger).toHaveAttribute("aria-expanded", "true");
  }
  await trigger.tap();
  await expect(trigger).toHaveAttribute("aria-expanded", "false");
  await page.setViewportSize(viewport);
}

async function checkAccordionLanguage(page) {
  await page.setViewportSize({ width: 320, height: 760 });
  const article = await visit(page, "/components/accordion?lang=en");
  const preview = (name) => article.locator(`[data-example-module="accordion_${name}"] [data-site-example-preview]`);
  const faq = preview("faq");
  const steps = preview("multiple");
  const cards = preview("bordered");
  const questions = faq.locator("h3 button");
  await checkTouchTargets(article, 11, "button");
  await questions.first().press("ArrowUp");
  await expect(questions.last()).toBeFocused();
  await expect(questions.first()).toHaveAttribute("aria-expanded", "true");
  await questions.last().press("Enter");
  await expect(faq.getByRole("region")).toHaveAccessibleName("Is there a dark theme?");
  await cards.locator("h3 button").nth(1).press("Space");
  await expect(cards.getByRole("region")).toContainText("script-src");
  await expect(steps.getByRole("status")).toHaveText("2 of 3 open");
  await steps.getByRole("button", { name: "Expand all" }).press("Enter");
  await expect(steps.getByRole("region")).toHaveCount(3);
  for (const zh of [false, true]) {
    if (zh) await page.locator("[data-site-lang-toggle]").click();
    await expect(faq.getByRole("region")).toHaveAccessibleName(zh ? "支持深色主题吗？" : "Is there a dark theme?");
    await expect(cards.getByRole("region")).toHaveAccessibleName(zh ? /严格 CSP/ : /Strict CSP/);
    await expect(steps.getByRole("status")).toHaveText(zh ? "已展开 3 项，共 3 项" : "3 of 3 open");
    await expect(steps.locator("code")).toHaveText([
      "cargo install dioxus-shadcn-cli", "dxui init", "dxui add button dialog tabs", "dxui theme add nord",
    ]);
    await page.evaluate(() => document.documentElement.style.fontSize = "200%");
    for (const dir of ["ltr", "rtl"]) {
      const fits = await article.locator("[data-site-example-preview]").evaluateAll((previews, dir) =>
        previews.every((p) => {
          p.dir = dir;
          p.style.letterSpacing = "0.12em";
          p.style.wordSpacing = "0.16em";
          return p.clientWidth >= p.scrollWidth && [...p.querySelectorAll("button, [role=region]:not([hidden])")].every(
            (el) => el.scrollWidth <= el.clientWidth + 1 && el.scrollHeight <= el.clientHeight + 1);
        }), dir);
      assert.ok(fits, "Accordion actions and open panels must fit in " + dir);
    }
  }
  await steps.getByRole("button", { name: "全部收起" }).press("Space");
  await expect(steps.getByRole("region")).toHaveCount(0);
  await steps.locator("h3 button").nth(1).press("Enter");
  await expect(steps.getByRole("status")).toHaveText("已展开 1 项，共 3 项");
  await expect(steps.locator("h3 button").nth(1)).toBeFocused();
  await page.setViewportSize(viewport);
}

async function checkDataTableLanguage(page) {
  await page.setViewportSize({ width: 320, height: 568 });
  const article = await visit(page, "/components/data-table?lang=en");
  const toggle = page.locator("[data-site-lang-toggle]");
  const users = article.locator('[data-example-module="data_table_users"] [data-site-example-preview]');
  const rows = users.locator("tbody tr");
  const sort = users.getByRole("button", { name: "Age" });
  await sort.press("Enter");
  await expect(rows.first()).toContainText("Grace Hopper");
  await users.getByLabel("Filter names").fill("aDa");
  await expect(rows).toHaveCount(1);
  await users.getByRole("checkbox", { name: "Select Ada Lovelace" }).press("Space");
  await expect(rows.first()).toHaveAttribute("data-selected", "true");
  await toggle.click();
  const query = users.getByLabel("按姓名筛选");
  await expect(query).toHaveValue("aDa");
  await expect(users.getByRole("checkbox", { name: "选择 Ada Lovelace" })).toBeChecked();
  await expect(users.getByRole("columnheader", { name: "年龄" })).toHaveAttribute("aria-sort", "descending");
  await expect(users.getByRole("status")).toHaveText("已选 1 行，共 4 行");
  await query.fill("无人匹配");
  await expect(users.getByRole("status")).toContainText("没有匹配的用户");
  await toggle.click();
  await expect(users.getByRole("status")).toContainText("No matching users");
  await users.getByLabel("Filter names").clear();
  await expect(rows).toHaveCount(4);
  await expect(rows.first()).toContainText("Grace Hopper");
  await expect(rows.last()).toHaveAttribute("data-selected", "true");
  await expect(users.getByRole("status")).toHaveText("1 of 4 rows selected");

  const states = article.locator('[data-example-module="data_table_states"] [data-site-example-preview]');
  const button = (name) => states.getByRole("button", { name, exact: true });
  const releaseWidth = () => states.getByRole("table").evaluate(({ parentElement: box }) =>
    box.scrollWidth - box.clientWidth);
  assert.equal(await releaseWidth(), 0, "all release columns fit at 320px");
  await expect(button("Previous")).toBeDisabled();
  await button("Next").press("Enter");
  await button("Hide date").press("Enter");
  await button("Loading").press("Enter");
  await toggle.click();
  await expect(states.getByRole("status")).toHaveText("正在加载发布文件…");
  await expect(button("下一页")).toHaveCount(0);
  await button("空状态").press("Enter");
  await expect(states.getByRole("status")).toHaveText("暂无发布记录");
  await button("数据").press("Enter");
  await expect(button("数据")).toHaveAttribute("aria-pressed", "true");
  await expect(states.getByRole("status")).toHaveText("第 2 页，共 3 页");
  await expect(states.locator("tbody tr").first()).toContainText("v0.6.7");
  await expect(states.getByRole("columnheader")).toHaveText(["版本", "状态", "大小"]);
  await button("显示日期").press("Enter");
  assert.equal(await releaseWidth(), 0, "all Chinese release columns fit at 320px");
  await button("隐藏大小").press("Enter");
  await button("下一页").press("Enter");
  await expect(button("下一页")).toBeDisabled();
  await expect(states.locator("tbody tr")).toHaveCount(1);
  await toggle.click();
  await expect(states.getByRole("columnheader")).toHaveText(["Version", "Status", "Published"]);
  await expect(states.getByRole("status")).toHaveText("Page 3 of 3");
  await expect(states.getByRole("cell", { name: "2026-10-14" })).toBeVisible();
  await page.evaluate(() => document.documentElement.style.fontSize = "200%");
  assert.ok(await states.evaluate((p) =>
    p.scrollWidth <= p.clientWidth && [...p.querySelectorAll("button")].every(
      (b) => b.scrollWidth <= b.clientWidth + 1 && b.scrollHeight <= b.clientHeight + 1)),
    "Keep whole pagination controls visible at double text");
  const releases = states.getByRole("table", { name: "Releases", exact: true });
  await expect(releases).toHaveAttribute("tabindex", "0");
  await releases.scrollIntoViewIfNeeded();
  await releases.focus();
  for (let i = 0; i < 10; i++) await page.keyboard.press("ArrowRight", { delay: 100 });
  await expect(releases.getByRole("cell", { name: "2026-10-14" })).toBeInViewport({ ratio: 0.99 });
  assert.equal(await page.evaluate(() => scrollX), 0);
  await page.setViewportSize(viewport);
}

async function checkTableLanguage(page) {
  await page.setViewportSize({ width: 320, height: 568 });
  const article = await visit(page, "/components/table?lang=zh");
  const preview = (module) => article.locator(`[data-example-module="${module}"] [data-site-example-preview]`);
  const invoices = preview("table_invoices");
  const metrics = preview("table_striped");
  const members = preview("table_status");
  await expect(invoices.getByRole("table")).toHaveAccessibleName("最近的发票");
  await expect(metrics.getByRole("table")).toHaveAccessibleName("区域性能指标");
  await expect(members.getByRole("table")).toHaveAccessibleName("团队成员");
  await expect(members.locator("tbody td:first-child")).toHaveText([
    /AL\s*Ada Lovelace/, /GH\s*Grace Hopper/, /MH\s*Margaret Hamilton/,
  ]);
  await expect(invoices.locator("tbody tr").first().locator("td")).toHaveText(["INV001", "已付款", "信用卡", "$250.00"]);
  await expect(metrics.getByRole("columnheader")).toHaveText(["区域", "可用率", "P95 延迟", "吞吐量"]);
  await expect(members.locator("tbody tr").nth(1)).toContainText("审核中");
  await expect(members.getByText("编译器负责人", { exact: true }).filter({ visible: true })).toHaveCount(1);
  const inspect = members.getByRole("button", { name: "查看 Grace Hopper" });
  await inspect.press("Enter");
  await expect(inspect).toBeFocused();
  await expect(members.getByRole("status")).toHaveText("已选成员：Grace Hopper");

  for (const lang of ["zh", "en"]) {
    if (lang === "en") await page.locator("[data-site-lang-toggle]").click();
    for (const [root, value] of [[invoices, "$750.00"], [metrics, "198 req/s"], [members, lang === "zh" ? "查看" : "Inspect"]]) {
      const table = root.getByRole("table");
      if (root === metrics) {
        const region = root.getByRole("region", { name: lang === "zh" ? "区域性能指标" : "Regional performance" });
        await expect(region).toHaveAttribute("tabindex", "0");
        await region.scrollIntoViewIfNeeded();
        await region.focus();
        await expect(region).toBeFocused();
        // WebKit coalesces key presses within a single animation frame.
        for (let i = 0; i < 4; i++) await page.keyboard.press("ArrowLeft", { delay: 100 });
        await expect.poll(() => region.evaluate((box) => box.scrollLeft)).toBe(0);
        for (let i = 0; i < 4; i++) await page.keyboard.press("ArrowRight", { delay: 100 });
        await expect.poll(() => region.evaluate((box) => box.scrollLeft)).toBeGreaterThan(0);
        await checkExampleOutline(region);
      } else {
        const overflow = await table.evaluate(({ parentElement: box }) => box.scrollWidth - box.clientWidth);
        assert.equal(overflow, 0, lang + " amounts and member actions fit without scrolling");
      }
      const last = table.locator("td").last();
      await expect(last).toHaveText(value);
      if (root !== metrics) await last.scrollIntoViewIfNeeded();
      await expect(last).toBeInViewport({ ratio: 0.99 });
      assert.ok(await root.evaluate((node) => node.scrollWidth <= node.clientWidth));
    }
    assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
  }
  await expect(members.getByRole("status")).toHaveText("Selected member: Grace Hopper");
  await members.getByRole("button", { name: "Inspect Margaret Hamilton" }).press("Enter");
  await expect(members.getByRole("status")).toHaveText("Selected member: Margaret Hamilton");
  await page.setViewportSize(viewport);
  await expect(members.getByRole("cell", { name: "Compiler Lead", exact: true })).toBeVisible();
}

async function checkDisplayPreviews(page) {
  for (const slug of ["mockup", "radial-progress", "typography"]) {
    const article = await visit(page, "/components/" + slug + "?lang=en");
    const views = article.locator("[data-site-example-preview]");
    for (const lang of ["en", "zh"]) {
      const zh = lang === "zh";
      if (zh) await page.locator("[data-site-lang-toggle]").click();
      await expect(views.locator('[lang="' + lang + '"]')).toHaveCount(slug === "mockup" ? 2 : 1);
      if (slug === "radial-progress") {
        await article.locator("[data-site-density-controls] button").last().click();
        const ring = views.getByRole("progressbar", { name: zh ? "上传进度" : "Upload progress" });
        const tasks = views.getByRole("progressbar", { name: zh ? "已完成任务" : "Tasks done" });
        const buttons = views.getByRole("button");
        await expect(ring).toHaveAttribute("aria-valuenow", "60");
        for (const [i, value] of [40, 20, 0, 20, 40, 60, 80, 100].entries()) {
          await (i < 3 ? buttons.first() : buttons.last()).click();
          await expect(ring).toHaveAttribute("aria-valuenow", String(value));
          await expect(ring).toHaveText(value + "%");
          await expect(tasks).toContainText(value / 20 + "/5");
          await expect(tasks).toHaveAttribute("aria-valuetext", zh ? `已完成 ${value / 20} 项，共 5 项` : `${value / 20} of 5 tasks`);
          if (value === 0) await expect(buttons.first()).toBeDisabled();
        }
        await expect(buttons.last()).toBeDisabled();
        const strokes = views.locator("circle:last-child");
        await expect(strokes).toHaveCount(5);
        for (const motion of ["off", "reduce", "on"]) {
          await page.emulateMedia({ reducedMotion: motion === "reduce" ? "reduce" : "no-preference" });
          await views.evaluate((el, m) => el.dataset.dxuiMotion = m, motion);
          for (const stroke of await strokes.all()) {
            await expect(stroke).toHaveCSS("transition-property", motion === "on" ? "stroke-dashoffset" : "none");
          }
        }
        await page.emulateMedia({ reducedMotion: null });
        await views.evaluate((el) => delete el.dataset.dxuiMotion);
        await buttons.first().click();
        await buttons.first().click();
      } else if (slug === "typography") {
        await expect(views.locator("h2")).toHaveText(zh ? "港口漫步" : "Harbor walk");
      } else {
        await expect(views.last()).toContainText(zh ? "已连接" : "Connected");
      }
      for (const width of [1366, 320]) {
        await page.setViewportSize({ width, height: 800 });
        for (const size of ["100%", "200%"]) {
          await page.evaluate((s) => document.documentElement.style.fontSize = s, size);
          for (const view of await views.all()) {
            assert.deepEqual(await view.evaluate(previewTextOverflow), [], slug + " " + lang + " " + width + " " + size);
          }
        }
      }
      if (slug === "mockup") {
        const terminal = views.getByRole("region", { name: zh ? "预览命令" : "Preview commands" });
        await terminal.scrollIntoViewIfNeeded();
        await terminal.evaluate((el) => el.scrollLeft = 0);
        // An instantaneous press also fails to scroll a plain div on WebKit.
        await terminal.press("ArrowRight", { delay: 100 });
        await expect.poll(() => terminal.evaluate((el) => el.scrollLeft)).toBeGreaterThan(0);
        const line = terminal.locator('[data-highlight="true"]');
        assert.ok(await line.evaluate((el) => el.offsetWidth >= el.parentElement.scrollWidth - 1));
      }
      await page.evaluate(() => document.documentElement.style.fontSize = "");
    }
    await page.locator("[data-site-lang-toggle]").click();
  }
  await page.setViewportSize(viewport);
}

async function checkMessageReflow(page) {
  for (const slug of ["message", "bubble"]) {
    const article = await visit(page, `/components/${slug}?lang=en`);
    const previews = article.locator("[data-site-example-preview]");
    const toggle = page.locator("[data-site-lang-toggle]");
    for (const lang of ["en", "zh"]) {
      const zh = lang === "zh";
      if (zh) await toggle.click();
      await expect(previews.locator(`[lang="${lang}"]`)).toHaveCount(slug === "message" ? 1 : 2);
      if (slug === "message") {
        await expect(previews.locator("time")).toHaveText(["10:02", "10:04"]);
        await expect(previews).toContainText(zh ? "已读" : "Read");
      } else {
        await expect(previews.first()).toContainText(zh ? "发送失败" : "Not sent");
        await expect(previews.last().locator('[data-side="top"]')).toHaveText(zh ? "小林已置顶" : "Pinned by Lin");
        await expect(previews.last().locator('[data-side="bottom"]')).toHaveCount(2);
      }
      for (const width of [1366, 320]) {
        await page.setViewportSize({ width, height: 760 });
        for (const size of ["100%", "200%"]) {
          await page.evaluate((s) => document.documentElement.style.fontSize = s, size);
          for (const view of await previews.all()) {
            assert.deepEqual(await view.evaluate(messageOverflow), [], `${slug} ${lang} ${width} ${size}`);
          }
        }
      }
    }
    await toggle.click();
    await page.evaluate(() => document.documentElement.style.fontSize = "");
  }
  await page.setViewportSize(viewport);
}

async function checkNavbarAndFooter(page) {
  const macWebKit = process.platform === "darwin" && page.context().browser().browserType() === webkit;
  for (const slug of ["navbar", "footer"]) {
    const article = await visit(page, `/components/${slug}?lang=en`);
    const previews = article.locator("[data-site-example-preview]");
    await expect(previews).toHaveCount(3);
    const [first, second, third] = await previews.all();
    const toggle = page.locator("[data-site-lang-toggle]");
    const input = previews.locator("input");
    const check = async (lang) => {
      for (const width of [1366, 320]) {
        await page.setViewportSize({ width, height: 760 });
        for (const size of ["100%", "200%"]) {
          await page.evaluate((s) => document.documentElement.style.fontSize = s, size);
          for (const view of [first, second, third]) {
            assert.deepEqual(await view.evaluate(navigationOverflow), [], `${slug} ${lang} ${width} ${size}`);
          }
        }
      }
      for (const link of await previews.getByRole("link").all()) {
        const url = new URL(await link.getAttribute("href"));
        assert.equal(url.origin, "https://ui.dioxuspress.dev");
        assert.equal(url.searchParams.get("lang"), lang);
        assert.ok(routes.some(({ path }) => path === url.pathname), url.href);
      }
    };
    await check("en");
    if (slug === "navbar") {
      await expect(first.getByRole("link")).toHaveText(["Install", "Themes", "Blocks"]);
      await first.getByRole("link").first().focus();
      for (const link of (await first.getByRole("link").all()).slice(1)) {
        await page.keyboard.press(macWebKit ? "Alt+Tab" : "Tab");
        await expect(link).toBeFocused();
      }
      await page.keyboard.press(macWebKit ? "Alt+Tab" : "Tab");
      await expect(first.getByRole("button", { name: "Pin" })).toBeFocused();
      await page.keyboard.press("Enter");
      await third.getByRole("button", { name: "More" }).press("Enter");
      await expect(third.getByRole("navigation").getByRole("link")).toHaveText(["Dialog", "Tabs"]);
      await third.getByRole("button", { name: "Follow" }).press("Space");
      await input.fill("xyz");
      await expect(second.getByRole("status")).toHaveText("No matches");
      await input.fill("CaRd");
      await expect(second.getByRole("link")).toHaveText("Card");
    } else {
      await expect(first.getByRole("link")).toHaveCount(7);
      await expect(second.getByRole("link")).toHaveCount(4);
      await expect(third.getByRole("link")).toHaveCount(5);
      await input.press("Enter");
      await expect(input).toBeFocused();
      await expect(third.getByRole("status")).toBeEmpty();
      await input.fill("invalid");
      await third.getByRole("button").press("Enter");
      await expect(input).toBeFocused();
      await expect(third.getByRole("status")).toBeEmpty();
      await input.fill("ada@example.org");
      await input.press("Enter");
      await expect(third.getByRole("status")).toContainText("No email sent");
    }
    await check("en");
    // Switch in place without first moving focus to the language button.
    await toggle.evaluate((el) => el.click());
    await expect(page.locator("html")).toHaveAttribute("lang", "zh-CN");
    await expect(input).toBeFocused();
    await expect(input).toHaveValue(slug === "navbar" ? "CaRd" : "ada@example.org");
    await check("zh");
    if (slug === "navbar") {
      await expect(first.getByRole("button")).toHaveText("取消固定");
      await expect(second.getByRole("link")).toHaveText("卡片");
      await expect(third.getByRole("button", { name: "收起" })).toHaveAttribute("aria-expanded", "true");
      await expect(third.getByRole("button", { name: "取消关注" })).toBeVisible();
      await input.fill("");
      await expect(second.getByRole("link")).toHaveText(["按钮", "卡片", "输入框"]);
    } else {
      await expect(first.getByRole("link").first()).toHaveText("导航栏");
      await expect(second.getByRole("link").last()).toHaveText("主题");
      await expect(third.getByRole("status")).toContainText("未发送邮件");
      await input.fill("new@example.org");
      await expect(third.getByRole("status")).toBeEmpty();
    }
    for (const touch of await article.locator("[data-site-density-controls] button:last-child").all()) {
      await touch.click();
      await expect(touch).toHaveAttribute("aria-pressed", "true");
    }
    assert.deepEqual((await input.evaluate(hitGrid)).misses, []);
    for (const action of await previews.getByRole("button").all()) {
      assert.deepEqual((await action.evaluate(hitGrid)).misses, []);
      await action.tap();
    }
    if (slug === "navbar") {
      await expect(first.getByRole("button")).toHaveText("固定");
      await expect(third.getByRole("button")).toHaveText(["更多", "关注"]);
      await expect(third.getByRole("navigation")).toHaveCount(0);
    } else {
      await expect(third.getByRole("status")).toContainText("未发送邮件");
    }
    await check("zh");
    await toggle.click();
    await page.evaluate(() => document.documentElement.style.fontSize = "");
  }
  await page.setViewportSize(viewport);
}

async function checkEmptyLanguage(page) {
  await page.setViewportSize({ width: 320, height: 568 });
  const article = await visit(page, "/components/empty?lang=en");
  const toggle = page.locator("[data-site-lang-toggle]");
  const preview = (module) => article.locator(`[data-example-module="${module}"] [data-site-example-preview]`);
  const projects = preview("empty_projects");
  const search = preview("empty_search");
  const permission = preview("empty_permission");
  const button = (view, name) => view.getByRole("button", { name, exact: true });
  const checkLayout = async () => {
    for (const size of ["100%", "200%"]) {
      await page.evaluate((value) => document.documentElement.style.fontSize = value, size);
      for (const view of [projects, search, permission]) {
        assert.deepEqual(await view.evaluate(emptyOverflow), [], `Empty at ${size}`);
      }
    }
  };
  await checkLayout();
  await button(projects, "Create project").press("Enter");
  await expect(projects.getByRole("status")).toContainText("Atlas");
  await button(search, "Clear filters").press("Enter");
  await expect(search.getByRole("status")).toHaveText("You can browse all components again.");
  await expect(search.getByText("Tag: forms")).toHaveCount(0);
  await expect(search.getByText("All tags")).toBeVisible();
  await expect(search.getByText("All statuses")).toBeVisible();
  await button(permission, "Request access").press("Enter");
  await expect(button(permission, "Cancel request")).toBeFocused();
  await checkLayout();
  await toggle.click();
  await expect(projects.getByRole("status")).toContainText("已创建示例项目 Atlas");
  await expect(search.getByRole("heading")).toHaveText("筛选已清除");
  await expect(search.getByText("标签：全部")).toBeVisible();
  await expect(search.getByText("状态：全部")).toBeVisible();
  await expect(search.getByRole("status")).toHaveText("可以重新浏览全部组件了。");
  await expect(permission.getByRole("status")).toContainText("已申请访问权限");
  await checkLayout();
  for (const [view, reset, action] of [
    [projects, "重置示例", "创建项目"],
    [search, "恢复示例查询", "清除筛选"],
    [permission, "取消申请", "申请访问"],
  ]) {
    await button(view, reset).press("Enter");
    await expect(button(view, action)).toBeFocused();
  }
  await expect(search.getByText("标签：表单")).toBeVisible();
  await expect(search.getByText("状态：测试版")).toBeVisible();
  await expect(search.getByRole("status")).toContainText("date-range-v3");
  await checkLayout();
  const targets = article.locator("[data-site-density-controls] button:last-child");
  await expect(targets).toHaveCount(3);
  for (const touch of await targets.all()) {
    await touch.click();
    await expect(touch).toHaveAttribute("aria-pressed", "true");
  }
  for (const view of [projects, search, permission]) {
    const action = view.getByRole("button");
    const initial = await action.innerText();
    for (let i = 0; i < 2; i++) {
      assert.deepEqual((await action.evaluate(hitGrid)).misses, []);
      await action.tap();
      if (i === 0) await expect(action).not.toHaveText(initial);
      else await expect(action).toHaveText(initial);
      // Check before hitGrid scrolls again. The sticky header can cover a
      // still-focused button when the filters above it disappear.
      assert.ok(await action.evaluate((el) => {
        const r = el.getBoundingClientRect();
        return el.contains(document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2));
      }), `${initial} moved out of reach`);
      assert.deepEqual(await view.evaluate(emptyOverflow), []);
    }
  }
  await toggle.click();
  await expect(projects.getByText("No projects yet")).toBeVisible();
  await expect(search.getByText("No matches", { exact: true })).toBeVisible();
  await expect(button(permission, "Request access")).toBeEnabled();
  await page.evaluate(() => document.documentElement.style.fontSize = "");
  await page.setViewportSize(viewport);
}

async function checkTextFieldVisibility(page) {
  const tab = process.platform === "darwin" && page.context().browser().browserType() === webkit
    ? "Alt+Tab" : "Tab";
  await page.setViewportSize({ width: 320, height: 568 });
  for (const [slug, module, count] of [["textarea", "textarea_basic", 3], ["input", "input_states", 4]]) {
    const article = await visit(page, "/components/" + slug + "?lang=zh");
    const card = article.locator(`[data-example-module="${module}"]`);
    await card.locator("[data-site-density-controls] button").last().click();
    await page.evaluate(() => document.documentElement.style.fontSize = "200%");
    const fields = card.locator("[data-site-example-preview] :is(input, textarea):enabled");
    await expect(fields).toHaveCount(count);
    const stops = await fields.all();
    await stops[0].press("ArrowLeft");
    await stops[0].evaluate((el) => el.scrollIntoView({ block: "center", behavior: "instant" }));
    // Only center the starting point. Check the actual Tab scroll before any hit test.
    const path = stops.slice(1).concat(stops.slice(0, -1).reverse());
    for (const [index, field] of path.entries()) {
      await page.keyboard.press(index < count - 1 ? tab : "Shift+" + tab);
      await expect(field).toBeFocused();
      await expect.poll(() => field.evaluate((el) => {
        const header = document.querySelector("[data-site-root] > header").getBoundingClientRect();
        const box = el.getBoundingClientRect();
        return Math.min(box.top - header.bottom, innerHeight - box.bottom);
      }), { message: `${slug} Tab stop ${index + 1} needs room for the outline` }).toBeGreaterThanOrEqual(4);
    }
  }
  await page.evaluate(() => document.documentElement.style.removeProperty("font-size"));
  await page.setViewportSize(viewport);
}

async function checkTextareaLanguage(page) {
  await page.setViewportSize({ width: 320, height: 568 });
  const article = await visit(page, "/components/textarea?lang=en");
  const toggle = page.locator("[data-site-lang-toggle]");
  const form = article.locator('[data-example-module="textarea_form"] [data-site-example-preview]');
  const note = form.getByRole("textbox");
  const submit = form.getByRole("button", { name: "Submit feedback" });
  const receipt = form.getByRole("status");
  await expect(receipt).toBeEmpty();
  await expect(receipt).toHaveCSS("position", "absolute");
  for (const draft of ["abcd", "测试字符", "   ", "abcdefghijk", "汉".repeat(11), "  文𠮷123456789  "]) {
    await note.fill(draft);
    await submit.press("Enter");
    await expect(note).toHaveAttribute("aria-invalid", "true");
    await expect(note).toHaveValue(draft);
    await expect(receipt).toBeEmpty();
  }
  const message = article.getByLabel("Message", { exact: true });
  await article.getByLabel("Soft compact note").fill("draft");
  await article.getByLabel("Ghost large editor").fill("笔记");
  await message.fill("𠮷".repeat(140));
  await expect(message).toHaveAttribute("aria-invalid", "false");
  await message.press("ArrowLeft");
  await checkExampleRing(message);
  await message.fill("𠮷".repeat(140) + "文");
  await expect(message).toHaveAttribute("aria-invalid", "true");
  await checkFieldFocus(article.locator('[data-example-module="textarea_basic"] [data-site-example-preview]'), 3);
  await toggle.click();
  await expect(article.getByLabel("留言", { exact: true })).toHaveAccessibleDescription("141 / 140");
  await expect(article.getByLabel("简短备注")).toHaveValue("draft");
  await expect(article.getByLabel("编辑区")).toHaveValue("笔记");
  await expect(note).toHaveAccessibleName("版本反馈");
  await expect(note).toHaveValue("  文𠮷123456789  ");
  await expect(note).toHaveAccessibleDescription(/至少输入 12 个字符/);
  const send = form.getByRole("button", { name: "提交反馈" });
  // VoiceOver missed receipts when the live region mounted with the message.
  const region = await receipt.evaluateHandle((node) => node);
  for (const text of ["abcdefghijkl", "汉".repeat(12), "文𠮷1234567890", "x".repeat(100)]) {
    await note.fill("  " + text + "\n");
    await expect(receipt).toBeEmpty();
    await expect(note).toHaveAttribute("aria-invalid", "false");
    await send.press("Enter");
    await expect(send).toBeFocused();
    await expect(note).toHaveValue("");
    await expect(receipt).toHaveText("已提交：“" + text + "”");
    assert.ok(await receipt.evaluate((node, original) => node === original, region));
    assert.ok(await form.evaluate((node) => node.scrollWidth <= node.clientWidth));
  }
  await region.dispose();
  await send.press("Enter");
  await expect(receipt).toBeEmpty();
  let draft;
  for (const index of [1, 2, 3]) {
    await form.getByRole("button", { name: "示例 " + index }).press("Enter");
    await expect(note).toHaveValue(/\p{Script=Han}/u);
    draft = await note.inputValue();
    await send.press("Enter");
    await expect(receipt).toContainText(draft);
  }
  await toggle.click();
  await expect(receipt).toHaveText('Sent: "' + draft + '"');
  await form.getByRole("button", { name: "Preset 1" }).press("Enter");
  await expect(receipt).toBeEmpty();
  await form.getByRole("button", { name: "Clear" }).press("Enter");
  await expect(note).toHaveValue("");
  await expect(note).toHaveAttribute("aria-invalid", "false");
  await page.setViewportSize(viewport);
}

async function checkInputLanguage(page) {
  await page.setViewportSize({ width: 320, height: 568 });
  const article = await visit(page, "/components/input?lang=en");
  const toggle = page.locator("[data-site-lang-toggle]");
  const work = article.locator("#input-validation-email");
  await checkFieldFocus(article.locator('[data-example-module="input_states"] [data-site-example-preview]'), 4);
  const check = async (valid, hint) => {
    assert.equal(await work.evaluate((el) => el.validity.valid), valid, await work.inputValue());
    await expect(work).toHaveAttribute("aria-invalid", String(!valid));
    await expect(work).toHaveAccessibleDescription(hint);
  };
  for (const address of ["@a.b", "a@b.c@d", "ada@dioxuspress", "a@b..c", "a@-b.dev", "a b@x.dev"]) {
    await work.fill(address);
    await check(false, /ada@dioxuspress.dev/);
  }
  await work.fill("ada+demo@docs.example.org");
  await check(true, /valid format/i);
  const search = article.locator("#input-icons-search");
  const key = article.locator("#input-icons-secret");
  await article.getByLabel("Document title", { exact: false }).fill("Design 笔记");
  await search.fill("菜单");
  await key.fill("sample-key");
  await expect(key).toHaveAttribute("type", "password");
  const reveal = article.getByRole("button", { name: "Show API key" });
  await reveal.press("Enter");
  await expect(key).toHaveAttribute("type", "text");
  await toggle.click();
  await expect(article.getByLabel("文档标题")).toHaveValue("Design 笔记");
  await expect(article.getByLabel("已禁用")).toBeDisabled();
  await expect(search).toHaveAccessibleName("快速搜索");
  await expect(search).toHaveValue("菜单");
  await expect(key).toHaveValue("sample-key");
  await expect(key).toHaveAttribute("type", "text");
  await article.getByRole("button", { name: "隐藏 API 密钥" }).press("Space");
  await expect(article.getByRole("button", { name: "显示 API 密钥" })).toBeFocused();
  await expect(key).toHaveAttribute("type", "password");
  await expect(work).toHaveAccessibleName("工作邮箱");
  await expect(work).toHaveValue("ada+demo@docs.example.org");
  await check(true, /格式正确/);
  await work.clear();
  await check(true, /选填/);
  await work.fill("ada@dioxuspress");
  await check(false, /完整域名/);
  await toggle.click();
  await expect(work).toHaveValue("ada@dioxuspress");
  await check(false, /full domain/);
  await expect(key).toHaveValue("sample-key");
  await page.setViewportSize(viewport);
}

async function checkHover3dExamples(page) {
  await page.setViewportSize({ width: 320, height: 720 });
  const article = await visit(page, "/components/hover-3d?lang=en");
  const cards = article.locator("[data-site-example-preview] [data-hover-3d-active]");
  const toggle = page.locator("[data-site-lang-toggle]");
  const checkBounds = async () => {
    const failures = await article.evaluate((root) => {
      const nodes = [document.documentElement, ...root.querySelectorAll(
        "[data-site-example-preview], [data-hover-3d-active] > div, [data-hover-3d-active] p"
      )];
      return nodes.filter((el) => el.scrollWidth > el.clientWidth + 1)
        .map((el) => [el.tagName, el.scrollWidth, el.clientWidth]);
    });
    assert.deepEqual(failures, [], "Keep tilted cards and their text inside the preview");
  };
  await expect(cards).toHaveCount(4);
  await checkBounds();
  expect(await cards.evaluateAll((nodes) => nodes.every((card) => {
    const surface = card.firstElementChild;
    return getComputedStyle(surface).borderRadius === getComputedStyle(surface.firstElementChild).borderRadius;
  }))).toBe(true);
  await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
  await checkBounds();
  await expect(cards).toContainText(["Tilt test", "Subtle", "Default", "Strong"]);
  await toggle.click();
  await expect(cards).toContainText(["试试倾斜", "轻微", "默认", "强烈"]);
  await checkBounds();
  await cards.first().tap();
  await expect(cards.first()).toHaveAttribute("data-hover-3d-active", "false");
  for (const [index, angle] of [10, 5, 10, 15].entries()) {
    const card = cards.nth(index);
    if (index) await expect(card).toContainText(`${angle}°`);
    await card.evaluate((el) => el.scrollIntoView({ block: "center", behavior: "instant" }));
    const box = await card.boundingBox();
    await page.mouse.move(box.x + box.width / 6, box.y + box.height / 6);
    const surface = card.locator(":scope > div").first();
    await expect.poll(() => surface.evaluate((el) => el.style.getPropertyValue("--dxui-tilt")))
      .toContain(`rotateX(${angle}deg) rotateY(-${angle}deg)`);
    await surface.evaluate((el) => Promise.all(el.getAnimations().map((effect) => effect.finished)));
    await checkBounds();
    await page.mouse.move(0, 0);
    await expect(card).toHaveAttribute("data-hover-3d-active", "false");
  }
  await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
  await toggle.click();
  await expect(cards.first()).toContainText("Tilt test");
  await page.setViewportSize(viewport);
  const tops = await cards.evaluateAll((els) => els.slice(1).map((el) => el.getBoundingClientRect().top));
  assert.equal(new Set(tops).size, 1, "Compare all three angles side by side on desktop");
}

async function checkCardSurfaces(page) {
  await page.setViewportSize({ width: 768, height: 800 });
  const article = await visit(page, "/components/card?lang=en");
  const side = article.locator('[data-layout="side"]');
  // A wide viewport can still have a narrow card inside a two-column grid.
  for (const width of [201, 383, 384, 548]) {
    for (const dir of ["ltr", "rtl"]) {
      assert.ok(await side.evaluate((card, { width, dir }) => {
        card.dir = dir;
        card.style.width = width + 2 + "px";
        const [media, body] = card.children;
        const stacked = media.getBoundingClientRect().bottom <= body.getBoundingClientRect().top;
        return stacked === (width < 384) && media.clientWidth === (stacked ? width : 192) &&
          card.scrollWidth === card.clientWidth && body.scrollWidth === body.clientWidth;
      }, { width, dir }), `Side card at ${width}px, ${dir}`);
    }
  }
  assert.ok(await side.evaluate((card) => {
    card.removeAttribute("style");
    const row = document.createElement("div");
    row.style.display = "flex";
    card.before(row);
    const copy = card.cloneNode(true);
    row.append(copy);
    const fits = copy.clientWidth > 0 && copy.scrollWidth === copy.clientWidth;
    row.remove();
    return fits;
  }), "Side cards need a width in a flex row");
  // lowContrastText follows ancestor backgrounds. Model the sibling
  // scrim over the two extreme image colors for each theme.
  await article.evaluate((article, themes) => {
    const overlay = article.querySelector('[data-layout="image-full"]');
    const primary = article.querySelector('[data-variant="primary"][data-layout]');
    for (const theme of themes) {
      const sample = document.createElement("div");
      if (theme === "dark") sample.className = "dark";
      else if (theme !== "light") sample.dataset.theme = theme;
      article.append(sample);
      sample.append(primary.cloneNode(true));
      for (const color of ["black", "white"]) {
        const card = overlay.cloneNode(true);
        sample.append(card);
        card.style.backgroundColor = color;
        card.lastElementChild.style.backgroundColor =
          getComputedStyle(card.querySelector("figure > div")).backgroundColor;
      }
    }
  }, ["light", "dark", ...presets]);
  assert.deepEqual(await page.evaluate(lowContrastText), []);
  await page.setViewportSize(viewport);
}

async function checkCardExamples(page) {
  await page.setViewportSize({ width: 320, height: 740 });
  const article = await visit(page, "/components/card?lang=en");
  const previews = article.locator("[data-site-example-preview]");
  const [form, variants, prints] = await previews.all();
  const input = form.getByRole("textbox");
  const actions = form.getByRole("button");
  const dashed = variants.getByRole("button").nth(1);
  const cover = prints.getByRole("button").last();
  const narrow = async () => {
    await page.evaluate(() => document.documentElement.style.fontSize = "200%");
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 320);
    assert.ok(await input.evaluate((el) => el.clientWidth >= 140));
    assert.ok(await previews.evaluateAll((views) => views.every((view) =>
      view.scrollWidth <= view.clientWidth && [...view.querySelectorAll("button,[data-layout]")].every(
        (el) => el.scrollWidth <= el.clientWidth + 1 && el.scrollHeight <= el.clientHeight + 1,
      ))));
  };
  await narrow();
  const artwork = prints.locator("figure").first();
  assert.ok(await artwork.evaluate((el) => el.clientHeight < el.clientWidth), "Keep the print landscape");
  await expect(input).toHaveAccessibleName("Project name");
  await input.fill("   ");
  await expect(actions.last()).toBeDisabled();
  await input.fill("  Atlas  ");
  const macWebKit = process.platform === "darwin" && page.context().browser().browserType() === webkit;
  for (const button of await actions.all()) {
    await page.keyboard.press(macWebKit ? "Alt+Tab" : "Tab");
    await expect(button).toBeFocused();
  }
  await page.keyboard.press("Enter");
  await expect(form.getByRole("status")).toContainText("Saved");
  await expect(input).toHaveValue("Atlas");
  await input.fill("x".repeat(45));
  await dashed.press("Space");
  await expect(variants.getByRole("status")).toContainText("CardVariant::Dash");
  await cover.tap();
  await expect(cover).toHaveAttribute("aria-pressed", "true");
  await checkTouchTargets(article, 11, "input, button:enabled");
  await page.locator("[data-site-lang-toggle]").click();
  await expect(input).toHaveAccessibleName("项目名称");
  await expect(input).toHaveValue("x".repeat(45));
  await expect(dashed).toHaveAttribute("aria-pressed", "true");
  await expect(dashed).toHaveAccessibleName(/虚线/);
  await expect(dashed).toHaveAccessibleName(new RegExp((await dashed.innerText()).trim()));
  await expect(cover).toHaveAccessibleName(/收藏.*月/);
  await expect(prints.getByRole("status")).toContainText("1 / 4");
  await narrow();
  await form.getByRole("button", { name: "还原" }).click();
  await expect(input).toHaveValue("Atlas");
  await cover.press("Enter");
  await expect(prints.getByRole("status")).toContainText("0 / 4");
  await input.fill("山海图集");
  await input.press("Enter");
  await expect(form.getByRole("status")).toContainText("已保存");
  await page.setViewportSize(viewport);
}

async function checkCardHover(page) {
  const article = await visit(page, "/components/card?lang=en");
  const previews = article.locator("[data-site-example-preview]");
  const save = previews.nth(0).getByRole("button").last();
  const choose = previews.nth(1).getByRole("button").first();
  const prints = previews.nth(2).getByRole("button");
  await choose.press("Space");
  await prints.first().press("Space");
  await page.mouse.move(0, 0);
  for (const [theme, button] of [["autumn", prints.last()], ["abyss", save],
    ["winter", choose], ["winter", prints.first()]]) {
    await button.evaluate((el, name) => el.closest("[data-site-example-preview]").dataset.theme = name, theme);
    await settle(page);
    const fill = await button.evaluate((el) => getComputedStyle(el).backgroundColor);
    await button.hover();
    await settle(page);
    assert.equal(await button.evaluate((el) => getComputedStyle(el).backgroundColor), fill, theme);
    await expect(button).toHaveCSS("text-decoration-line", "underline");
  }
}

async function checkTimelineLayout(page) {
  const article = await visit(page, "/components/timeline?lang=en");
  const lists = article.locator("[data-site-example-preview] ol");
  await expect(lists).toHaveCount(4);
  const dates = lists.locator("time");
  const measure = (nodes, { size, dir, narrow }) => {
    document.documentElement.style.fontSize = size;
    const issues = [];
    if (document.documentElement.scrollWidth > innerWidth) issues.push("page overflow");
    for (const list of nodes) {
      list.dir = dir;
      const row = !narrow && list.dataset.orientation === "horizontal";
      const preview = list.closest("[data-site-example-preview]");
      if (preview.scrollWidth > preview.clientWidth + 1) issues.push("preview overflow");
      let axis;
      for (const item of list.children) {
        const time = item.querySelector("time").getBoundingClientRect();
        const marker = item.querySelector('[aria-hidden="true"]');
        const dot = marker.firstElementChild.getBoundingClientRect();
        if ((getComputedStyle(marker, "::before").visibility === "hidden") !== !item.previousElementSibling ||
            (getComputedStyle(marker, "::after").visibility === "hidden") !== !item.nextElementSibling) {
          issues.push("unexpected connector end");
        }
        const center = row ? dot.top + dot.height / 2 : dot.left + dot.width / 2;
        axis ??= center;
        const content = item.lastElementChild;
        const text = content.getBoundingClientRect();
        if (Math.abs(center - axis) > 1) issues.push("marker drift");
        if (text.width < 64 || content.scrollWidth > text.width + 1 ||
            (narrow && (time.bottom > text.top + 1 || Math.abs(time.left - text.left) > 1)) ||
            (row && (time.bottom > dot.top || text.top < dot.bottom)) ||
            (!narrow && !row && (dir === "ltr" ? time.right > dot.left : time.left < dot.right))) {
          issues.push(item.textContent);
        }
      }
    }
    return issues;
  };
  await expect(dates).toHaveCount(13);
  const expected = [
    "2026-09-12", "2026-09-28", "2026-10-05", "2026-07", "2026-08", "2026-09", "2026-10",
    "2026-11-10", "2026-11-18", "2026-11-24", "09:14", "09:18", "09:25",
  ];
  for (const zh of [true, false]) {
    await page.locator("[data-site-lang-toggle]").tap();
    const names = zh ? ["手册发布记录", "项目里程碑", "地图更新", "部署日志"] :
      ["Guide releases", "Project milestones", "Map updates", "Deployment log"];
    for (const [index, name] of names.entries()) {
      await expect(lists.nth(index)).toHaveAccessibleName(name);
    }
    await expect(lists).toContainText(zh ? ["初稿", "发布", "等高线", "测试通过"] :
      ["First draft", "Ship", "Contours", "Tests passed"]);
    await expect(lists.nth(1).locator("time")).toHaveText(zh ? ["7月", "8月", "9月", "10月"] :
      ["Jul", "Aug", "Sep", "Oct"]);
    assert.deepEqual(await dates.evaluateAll((nodes) => nodes.map((el) => el.dateTime)), expected);

    for (const [width, size] of [[320, "100%"], [320, "200%"], [viewport.width, "100%"]]) {
      await page.setViewportSize({ width, height: 720 });
      for (const dir of ["ltr", "rtl"]) {
        const failures = await lists.evaluateAll(measure, { size, dir, narrow: width === 320 });
        assert.deepEqual(failures, [], `Timeline ${zh ? "zh" : "en"} at ${width}px, ${size}, ${dir}`);
      }
    }
  }
  // A wrapped date should not push only its own marker down.
  const horizontal = article.locator('[data-site-example-preview] ol[data-orientation="horizontal"]');
  assert.ok(await horizontal.evaluate((list) => {
    list.querySelector("time").textContent = "Wednesday, September 29, 2027";
    list.style.width = "24em";
    const markers = [...list.querySelectorAll('[aria-hidden="true"] > span')];
    return new Set(markers.map((marker) => marker.offsetTop)).size === 1;
  }), "Align the horizontal track under a wrapped date");
  await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
}

async function checkScrollAreaExample(page) {
  await page.setViewportSize({ width: 320, height: 720 });
  const article = await visit(page, "/components/scroll-area?lang=en");
  const preview = article.locator("[data-site-example-preview]");
  const view = preview.getByRole("region");
  const rows = view.getByRole("listitem");
  const toggle = page.locator("[data-site-lang-toggle]");
  await expect(view).toHaveAccessibleName("Versions");
  await expect(rows).toHaveCount(30);
  await expect(rows.first()).toHaveText("v0.30.0");
  await expect(rows.last()).toHaveText("v0.1.0");
  for (const size of ["100%", "200%"]) {
    await page.evaluate((size) => { document.documentElement.style.fontSize = size; }, size);
    await preview.locator("..").focus();
    await page.keyboard.press("Tab");
    await expect(view).toBeFocused();
    assert.ok(await view.evaluate((el) => el.matches(":focus-visible") &&
      getComputedStyle(el).boxShadow.includes("inset")));
    await view.evaluate((el) => el.scrollIntoView({ block: "center", behavior: "instant" }));
    const top = await page.evaluate(() => scrollY);
    await page.keyboard.press("PageDown");
    // End can be lost in the last frame of a native PageDown scroll.
    let previous = 0;
    await expect.poll(async () => {
      const offset = await view.evaluate((el) => el.scrollTop);
      const settled = offset > 0 && offset === previous;
      previous = offset;
      return settled;
    }).toBe(true);
    await page.keyboard.press("End");
    await expect(rows.last()).toBeInViewport({ ratio: 1 });
    assert.equal(await page.evaluate(() => scrollY), top);
    const end = await view.evaluate((el) => el.scrollTop);
    for (const name of ["版本标签", "Versions"]) {
      await toggle.click();
      await expect(view).toHaveAccessibleName(name);
      await expect(preview.getByText(name, { exact: true })).toBeVisible();
      assert.equal(await view.evaluate((el) => el.scrollTop), end);
      assert.ok(await view.evaluate((el) => document.documentElement.scrollWidth <= innerWidth &&
        el.scrollWidth === el.clientWidth && el.scrollHeight > el.clientHeight), name + " at " + size);
    }
    await view.press("Home");
    await expect.poll(() => view.evaluate((el) => el.scrollTop)).toBe(0);
  }
  if (page.context().browser().browserType().name() === "chromium") {
    await page.emulateMedia({ forcedColors: "active" });
    await expect(view).toHaveCSS("outline-style", "solid");
    await expect(view).toHaveCSS("outline-offset", "-2px");
    await page.emulateMedia({ forcedColors: "none" });
  }
  await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
}

async function checkTabsLanguage(page) {
  await page.setViewportSize({ width: 320, height: 568 });
  const article = await visit(page, "/components/tabs?lang=en");
  const toggle = page.locator("[data-site-lang-toggle]");
  const preview = (module) => article.locator(`[data-example-module="${module}"] [data-site-example-preview]`);
  const account = preview("tabs_account");
  const vertical = preview("tabs_vertical");
  const repo = preview("tabs_underline");
  const tab = (view, name) => view.getByRole("tab", { name, exact: true });
  const checkBounds = async () => {
    const overflow = await article.evaluate((root) => {
      const nodes = [document.documentElement, ...root.querySelectorAll(
        '[data-site-example-preview], [role="tablist"], [role="tab"]'
      )];
      return nodes.filter((el) => el.scrollWidth > el.clientWidth + 1 ||
        (el.matches('[role="tablist"], [role="tab"]') && el.scrollHeight > el.clientHeight + 1)
      ).map((el) => [el.ariaLabel || el.tagName, el.scrollWidth, el.clientWidth]);
    });
    assert.deepEqual(overflow, [], "Keep each tab inside its list and preview");
  };
  const oneRow = async () => {
    for (const list of await article.locator('[data-site-example-preview] [aria-orientation="horizontal"]').all()) {
      const rows = await list.getByRole("tab").evaluateAll((nodes) => nodes.map((node) => node.offsetTop));
      assert.equal(new Set(rows).size, 1, await list.getAttribute("aria-label"));
    }
  };
  await oneRow();
  await checkTouchTargets(article, 10, '[role="tab"]:enabled');
  await oneRow();
  await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
  await checkBounds();
  await checkTouchTargets(article, 10, '[role="tab"]:enabled');
  await expect(account.locator('[role="tab"][tabindex="0"]')).toHaveCount(1);
  await expect(tab(account, "Billing")).toBeDisabled();
  const broken = await article.locator('[data-site-example-preview] [role="tab"]').evaluateAll((tabs) =>
    tabs.filter((el) => document.getElementById(el.getAttribute("aria-controls"))?.getAttribute("aria-labelledby") !== el.id)
      .map((el) => el.textContent));
  assert.deepEqual(broken, [], "Every trigger needs a matching panel, including disabled tabs");
  const rows = await account.getByRole("tab").evaluateAll((tabs) => tabs.map((el) => el.offsetTop));
  assert.ok(rows[1] > rows[0], "Move to Password on the next row");
  await account.getByLabel("Name").fill("Ada 张");
  await tab(account, "Account").press("ArrowRight");
  const password = tab(account, "Password");
  await expect(password).toBeFocused();
  const panelId = await password.getAttribute("aria-controls");
  await password.press("Tab");
  await expect(account.getByRole("tabpanel")).toBeFocused();
  await account.getByLabel("New password").fill("sample-pass");
  await tab(vertical, "General").press("ArrowDown");
  await expect(tab(vertical, "Security")).toBeFocused();
  await tab(repo, "Overview").press("End");
  await expect(tab(repo, "Releases")).toBeFocused();
  await expect(tab(repo, "Releases")).toHaveCSS("border-bottom-width", "2px");
  await expect(tab(repo, "Releases")).not.toHaveCSS("border-bottom-color", "rgba(0, 0, 0, 0)");
  await expect(repo.getByRole("tabpanel", { name: "Releases" })).toContainText("Atlas");
  await tab(repo, "Preview").press("ArrowRight");
  await expect(repo.locator("code")).toHaveText('Badge { "Beta" }');
  await toggle.click();
  await expect(account.getByRole("tablist", { name: "设置", exact: true })).toBeVisible();
  await expect(tab(account, "账单")).toBeDisabled();
  await expect(tab(account, "密码")).toHaveAttribute("aria-controls", panelId);
  await checkBounds();
  await checkTouchTargets(article, 10, '[role="tab"]:enabled');
  await expect(account.getByRole("tabpanel")).toHaveAttribute("id", panelId);
  await expect(account.getByLabel("新密码")).toHaveValue("sample-pass");
  await tab(account, "密码").press("ArrowRight");
  await expect(tab(account, "账户")).toBeFocused();
  await expect(account.getByLabel("姓名")).toHaveValue("Ada 张");
  await expect(tab(vertical, "安全")).toHaveAttribute("aria-selected", "true");
  await tab(vertical, "安全").press("ArrowDown");
  await expect(tab(vertical, "API 令牌")).toBeFocused();
  await expect(vertical.getByRole("tabpanel")).toContainText("自动部署");
  await expect(repo.getByRole("tabpanel", { name: "版本" })).toContainText("Atlas");
  await expect(repo.locator("code")).toHaveText('Badge { "测试版" }');
  await tab(repo, "预览").press("Enter");
  await expect(repo.getByText("测试版", { exact: true })).toBeVisible();
  await tab(repo, "概览").press("ArrowRight");
  await expect(repo.getByRole("tabpanel", { name: /问题/ })).toContainText("3 个");
  await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
  await oneRow();
  await checkTouchTargets(article, 10, '[role="tab"]:enabled');
  await toggle.click();
  await expect(repo.getByRole("tabpanel", { name: /Issues/ })).toContainText("3 open");
  await expect(repo.getByText("Beta", { exact: true })).toBeVisible();
  const first = account.getByRole("tab").first();
  await first.evaluate((el) => { el.textContent = "A"; });
  assert.deepEqual((await first.evaluate(hitGrid)).misses, []);
  await first.evaluate((el) => { el.textContent = "WorkspaceNotificationPreferences"; });
  await checkBounds();
  await page.setViewportSize(viewport);
}

async function checkFieldLanguage(page) {
  await page.setViewportSize({ width: 320, height: 568 });
  const toggle = page.locator("[data-site-lang-toggle]");
  const field = await visit(page, "/components/field?lang=en");
  const username = field.locator("#field-basic-username");
  const email = field.locator("#field-basic-email");
  await field.getByText("Username", { exact: true }).click();
  await expect(username).toBeFocused();
  for (const draft of ["   ", " ab ", "　张三　"]) {
    await username.fill(draft);
    await expect(username).toHaveAttribute("aria-invalid", "true");
    await expect(username).toHaveAccessibleDescription("Use at least 3 characters.");
  }
  await email.fill("ada@example.org");
  await toggle.click();
  await expect(username).toHaveValue("　张三　");
  await expect(username).toHaveAccessibleName("用户名");
  await expect(username).toHaveAccessibleDescription(/至少.*3/);
  await expect(email).toHaveAccessibleDescription(/邮箱/);
  await expect(email).toHaveValue("ada@example.org");
  await expect(field.getByLabel("工作区")).toBeDisabled();
  await username.fill("  张三丰  ");
  await expect(username).toHaveAttribute("aria-invalid", "false");
  await expect(username).not.toHaveAttribute("aria-describedby");
  await toggle.click();
  await expect(username).toHaveValue("  张三丰  ");
  await expect(username).toHaveAccessibleDescription("");

  const labels = await visit(page, "/components/label?lang=zh");
  const name = labels.locator("#label-basic-name");
  const notify = labels.locator("#label-basic-notify");
  await labels.getByText("显示名称", { exact: true }).click();
  await expect(name).toBeFocused();
  await name.fill("Ada 张");
  await labels.getByText("邮件通知", { exact: true }).click();
  await expect(notify).toBeChecked();
  await toggle.click();
  await expect(name).toHaveAccessibleName("Display name");
  await expect(name).toHaveValue("Ada 张");
  await expect(notify).toHaveAccessibleName("Email notifications");
  await expect(notify).toBeChecked();
  await notify.press("Space");
  await expect(notify).not.toBeChecked();
  await page.setViewportSize(viewport);
}

async function checkValidatorLanguage(page) {
  await page.setViewportSize({ width: 320, height: 568 });
  const article = await visit(page, "/components/validator?lang=en");
  const preview = article.locator("[data-site-example-preview]");
  const email = preview.locator('input[type="email"]');
  const hint = preview.locator("p").last();
  const check = async (state, description) => {
    const invalid = state === "invalid";
    assert.equal(await email.evaluate((el) => el.validity.valid), !invalid);
    await expect(email).toHaveAttribute("aria-invalid", String(invalid));
    await expect(email.locator("..")).toHaveAttribute("data-state", state);
    await expect(hint).toHaveAttribute("data-state", state);
    await expect(preview.getByRole("alert")).toHaveCount(invalid ? 1 : 0);
    await expect(email).toHaveAccessibleDescription(description);
  };
  await check("invalid", /valid email/);
  const pkg = preview.getByLabel("Package name");
  await expect(pkg).not.toBeEditable();
  await expect(pkg).toHaveAccessibleDescription(/format/i);
  await email.fill("ada@example.org");
  await check("valid", /valid format/i);
  const toggle = page.locator("[data-site-lang-toggle]");
  await toggle.click();
  await expect(email).toHaveAccessibleName("邮箱地址");
  await expect(email).toHaveValue("ada@example.org");
  await check("valid", /格式正确/);
  await expect(preview.getByLabel("包名")).toHaveValue("dioxus-shadcn");
  await email.clear();
  await check("neutral", /选填/);
  await email.fill("ada@local");
  await check("valid", /格式正确/);
  await email.fill("a@b.c@d");
  await check("invalid", /有效的邮箱地址/);
  await toggle.click();
  await expect(email).toHaveValue("a@b.c@d");
  await check("invalid", /valid email/);
  await page.setViewportSize(viewport);
}

async function checkInputGroupLanguage(page) {
  await page.setViewportSize({ width: 320, height: 568 });
  const article = await visit(page, "/components/input-group?lang=en");
  const preview = article.locator("[data-site-example-preview]");
  const toggle = page.locator("[data-site-lang-toggle]");
  const clear = preview.getByRole("button");
  await checkInputGroupFocus(preview);
  await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
  await preview.evaluate((el) => { el.dir = "rtl"; });
  for (const addon of await preview.locator("[data-position]").all()) {
    const edge = await addon.getAttribute("data-position") === "start" ? "end" : "start";
    await expect(addon).toHaveCSS("border-inline-" + edge + "-width", "1px");
  }
  expect(await preview.getByLabel("Website").evaluate((el) => {
    const style = getComputedStyle(el);
    return (el.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight)) / parseFloat(style.fontSize);
  })).toBeGreaterThanOrEqual(2);
  await preview.evaluate((el) => el.removeAttribute("dir"));
  await page.evaluate(() => document.documentElement.style.removeProperty("font-size"));
  await preview.getByLabel("Website").fill("docs.example.org");
  await preview.getByLabel("Amount").fill("150");
  await expect(preview.getByLabel("Handle")).toHaveAccessibleDescription(/reserved/);
  await toggle.click();
  await expect(preview.getByLabel("网站")).toHaveValue("docs.example.org");
  await expect(preview.getByLabel("金额")).toHaveValue("150");
  await expect(preview.getByLabel("搜索组件")).toHaveValue("dialog");
  await expect(clear).toHaveAccessibleName("清空");
  await article.locator("[data-site-density-controls] button").last().click();
  // The short Chinese label puts the hit area close to the rounded edge.
  await page.evaluate(() => document.documentElement.style.setProperty("--radius", "1rem"));
  assert.deepEqual((await clear.evaluate(hitGrid)).misses, []);
  await page.evaluate(() => document.documentElement.style.removeProperty("--radius"));
  await clear.click();
  await expect(preview.getByLabel("搜索组件")).toBeFocused();
  const handle = preview.getByLabel("用户名");
  await expect(handle).toHaveAccessibleDescription(/保留/);
  await handle.fill("atlas");
  await expect(handle).toHaveAttribute("aria-invalid", "false");
  await expect(handle).not.toHaveAttribute("aria-describedby");
  await toggle.click();
  await expect(preview.getByLabel("Handle")).toHaveValue("atlas");
  await preview.getByLabel("Handle").fill(" Taken ");
  await expect(preview.getByLabel("Handle")).toHaveAttribute("aria-invalid", "true");
  await expect(preview.getByLabel("Handle")).toHaveAccessibleDescription(/reserved/);
  await page.setViewportSize(viewport);
}

async function checkOtpLanguage(page) {
  await page.setViewportSize({ width: 320, height: 568 });
  const article = await visit(page, "/components/input-otp?lang=en");
  const preview = article.locator("[data-site-example-preview]");
  const code = preview.getByRole("textbox");
  await article.locator("[data-site-density-controls] button").last().click();
  const group = preview.getByRole("group");
  await code.press("Shift+Tab");
  await expect(group).toHaveCSS("outline-style", "none");
  await expect(group.locator("[data-active=true]")).toHaveAttribute("data-index", "2");
  await page.keyboard.press("Tab");
  await checkExampleOutline(code, "4px", group);
  await expect(group.locator("[data-otp-selected]")).toHaveText(["1", "2"]);
  await code.press("9");
  await expect(code).toHaveValue("9");
  await checkOtpSelection(code, group);
  await expect(code).toHaveAttribute("autocomplete", "one-time-code");
  await expect(code).toHaveAttribute("inputmode", "numeric");
  await expect.poll(() => preview.evaluate((el) => {
    const input = el.querySelector("input").getBoundingClientRect();
    const slots = [...el.querySelectorAll("[data-index]")];
    return el.scrollWidth <= el.clientWidth && input.height >= 44 && slots.length === 6 &&
      slots.every((slot) => {
        const box = slot.getBoundingClientRect();
        // Flex widths can differ by a fraction of a pixel in WebKit.
        return box.width > 0 && Math.round(box.left) >= Math.round(input.left) &&
          Math.round(box.right) <= Math.round(input.right);
      });
  }), { message: "All six slots must fit inside the Touch input" }).toBe(true);
  const last = preview.locator('[data-index="5"]');
  await last.scrollIntoViewIfNeeded();
  const box = await last.boundingBox();
  const x = box.x + box.width - 2;
  const y = box.y + box.height / 2;
  if (await page.evaluate(() => navigator.maxTouchPoints > 0)) await page.touchscreen.tap(x, y);
  else await page.mouse.click(x, y);
  await expect(code).toBeFocused();
  await code.blur();
  await preview.getByText("Verification code").click();
  await expect(code).toBeFocused();
  await code.fill("01-x3");
  await expect(code).toHaveValue("013");
  await expect(code).toHaveAccessibleDescription("Entered 3 of 6 digits.");
  await page.locator("[data-site-lang-toggle]").click();
  await expect(code).toHaveAccessibleName("验证码");
  await expect(code).toHaveValue("013");
  await expect(code).toHaveAccessibleDescription("已输入 3 位，共 6 位。");
  await preview.getByText("验证码").click();
  await checkExampleOutline(code, "4px", group);
  await group.evaluate((el) => el.dir = "rtl");
  await expect(code).toHaveCSS("direction", "rtl");
  await checkOtpSelection(code, group, "Shift+ArrowRight");
  await group.evaluate((el) => el.removeAttribute("dir"));
  await code.fill("012-34567");
  await expect(code).toHaveValue("012345");
  await expect(preview.locator("[data-index]")).toHaveText(["0", "1", "2", "3", "4", "5"]);
  const fits = await group.evaluate((el) => {
    const root = document.documentElement;
    const previous = root.style.fontSize;
    root.style.fontSize = "200%";
    const box = el.getBoundingClientRect();
    const preview = el.closest("[data-site-example-preview]").getBoundingClientRect();
    const visible = box.left >= preview.left + 6 && box.right <= preview.right - 6 &&
      [...el.querySelectorAll("[data-index]")].every((slot) =>
        slot.firstElementChild.getBoundingClientRect().width <= slot.clientWidth);
    root.style.fontSize = previous;
    return visible;
  });
  expect(fits, "The outline and all six digits must fit at double text size").toBe(true);
  await code.press("End");
  await code.press("Backspace");
  await expect(code).toHaveValue("01234");
  await expect(code).toHaveAccessibleDescription("已输入 5 位，共 6 位。");
  await page.setViewportSize(viewport);
}

async function checkTouchTargets(article, count, selector = ":is(input[type=checkbox], [role=radio], [role=switch])") {
  for (const button of await article.locator("[data-site-density-controls] button:last-child").all()) {
    if (await button.getAttribute("aria-pressed") !== "true") await button.click();
  }
  const controls = article.locator("[data-site-example-preview]").locator(selector);
  await expect(controls).toHaveCount(count);
  for (const control of await controls.all()) {
    const label = await control.getAttribute("id") || await control.getAttribute("aria-label") || await control.innerText();
    const fits = await control.evaluate((node) => {
      const box = node.getBoundingClientRect();
      const preview = node.closest("[data-site-example-preview]").getBoundingClientRect();
      const x = box.x + box.width / 2;
      const y = box.y + box.height / 2;
      return x - 22 >= preview.left && x + 22 <= preview.right &&
        y - 22 >= preview.top && y + 22 <= preview.bottom;
    });
    assert.ok(fits, `Touch target must fit the standalone example: ${label}`);
    const { misses } = await control.evaluate(hitGrid);
    assert.deepEqual(misses, [], `Touch target ${label}`);
  }
}

async function clickLowerEdge(page, control) {
  const { points } = await control.evaluate(hitGrid);
  const [x, y] = points[5]; // Center column, 21 px below the center.
  await page.mouse.click(x, y);
}

async function checkCheckboxLanguage(page) {
  await page.setViewportSize({ width: 320, height: 568 });
  const article = await visit(page, "/components/checkbox?lang=en");
  const toggle = page.locator("[data-site-lang-toggle]");
  const email = article.locator("#checkbox-basic-Email");
  const push = article.locator("#checkbox-basic-Push");
  const all = article.locator("#checkbox-basic-all");
  const cards = article.locator('[data-example-module="checkbox_cards"]');
  const count = cards.getByRole("status");
  await checkTouchTargets(article, 10);
  // Chrome retargeted diagonal taps between these offset rows up to 46 px apart.
  const parentBox = await all.boundingBox();
  const childBox = await email.boundingBox();
  const distance = childBox.y + childBox.height / 2 - (parentBox.y + parentBox.height / 2);
  assert.ok(distance >= 47, "Leave room between Select all and its indented items");
  await expect(all).toHaveJSProperty("indeterminate", true);
  if (page.context().browser().browserType().name() === "chromium") {
    await page.emulateMedia({ forcedColors: "active" });
    await article.locator("#checkbox-basic-lg").press("Tab");
    await expect(all).toBeFocused();
    const mark = (el) => {
      const style = getComputedStyle(el, "::before");
      return style.opacity === "1" && style.backgroundColor !== getComputedStyle(el).backgroundColor
        ? style.maskImage : "none";
    };
    const tick = await email.evaluate(mark);
    const dash = await all.evaluate(mark);
    assert.notEqual(tick, "none", "Keep the check visible against the forced background");
    assert.notEqual(dash, "none", "Keep the mixed mark visible against the forced background");
    assert.notEqual(dash, tick);
    assert.equal(await push.evaluate(mark), "none");
    await expect(all).toHaveCSS("outline-style", "solid");
    // Switching system palettes mid-transition can paint a dark fill behind the black dash.
    await expect(all).toHaveCSS("transition-property", "none");
    await page.keyboard.press("Space");
    await expect(all).toHaveJSProperty("indeterminate", false);
    await expect(all).toBeChecked();
    assert.equal(await all.evaluate(mark), tick);
    await push.press("Space");
    await expect(all).toHaveJSProperty("indeterminate", true);
    assert.equal(await all.evaluate(mark), dash);
    await page.emulateMedia({ forcedColors: "none" });
  }
  await clickLowerEdge(page, email);
  await expect(email).not.toBeChecked();
  await expect(push).not.toBeChecked();
  await expect(all).toHaveJSProperty("indeterminate", false);
  await push.press("Space");
  await expect(all).toHaveJSProperty("indeterminate", true);
  await cards.getByText("Automated backups", { exact: true }).click();
  await expect(count).toHaveText("0 of 3 add-ons enabled");
  await cards.getByText("Audit logs", { exact: true }).click();
  await toggle.click();
  await expect(email).toHaveAccessibleName("邮件");
  await checkTouchTargets(article, 10);
  await expect(push).toBeChecked();
  await expect(all).toHaveJSProperty("indeterminate", true);
  await article.getByText("全选", { exact: true }).click();
  await expect(email).toBeChecked();
  await expect(push).toBeChecked();
  await expect(all).toHaveJSProperty("indeterminate", false);
  await clickLowerEdge(page, article.getByLabel("已禁用", { exact: true }));
  await expect(all).toBeChecked();
  await expect(cards.getByLabel("审计日志")).toBeChecked();
  await expect(count).toHaveText("已启用 1 项，共 3 项");
  await cards.getByLabel("自动备份").press("Space");
  await toggle.click();
  await expect(count).toHaveText("2 of 3 add-ons enabled");
  await expect(all).toBeChecked();
  await page.evaluate(() => document.documentElement.style.fontSize = "200%");
  const basic = article.locator('[data-example-module="checkbox_basic"] [data-site-example-preview]');
  assert.ok(await basic.evaluate((p) => {
    p.style.letterSpacing = "0.12em";
    p.style.wordSpacing = "0.16em";
    return p.scrollWidth <= p.clientWidth;
  }), "Keep the default checkbox label inside the preview with extra spacing");
  for (const zh of [false, true]) {
    if (zh) await toggle.click();
    const audit = cards.getByLabel(zh ? "审计日志" : "Audit logs");
    await expect(audit).toBeChecked();
    await expect(audit).toHaveAccessibleDescription(zh ? /\$19\/月.*工作区/ : /\$19\/mo.*workspace/);
    const preview = cards.locator("[data-site-example-preview]");
    await expect(preview.locator("p[id]")).toHaveCount(3);
    assert.ok(await preview.evaluate((p) => p.scrollWidth <= p.clientWidth &&
      [...p.querySelectorAll("p[id]")].every((el) => el.clientWidth >= p.clientWidth * 0.75)),
      "Keep room for add-on descriptions at double text");
  }
  await page.setViewportSize(viewport);
}

async function checkRadioLanguage(page) {
  await page.setViewportSize({ width: 320, height: 568 });
  const article = await visit(page, "/components/radio-group?lang=en");
  const toggle = page.locator("[data-site-lang-toggle]");
  const free = article.locator("#radio-group-basic-free");
  const pro = article.locator("#radio-group-basic-pro");
  const team = article.locator("#radio-group-basic-team");
  const starter = article.locator("#radio-cards-starter");
  const monthly = article.locator("#radio-horizontal-monthly");
  const quarterly = article.locator("#radio-horizontal-quarterly");
  const tier = article.locator('[data-example-module="radio_group_cards"]');
  const billing = article.locator('[data-example-module="radio_group_horizontal"]');
  await checkTouchTargets(article, 9);
  await expect(pro).toBeChecked();
  await clickLowerEdge(page, free);
  await expect(free).toBeChecked();
  await tier.getByText("Starter", { exact: true }).click();
  await expect(tier.getByRole("status")).toHaveText("Selected tier: Starter");
  await clickLowerEdge(page, monthly);
  await expect(monthly).toBeChecked();
  await toggle.click();
  await expect(free).toHaveAccessibleName("免费版");
  await checkTouchTargets(article, 9);
  await expect(article.getByRole("radiogroup", { name: "套餐", exact: true })).toHaveAttribute("data-value", "free");
  await expect(team).toBeDisabled();
  await expect(team).toHaveAccessibleName("团队版（已售罄）");
  await free.press("ArrowUp");
  await expect(pro).toBeFocused();
  await expect(pro).toBeChecked();
  await expect(free).toHaveAttribute("tabindex", "-1");
  await expect(pro).toHaveAttribute("tabindex", "0");
  await pro.press("ArrowDown");
  await expect(free).toBeFocused();
  await expect(tier.getByRole("radiogroup")).toHaveAccessibleName("订阅方案");
  await expect(starter).toBeChecked();
  await expect(starter).toHaveAccessibleDescription(/3 个项目/);
  await expect(tier.getByRole("status")).toHaveText("已选方案：入门版");
  await starter.press("End");
  await expect(tier.getByRole("status")).toHaveText("已选方案：企业版");
  await expect(billing.getByRole("radiogroup")).toHaveAccessibleName("计费周期");
  await expect(billing.getByRole("status")).toHaveText("计费周期：按月");
  await monthly.press("ArrowRight");
  await expect(quarterly).toBeFocused();
  await expect(quarterly).toBeChecked();
  await toggle.click();
  await expect(free).toBeChecked();
  await expect(tier.getByRole("status")).toHaveText("Selected tier: Scale");
  await expect(billing.getByRole("status")).toHaveText("Billing cycle: Quarterly");
  await expect(quarterly).toHaveAttribute("tabindex", "0");
  await page.setViewportSize(viewport);
}

async function checkSwitchLanguage(page) {
  await page.setViewportSize({ width: 320, height: 568 });
  const article = await visit(page, "/components/switch?lang=en");
  const toggle = page.locator("[data-site-lang-toggle]");
  const compact = article.locator("#switch-basic-compact");
  const wifi = article.locator("#switch-basic-wifi");
  const focus = article.locator("#switch-basic-focus");
  const settings = article.locator('[data-example-module="switch_settings"]');
  const security = settings.locator("#switch-settings-security");
  const count = settings.getByRole("status");
  await checkTouchTargets(article, 8);
  const airplane = article.locator("#switch-basic-airplane");
  await expect(airplane).toBeDisabled();
  if (page.context().browser().browserType() === webkit) {
    // WebKit can send the click to a nearby enabled switch even when hit testing passes.
    const { points } = await airplane.evaluate(hitGrid);
    await page.touchscreen.tap(...points[3]);
    await expect(focus).not.toBeChecked();
  }
  await clickLowerEdge(page, compact);
  await expect(compact).not.toBeChecked();
  await expect(wifi).toBeChecked();
  await clickLowerEdge(page, focus);
  await expect(focus).toBeChecked();
  await expect(count).toHaveText("2 optional channels active");
  await settings.getByText("Release notes", { exact: true }).click();
  await expect(count).toHaveText("1 optional channel active");
  await toggle.click();
  await expect(focus).toHaveAccessibleName("专注模式（大号）");
  await checkTouchTargets(article, 8);
  await expect(focus).toBeChecked();
  await expect(compact).not.toBeChecked();
  await expect(settings.getByLabel("版本更新")).not.toBeChecked();
  await expect(count).toHaveText("已开启 1 项可选通知");
  await settings.getByLabel("提及和回复").press("Space");
  await expect(count).toHaveText("已开启 0 项可选通知");
  await expect(security).toHaveAccessibleName("安全提醒");
  await expect(security).toHaveAccessibleDescription(/必选.*登录异常/);
  const descriptions = settings.locator('p[id$="-description"]');
  await expect(descriptions).toHaveCount(4);
  const singleLine = await descriptions.evaluateAll((items) => items.every((item) =>
    item.offsetHeight <= parseFloat(getComputedStyle(item).lineHeight) + 1));
  assert.ok(singleLine, "Keep short Chinese descriptions on one line at 320 px");
  await expect(security).toBeDisabled();
  await clickLowerEdge(page, security);
  await expect(security).toBeChecked();
  await settings.getByLabel("每周摘要").press("Enter");
  await toggle.click();
  await expect(count).toHaveText("1 optional channel active");
  await expect(security).toHaveAccessibleDescription(/Required.*sign-in/);
  await expect(settings.getByLabel("Weekly digest")).toBeChecked();
  const previews = article.locator("[data-site-example-preview]");
  for (const zh of [false, true]) {
    if (zh) await toggle.click();
    await page.evaluate(() => document.documentElement.style.fontSize = "200%");
    await expect(compact).toHaveAccessibleName(zh ? "精简通知（小号）" : "Compact notifications (Sm)");
    for (const dir of ["ltr", "rtl"]) {
      const fits = await previews.evaluateAll((nodes, dir) => nodes.every((preview) => {
        preview.dir = dir;
        const controls = preview.querySelectorAll("[role=switch]");
        return preview.scrollWidth === preview.clientWidth && [...controls].every((control) => {
          const label = control.labels[0].getBoundingClientRect();
          const box = control.getBoundingClientRect();
          return label.bottom <= box.top || box.bottom <= label.top;
        });
      }), dir);
      assert.ok(fits, `Switch labels and controls at double text in ${dir}`);
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 320);
      await checkTouchTargets(article, 8);
    }
    await page.evaluate(() => document.documentElement.style.fontSize = "");
  }
  await toggle.click();
  await page.setViewportSize(viewport);
}

async function checkCarouselReflow(page) {
  await page.setViewportSize({ width: 320, height: 760 });
  await page.emulateMedia({ reducedMotion: "reduce" });
  const article = await visit(page, "/components/carousel?lang=en");
  await page.evaluate(() => document.documentElement.style.fontSize = "200%");
  for (const zh of [false, true]) {
    if (zh) await page.locator("[data-site-lang-toggle]").click();
    for (const vertical of [true, false]) {
      const name = vertical ? "carousel_vertical" : "carousel_basic";
      const card = article.locator(`[data-example-module="${name}"]`);
      const preview = card.locator("[data-site-example-preview]");
      const dots = preview.locator("button[aria-current]");
      const slides = preview.getByRole("group");
      const next = preview.getByRole("button", { name: zh ? "下一张" : "Next slide" });
      await expect(dots.nth(zh ? 1 : 0)).toHaveAttribute("aria-current", "true");
      for (const density of [1, 2]) {
        await card.locator("[data-site-density-controls] button").nth(density).click();
        // Production CSS can rewrite :dir() to :lang(). Test explicit nested
        // overrides with the same content language in both directions.
        const rtl = density === 2;
        await card.evaluate((el, rtl) => el.dir = rtl ? "ltr" : "rtl", rtl);
        await preview.evaluate((el, rtl) => el.dir = rtl ? "rtl" : "ltr", rtl);
        const count = vertical ? 3 : 4;
        for (let i = count - 1; i >= 0; i--) {
          await dots.nth(i).press("Enter");
          await expect(slides.nth(i)).toHaveAttribute("data-selected", "true");
          assert.ok(await slides.nth(i).evaluate((slide) => {
            const view = slide.parentElement.parentElement.getBoundingClientRect();
            const host = slide.closest("[data-site-example-preview]");
            const buttons = [...host.querySelectorAll("button:not([aria-current])")];
            const [prev, next] = buttons.map((el) => el.getBoundingClientRect());
            const caption = slide.querySelector("svg + p")?.getBoundingClientRect();
            if (caption && [prev, next].some((r) => r.bottom > caption.top && r.top < caption.bottom)) return false;
            if (prev.left < next.right && prev.right > next.left && prev.bottom > next.top && prev.top < next.bottom) return false;
            // The page can fit even when overflow-hidden cuts off half a tip.
            return host.scrollWidth <= host.clientWidth && [...slide.querySelectorAll("p")].every((p) => {
              const text = new Range();
              text.selectNodeContents(p);
              const lines = [...text.getClientRects()];
              return lines.length && lines.every((r) => r.left >= view.left - 1 && r.right <= view.right + 1 &&
                r.top >= view.top - 1 && r.bottom <= view.bottom + 1);
            });
          }), `${name} slide ${i + 1} at 200%, density ${density}, zh=${zh}`);
        }
        const key = vertical ? "ArrowDown" : rtl ? "ArrowLeft" : "ArrowRight";
        await next.dispatchEvent("keydown", { key, isComposing: true });
        await expect(dots.first()).toHaveAttribute("aria-current", "true");
        await next.press(key);
        await expect(dots.nth(1)).toHaveAttribute("aria-current", "true");
      }
    }
  }
  await page.emulateMedia({ reducedMotion: "no-preference" });
  await page.setViewportSize(viewport);
}

async function checkCarouselLanguage(page) {
  await page.setViewportSize({ width: 320, height: 568 });
  const article = await visit(page, "/components/carousel?lang=en");
  const toggle = page.locator("[data-site-lang-toggle]");
  const region = (name) => article.locator(`[data-example-module="${name}"] [data-site-example-preview] [role=region]`);
  const day = region("carousel_basic");
  const tips = region("carousel_vertical");
  const dots = (root) => root.locator("button[aria-current]");
  const current = async (root, index) => {
    await expect(root.locator('[aria-current="true"]')).toHaveCount(1);
    await expect(dots(root).nth(index)).toHaveAttribute("aria-current", "true");
    const slide = root.getByRole("group").nth(index);
    await expect(slide).toHaveAttribute("data-selected", "true");
    await root.evaluate((el) => el.scrollIntoView({ block: "center", behavior: "instant" }));
    await expect(slide.locator("div").first()).toBeInViewport({ ratio: 0.99 });
  };
  for (const zh of [false, true]) {
    await checkTouchTargets(article, 7, "button[aria-current]");
    for (const root of [day, tips]) {
      const vertical = root === tips;
      const previous = root.getByRole("button", { name: zh ? "上一张" : "Previous slide" });
      const next = root.getByRole("button", { name: zh ? "下一张" : "Next slide" });
      const first = dots(root).first();
      const last = dots(root).last();
      await current(root, zh ? 1 : 0);
      await expect(root).toHaveAttribute("aria-roledescription", zh ? "轮播" : "carousel");
      await expect(root.getByRole("group").first()).toHaveAttribute("aria-roledescription", zh ? "幻灯片" : "slide");
      await expect(first).toHaveAccessibleName(zh ? "显示第 1 张" : "Show slide 1");
      for (let i = (vertical ? 2 : 3); i >= 0; i--) {
        const { points } = await dots(root).nth(i).evaluate(hitGrid);
        await page.mouse.click(...points[4]);
        await current(root, i);
      }
      await first.press(vertical ? "ArrowRight" : "ArrowDown");
      await current(root, 0);
      if (vertical) {
        await previous.click();
        await current(root, 2);
        await expect(root.getByRole("status")).toHaveText(zh ? "3 / 3 · 循环" : "3 / 3 · Looping");
        await next.click();
        await current(root, 0);
        await first.press("ArrowUp");
        await current(root, 2);
        await first.press("ArrowDown");
      } else {
        await expect(previous).toBeDisabled();
        await first.press("ArrowLeft");
        await current(root, 0);
        await last.press("Space");
        await expect(next).toBeDisabled();
        await previous.click();
        await current(root, 2);
        await next.click();
        await current(root, 3);
        await first.press("Enter");
      }
      await first.press(vertical ? "ArrowDown" : "ArrowRight");
      await expect(first).toBeFocused();
      await current(root, 1);
    }
    await expect(day).toHaveAccessibleName(zh ? "山间一日" : "A day in the mountains");
    await expect(tips).toHaveAccessibleName(zh ? "轮播操作提示" : "Carousel tips");
    await expect(day.getByRole("group").nth(1)).toHaveAccessibleName(zh ? "第 2 张，共 4 张" : "2 of 4");
    await expect(day.getByRole("group").nth(1)).toContainText(zh ? "上午" : "Morning");
    await expect(tips.getByRole("group").nth(1)).toContainText(zh ? "直接跳转" : "Jump to a slide");
    await expect(tips.getByRole("status")).toHaveText(zh ? "2 / 3 · 循环" : "2 / 3 · Looping");
    await toggle.click();
  }
  // At this breakpoint zoom leaves only 230 CSS pixels inside the preview.
  await page.setViewportSize({ width: 640, height: 900 });
  await page.evaluate(() => document.body.style.zoom = "200%");
  for (const root of [day, tips]) {
    assert.equal(await root.evaluate((el) => el.scrollWidth - el.clientWidth), 0);
  }
  await page.evaluate(() => document.body.style.removeProperty("zoom"));
  for (const button of await article.locator("[data-site-density-controls] button:first-child").all()) {
    await button.click();
  }
  for (const root of [day, tips]) {
    await expect(dots(root).first()).toHaveCSS("margin", "0px");
    await current(root, 1);
  }
  await page.setViewportSize(viewport);
}

async function checkJoinLanguage(page) {
  await page.setViewportSize({ width: 320, height: 640 });
  const article = await visit(page, "/components/join?lang=en");
  const toggle = page.locator("[data-site-lang-toggle]");
  const preview = (name) => article.locator(`[data-example-module="join_${name}"] [data-site-example-preview]`);
  const search = preview("items");
  const sections = preview("vertical");
  const query = search.getByRole("textbox");
  const filter = sections.getByRole("textbox");
  const results = search.getByRole("listitem");
  const pages = search.getByRole("group");
  const current = pages.locator('[aria-current="page"]');
  const turn = (name) => pages.getByRole("button", { name, exact: true });
  const checkNarrow = async () => {
    await page.evaluate(() => document.documentElement.style.fontSize = "200%");
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 320);
    for (const preview of [search, sections]) {
      const field = preview.getByRole("textbox");
      assert.ok(await field.evaluate((el) => {
        const box = el.getBoundingClientRect();
        const action = el.nextElementSibling.getBoundingClientRect();
        const view = el.closest("[data-site-example-preview]");
        const inputStyle = getComputedStyle(el);
        const actionStyle = getComputedStyle(el.nextElementSibling);
        return view.scrollWidth <= view.clientWidth && el.clientWidth >= 140 &&
          inputStyle.borderBottomLeftRadius === "0px" && inputStyle.borderBottomRightRadius === "0px" &&
          actionStyle.borderTopLeftRadius === "0px" && actionStyle.borderTopRightRadius === "0px" &&
          box.left === action.left && box.right === action.right && box.bottom === action.top;
      }), "Stack the action against the full field");
    }
    const arrow = pages.getByRole("button").first().locator('[aria-hidden="true"]');
    await expect(arrow).toBeVisible();
    for (const dir of ["rtl", "ltr"]) {
      await pages.evaluate((el, dir) => el.dir = dir, dir);
      assert.ok(await pages.evaluate((el, rtl) => {
        const buttons = [...el.children];
        return buttons.length === 4 && buttons.every((button, i) => {
          const box = button.getBoundingClientRect();
          if (box.width < 44 || box.height < 44 || Math.abs(box.width - el.clientWidth / 4) > 1) return false;
          if (!i) return true;
          const prev = buttons[i - 1].getBoundingClientRect();
          return rtl ? prev.left === box.right : prev.right === box.left;
        });
      }, dir === "rtl"), dir + " page targets");
      assert.equal(await arrow.evaluate((el) => getComputedStyle(el).scale.startsWith("-1")), dir === "rtl");
    }
  };
  await checkNarrow();
  await pages.getByText("2", { exact: true }).click();
  await expect(current).toHaveText("2");
  await expect(turn("Next page")).toBeDisabled();
  await query.fill(" DIO ");
  await sections.getByRole("button", { name: "Overlays" }).press("Enter");
  await filter.fill("dia");
  await checkTouchTargets(article, 10, "input, button:enabled");
  await toggle.click();
  await expect(query).toHaveAccessibleName("搜索 Rust 包");
  await expect(query).toHaveValue(" DIO ");
  await expect(results).toHaveText(["serde", "serde_json"]);
  await expect(current).toHaveText("2");
  await expect(sections.getByRole("button", { pressed: true })).toHaveText("浮层");
  await expect(sections.getByRole("listitem")).toHaveText(["Dialog"]);
  await checkNarrow();
  await filter.fill("none");
  await expect(sections.getByRole("status")).toContainText("没有匹配的组件");
  await sections.getByRole("button", { name: "清空" }).click();
  await expect(filter).toBeFocused();
  await expect(filter).toHaveValue("");
  await expect(sections.getByRole("listitem")).toHaveCount(3);
  const first = pages.getByText("1", { exact: true });
  const { points } = await first.evaluate(hitGrid);
  await page.mouse.click(...points[7]);
  await expect(current).toHaveText("1");
  await expect(turn("上一页")).toBeDisabled();
  await turn("下一页").press("Space");
  await expect(current).toHaveText("2");
  await query.press("Enter");
  await expect(results).toHaveText(["dioxus", "dioxus-shadcn"]);
  await expect(pages).toHaveCount(0);
  const macWebKit = process.platform === "darwin" && page.context().browser().browserType() === webkit;
  await query.press(macWebKit ? "Alt+Tab" : "Tab");
  const submit = search.getByRole("button", { name: "搜索" });
  await expect(submit).toBeFocused();
  // A focused primary button can still draw nearly white on white.
  assert.ok(await submit.evaluate((button) => {
    const style = getComputedStyle(button);
    const foreground = getComputedStyle(button.closest("[data-site-example-preview]")).color;
    return style.zIndex === "10" && style.boxShadow.includes(foreground) &&
      style.getPropertyValue("--tw-ring-offset-width").trim() === "2px";
  }), "Keep the foreground ring above the field with a visible gap");
  if (page.context().browser().browserType().name() === "chromium") {
    await page.emulateMedia({ forcedColors: "active" });
    await expect(submit).toHaveCSS("outline-style", "solid");
    await expect(submit).toHaveCSS("outline-width", "2px");
    await page.emulateMedia({ forcedColors: "none" });
  }
  await query.fill("missing");
  await search.getByText("搜索", { exact: true }).click();
  await expect(search.getByRole("status")).toContainText("没有匹配的包");
  await toggle.click();
  await expect(search.getByRole("status")).toContainText("No matching crates");
  await query.fill("  ");
  await query.press("Enter");
  await expect(current).toHaveText("1");
  await turn("Next page").click();
  await expect(current).toHaveText("2");
  await turn("Previous page").click();
  await expect(current).toHaveText("1");
  await page.evaluate(() => document.documentElement.style.removeProperty("font-size"));
  for (const input of [query, filter]) {
    const heights = await input.evaluate((el) => [el.offsetHeight, el.nextElementSibling.offsetHeight]);
    assert.deepEqual(heights, [48, 48]);
  }
  await page.setViewportSize(viewport);
}

async function checkButtonHover(page) {
  const article = await visit(page, "/components/button?lang=en");
  const view = article.locator('[data-example-module="button_variants"] [data-site-example-preview]');
  const primary = view.getByRole("button", { name: "Primary" });
  for (const [theme, names] of [["abyss", ["Primary", "Secondary", "Destructive"]], ["valentine", ["Soft"]]]) {
    await page.evaluate((name) => document.documentElement.dataset.theme = name, theme);
    for (const name of names) {
      const button = view.getByRole("button", { name, exact: true });
      await button.hover();
      await settle(page);
      assert.deepEqual(await page.evaluate(lowContrastText), [], `${theme} hover on ${name}`);
      if (name !== "Soft") await expect(button).toHaveCSS("box-shadow", /inset/);
    }
  }
  if (page.context().browser().browserType().name() === "chromium") {
    await page.emulateMedia({ forcedColors: "active" });
    await primary.hover();
    await expect(primary).toHaveCSS("outline-style", "solid");
    await page.emulateMedia({ forcedColors: "none" });
  }
  await page.mouse.move(0, 0);
}

async function checkFormDrafts(page) {
  await page.setViewportSize({ width: 320, height: 640 });
  const lang = page.locator("[data-site-lang-toggle]");
  const mode = (name) => page.locator(`[data-example-mode="${name}"]`);
  const entry = (card) => card.locator("[data-example-entry] code");
  const reset = (card) => card.getByRole("button", { name: "重置", exact: true });
  const draft = '白 "A" {user} \\ <b>';
  const article = await visit(page, "/components/dialog?lang=en");
  const rename = article.locator('[data-example-module="dialog_form"]');
  const trigger = rename.locator('button[aria-haspopup="dialog"]');
  const field = rename.getByRole("textbox");
  const terms = article.locator('[data-example-module="dialog_scrollable"]');
  await terms.getByRole("button", { name: "Review release terms" }).press("Enter");
  await terms.getByRole("button", { name: "Accept & publish" }).press("Enter");
  await trigger.press("Enter");
  await expect(field).toBeFocused();
  await field.fill(draft);
  await field.press("Escape");
  await expect(trigger).toBeFocused();
  await expect(rename.getByText("Project: dioxus-shadcn", { exact: true })).toBeVisible();
  await lang.click();
  await mode("source").click();
  await expect(entry(rename)).toContainText(JSON.stringify(draft));
  await trigger.press("Enter");
  await expect(field).toHaveValue(draft);
  await rename.getByRole("button", { name: "保存" }).press("Enter");
  await expect(trigger).toBeFocused();
  await expect(rename.getByText("项目：" + draft, { exact: true })).toBeVisible();
  await reset(rename).click();
  await expect(entry(rename)).toContainText("DialogFormDemo { zh: true }");
  await expect(terms.getByRole("status")).toHaveText("已接受条款。");
  await trigger.press("Enter");
  await expect(field).toHaveValue("dioxus-shadcn");
  await field.press("Escape");
  await expect(trigger).toBeFocused();

  const text = await visit(page, "/components/textarea?lang=en");
  const form = text.locator('[data-example-module="textarea_form"]');
  const note = form.getByRole("textbox");
  const message = text.getByLabel("Message", { exact: true });
  await message.fill("independent");
  await note.fill("𠮷\n{x}");
  await form.getByRole("button", { name: "Submit feedback" }).click();
  await form.getByRole("tab", { name: "Code" }).click();
  await mode("source").click();
  await lang.click();
  await mode("crate").click();
  await expect(entry(form)).toContainText(JSON.stringify("𠮷\n{x}"));
  await expect(entry(form)).toContainText("attempted: true");
  await form.getByRole("tab", { name: "预览" }).click();
  await expect(note).toHaveValue("𠮷\n{x}");
  await expect(note).toHaveAttribute("aria-invalid", "true");
  await reset(form).click();
  await expect(note).toHaveValue("");
  await expect(note).toHaveAttribute("aria-invalid", "false");
  await expect(text.getByLabel("留言", { exact: true })).toHaveValue("independent");
  await form.getByRole("button", { name: "提交反馈" }).click();
  await form.getByRole("button", { name: "清空" }).click();
  await expect(note).toHaveAttribute("aria-invalid", "false");
  await note.fill(draft);
  await form.getByRole("button", { name: "提交反馈" }).click();
  await expect(entry(form)).toContainText(JSON.stringify(draft));
  await form.getByRole("button", { name: "清空" }).click();
  await expect(form.locator("[data-site-example-preview]").getByRole("status")).toBeEmpty();
  await expect(entry(form)).toContainText("TextareaFormDemo { zh: true }");
  await page.setViewportSize(viewport);
}

async function checkButtonPlayground(page) {
  await page.setViewportSize({ width: 320, height: 740 });
  const article = await visit(page, "/components/button?lang=en");
  const panel = article.locator("[data-button-playground]");
  await expect(panel).toBeVisible();
  const button = panel.locator("[data-button-preview] button");
  const field = panel.getByRole("textbox");
  const source = panel.locator("pre code");
  const copy = async () => {
    await panel.locator("[data-site-copy]").press("Enter");
    const text = await source.textContent();
    await expect.poll(() => page.evaluate(() => navigator.clipboard.readText())).toBe(text);
    return text;
  };
  const lang = page.locator("[data-site-lang-toggle]");
  await article.locator('[data-example-mode="crate"]').first().click();
  await expect(button).toHaveText("Save changes");
  const initial = await source.textContent();
  await panel.getByLabel("Size", { exact: true }).selectOption("Lg");
  const [loading, disabled] = await panel.getByRole("switch").all();
  await loading.press("Space");
  await expect(button).toHaveAttribute("aria-busy", "true");
  await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
  const lines = await button.evaluate((b) => b.clientHeight / parseFloat(getComputedStyle(b).lineHeight));
  assert.ok(lines <= 2, `Large loading Button wraps to ${lines} lines at 320px and 200% text`);
  await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
  const label = '保存 "A" {user} \\ 文件\n</code><script>bad()</script>';
  await field.fill(label);
  await panel.getByLabel("Variant", { exact: true }).selectOption("Dash");
  await expect(button).toBeDisabled();
  await expect(button).toHaveAttribute("aria-busy", "true");
  await expect(button).toHaveClass(/\bborder-dashed\b/);
  await expect(button).toHaveClass(/\bh-12\b/);
  assert.equal(await button.textContent(), label);
  await expect(panel.locator("script")).toHaveCount(0);
  const code = await copy();
  assert.match(code, /^use dioxus_shadcn::/);
  assert.ok(code.includes(JSON.stringify(label)));
  assert.match(code, /ButtonVariant::Dash[\s\S]+ButtonSize::Lg[\s\S]+loading: true,[\s\S]+disabled: false,/);
  await lang.click();
  await expect(field).toHaveValue(label);
  await expect(source).toHaveText(code);
  await article.locator('[data-example-mode="source"]').first().click();
  assert.equal(await copy(), code.replace("dioxus_shadcn::", "crate::components::ui::button::"));
  await disabled.press("Space");
  await loading.press("Space");
  await expect(button).toBeDisabled();
  await expect(button).not.toHaveAttribute("aria-busy", "true");
  await expect(source).toContainText("loading: false,");
  await expect(source).toContainText("disabled: true,");
  await expectNoSidewaysScroll(page, "Button playground");
  await panel.getByRole("button", { name: "重置", exact: true }).click();
  await expect(button).toBeEnabled();
  await expect(button).toHaveText("保存更改");
  await expect(source).toContainText("保存更改");
  await expect(panel.locator("select").first()).toHaveValue("Primary");
  await expect(panel.locator("select").last()).toHaveValue("Md");
  await lang.click();
  await article.locator('[data-example-mode="crate"]').first().click();
  assert.equal(await copy(), initial);
  await page.setViewportSize(viewport);
}

async function checkButtonLanguage(page) {
  await page.setViewportSize({ width: 320, height: 640 });
  const article = await visit(page, "/components/button?lang=en");
  const preview = (name) => article.locator(`[data-example-module="button_${name}"] [data-site-example-preview]`);
  const variants = preview("variants");
  const sizes = preview("sizes");
  const toggle = page.locator("[data-site-lang-toggle]");
  const button = (view, name) => view.getByRole("button", { name, exact: true });
  await checkTouchTargets(article, 19, "button:enabled, a[download]");
  for (const name of ["Secondary", "Ghost", "Link", "Primary", "Soft", "Outline", "Destructive", "Dash"]) {
    await button(variants, name).press("Enter");
    await expect(variants.getByRole("status")).toContainText(`ButtonVariant::${name}`);
  }
  await button(sizes, "Extra small").click();
  const status = sizes.getByRole("status");
  await expect(status).toContainText("ButtonSize::Xs");
  await button(sizes, "Compact add").press("Space");
  await expect(status).toContainText("1 item added");
  await expect(status).toContainText("ButtonSize::IconSm");
  await button(sizes, "Add item").click();
  await toggle.click();
  await expect(variants.getByRole("status")).toContainText("ButtonVariant::Dash");
  await button(variants, "描边").click();
  await expect(status).toContainText("已添加 2 项");
  await expect(status.locator("code")).toHaveText("ButtonSize::Icon");
  await expect(button(sizes, "已禁用")).toBeDisabled();
  await button(sizes, "添加项目（大号）").press("Enter");
  await expect(status).toContainText("已添加 3 项");
  await expect(status).toContainText("ButtonSize::IconLg");
  await button(sizes, "中号").click();
  await toggle.click();
  await expect(status).toContainText("ButtonSize::Md");
  await expect(status).toContainText("3 items added");
  await expect(variants.getByRole("status")).toContainText("ButtonVariant::Outline");
  await page.setViewportSize(viewport);
}

async function checkButtonProject(page) {
  await page.setViewportSize({ width: 320, height: 640 });
  await page.emulateMedia({ reducedMotion: "reduce" });
  const article = await visit(page, "/components/button?lang=en");
  const card = article.locator('[data-example-module="button_icons"]');
  const view = card.locator("[data-site-example-preview]");
  const button = (name) => view.getByRole("button", { name, exact: true });
  const status = view.getByRole("status");
  const toggle = page.locator("[data-site-lang-toggle]");
  for (const size of ["150%", "200%", ""]) {
    await page.evaluate((size) => { document.documentElement.style.fontSize = size; }, size);
    // Exercise wider glyphs even when the platform font is narrow.
    const overflow = await view.evaluate((node, size) => {
      node.style.letterSpacing = size === "200%" ? "0.08em" : "";
      return [node, ...node.querySelectorAll("button, a")]
        .filter((el) => el.scrollWidth > el.clientWidth || el.scrollHeight > el.clientHeight + 1)
        .map((el) => [el.textContent, el.scrollWidth, el.clientWidth, el.scrollHeight, el.clientHeight]);
    }, size);
    assert.deepEqual(overflow, [], `Button actions at ${size || "default size"}`);
  }
  await card.locator("[data-site-density-controls] button").last().click();
  await button("Add task").press("Enter");
  await expect(status).toContainText("1 task");
  await button("New project").click();
  await expect(status).toContainText("0 tasks");
  await button("Add task").click();
  await button("Add task").press("Space");
  const download = view.getByRole("link", { name: "Download" });
  const [file] = await Promise.all([page.waitForEvent("download"), download.press("Enter")]);
  assert.equal(file.suggestedFilename(), "project-2.txt");
  assert.equal(readFileSync(await file.path(), "utf8"), "Project 2\n2 tasks\n");
  await button("Save changes").click();
  const busy = view.locator('button[aria-busy="true"]');
  await expect(busy).toBeDisabled();
  await expect(busy.locator("span")).toHaveCSS("animation-name", "none");
  await expect(button("Add task")).toBeDisabled();
  await expect(button("New project")).toBeDisabled();
  await toggle.click();
  await expect(busy).toHaveAccessibleName("保存中…");
  await expect(status).toContainText("已在预览中保存");
  await expect(status).toContainText("项目 2");
  await expect(status).toContainText("2 个任务");
  await expect(busy).toHaveCount(0);
  await button("添加任务").click();
  await expect(status).toContainText("未保存");
  await expect(button("保存更改")).toBeEnabled();
  await toggle.click();
  await expect(status).toContainText("3 tasks");
  await page.emulateMedia({ reducedMotion: "no-preference" });
  await page.setViewportSize(viewport);
}

async function checkToggleLanguage(page) {
  await page.setViewportSize({ width: 320, height: 640 });
  const article = await visit(page, "/components/toggle?lang=en");
  const preview = (name) => article.locator(`[data-example-module="toggle_${name}"] [data-site-example-preview]`);
  const basic = preview("basic");
  const sizes = preview("sizes");
  const status = sizes.getByRole("status");
  const language = page.locator("[data-site-lang-toggle]");
  const button = (name) => sizes.getByRole("button", { name, exact: true });
  await checkTouchTargets(article, 5, "button:enabled");
  for (const name of ["Small", "Medium", "Large"]) {
    await expect(sizes.getByText(name, { exact: true })).toHaveAccessibleName(name);
  }
  await basic.getByRole("button", { name: "Bold" }).press("Enter");
  const sample = basic.getByText("Field notes");
  await expect(sample).toHaveCSS("font-weight", "700");
  await expect(sample).toHaveCSS("font-style", "italic");
  await button("Medium").press("Space");
  await button("Small").click();
  await expect(status).toHaveText("Selected Medium, Large");
  await language.click();
  await checkTouchTargets(article, 5, "button:enabled");
  await expect(basic.getByRole("button", { name: "下划线" })).toBeDisabled();
  await expect(basic.getByRole("button", { name: "加粗" })).toHaveAttribute("aria-pressed", "true");
  await basic.getByRole("button", { name: "斜体" }).click();
  await expect(basic.getByText("随手笔记")).toHaveCSS("font-style", "normal");
  await expect(status).toHaveText("已选择中号、大号");
  await expect(button("小号")).toHaveAttribute("aria-pressed", "false");
  await button("大号").press("Enter");
  await button("中号").click();
  await expect(status).toHaveText("未选择尺寸");
  await language.click();
  await expect(status).toHaveText("No sizes selected");
  await expect(sample).toHaveCSS("font-style", "normal");
  await page.setViewportSize(viewport);
}

async function checkToggleGroupLanguage(page) {
  await page.setViewportSize({ width: 320, height: 640 });
  const article = await visit(page, "/components/toggle-group?lang=en");
  const preview = (name) => article.locator(`[data-example-module="toggle_group_${name}"] [data-site-example-preview]`);
  const single = preview("single");
  const multi = preview("formatting");
  const language = page.locator("[data-site-lang-toggle]");
  await checkTouchTargets(article, 7, "button:enabled");
  for (const size of ["150%", "200%", ""]) {
    await page.evaluate((size) => { document.documentElement.style.fontSize = size; }, size);
    for (const view of [single, multi]) {
      const [used, available] = await view.evaluate((el) => [el.scrollWidth, el.clientWidth]);
      assert.equal(used, available, `Toggle Group width at ${size || "default"}`);
      await expect(view.locator("button[tabindex='0']")).toHaveCount(1);
    }
    if (size === "150%") {
      await multi.getByRole("button", { name: "Italic" }).press("ArrowRight");
      const underline = multi.getByRole("button", { name: "Underline" });
      await expect(underline).toBeFocused();
      await expect(underline).toHaveAttribute("aria-pressed", "false");
    }
  }
  await expect(single.getByRole("group")).toHaveAccessibleName("Text alignment");
  await expect(multi.getByRole("group")).toHaveAccessibleName("Text formatting");
  const align = single.getByRole("status");
  const styles = multi.getByRole("status");
  const left = single.getByText("Left", { exact: true });
  await left.press("End");
  await expect(single.getByRole("button", { name: "Right" })).toBeFocused();
  await expect(left).toHaveAttribute("aria-pressed", "true");
  await page.keyboard.press("ArrowRight");
  await expect(left).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("Space");
  await expect(align).toHaveCSS("text-align", "center");
  const code = multi.getByRole("button", { name: "Code" });
  await multi.getByRole("button", { name: "Underline" }).press("ArrowRight");
  await expect(code).toBeFocused();
  await expect(code).toHaveAttribute("aria-pressed", "false");
  await page.keyboard.press("Enter");
  await expect(styles).toHaveText("Bold, Italic, Code");
  await expect(styles).toHaveCSS("font-family", /mono/i);
  await language.click();
  await checkTouchTargets(article, 7, "button:enabled");
  await expect(single.getByRole("group")).toHaveAccessibleName("文本对齐");
  await expect(multi.getByRole("group")).toHaveAccessibleName("文本格式");
  await expect(single.getByRole("button", { name: "两端对齐" })).toBeDisabled();
  await expect(align).toHaveText("居中对齐");
  await single.getByRole("button", { name: "居中" }).click();
  await expect(align).toHaveText("未设置对齐方式");
  await expect(styles).toHaveText("加粗、斜体、代码");
  await multi.getByRole("button", { name: "代码" }).press("Home");
  await expect(multi.getByRole("button", { name: "加粗" })).toBeFocused();
  for (const name of ["加粗", "斜体", "代码"]) {
    await multi.getByRole("button", { name }).press("Space");
  }
  await expect(styles).toHaveText("无格式");
  await language.click();
  await expect(align).toHaveText("No alignment");
  await expect(styles).toHaveText("Plain text");
  await expect(article.locator("[data-site-example-preview] [aria-pressed=true]")).toHaveCount(0);
  await multi.getByRole("button", { name: "Underline" }).click();
  await expect(styles).toHaveCSS("text-decoration-line", "underline");
  await page.setViewportSize(viewport);
}

async function checkThemePicker(page) {
  const article = await visit(page, "/components/theme-controller?lang=en");
  const view = article.locator("[data-site-example-preview]");
  const status = view.getByRole("status");
  const header = page.locator("#site-theme");
  await expect(page.locator("[data-dxui-theme-controller]")).toHaveCount(1);
  await header.selectOption("nord");
  await page.setViewportSize({ width: 320, height: 640 });
  await checkTouchTargets(article, 3, "button");
  for (const size of ["150%", "200%", ""]) {
    await page.evaluate((size) => { document.documentElement.style.fontSize = size; }, size);
    assert.ok(await view.evaluate((el) => el.scrollWidth <= el.clientWidth), `Theme picker at ${size}`);
    await expect(view.locator("button[tabindex='0']")).toHaveCount(1);
  }
  await expect(status).toHaveText("Current theme is nord");
  await expect(view.locator("[aria-pressed=true]")).toHaveCount(0);
  await view.getByRole("button", { name: "System" }).press("End");
  await expect(view.getByRole("button", { name: "Dark" })).toBeFocused();
  await expect(header).toHaveValue("nord");
  await page.keyboard.press("Enter");
  await expect(header).toHaveValue("dark");
  await page.locator("[data-site-lang-toggle]").click();
  await expect(view.getByRole("group")).toHaveAccessibleName("主题");
  await checkTouchTargets(article, 3, "button");
  await view.getByRole("button", { name: "深色" }).press("Space");
  await expect(status).toHaveText("当前主题为深色");
  await page.reload();
  await expect(view.getByRole("button", { name: "深色" })).toHaveAttribute("aria-pressed", "true");
  await view.getByRole("button", { name: "浅色" }).click();
  await expect(header).toHaveValue("light");
  await view.getByRole("button", { name: "跟随系统" }).click();
  await expect(header).toHaveValue("system");
  await expect(status).toHaveText("当前主题为跟随系统");
  await page.setViewportSize(viewport);
}

async function checkStepsLanguage(page) {
  await page.setViewportSize({ width: 320, height: 568 });
  const article = await visit(page, "/components/steps?lang=en");
  const previews = article.locator("[data-site-example-preview]");
  const checkout = previews.first();
  const onboarding = previews.last();
  const back = checkout.getByRole("button").first();
  const next = checkout.getByRole("button").last();
  const stages = onboarding.getByRole("list").getByRole("button");
  const advance = onboarding.getByRole("button").last();
  const current = previews.locator('li[aria-current="step"]');
  await expect(current).toHaveCount(4);
  await expect(current.first()).toContainText("Shipping");
  await back.press("Space");
  await expect(back).toBeDisabled();
  await back.press("Enter");
  await expect(back).toBeFocused();
  await expect(current.first()).toContainText("Cart");
  await next.press("Enter");
  await next.press("Space");
  await stages.nth(1).press("Enter");
  await expect(stages.nth(1)).toBeFocused();
  await expect(onboarding.getByRole("status")).toContainText("Theme");
  await page.locator("[data-site-lang-toggle]").click();
  await expect(previews.locator("ol")).toHaveCount(4);
  for (const name of ["结账进度", "设置账号", "部署进度", "项目设置"]) {
    await expect(previews.getByRole("list", { name })).toHaveCount(1);
  }
  await expect(current).toHaveCount(4);
  await expect(current.first()).toContainText("付款");
  await expect(current.nth(1)).toContainText("验证邮箱");
  await expect(current.nth(2)).toContainText("检查文字对比度");
  await expect(current.last()).toContainText("主题");
  await expect(previews.locator('[data-status="complete"] .sr-only')).toHaveText(Array(5).fill("（已完成）"));
  await next.press("Enter");
  await expect(next).toBeDisabled();
  await next.press("Space");
  await expect(next).toBeFocused();
  await expect(checkout.getByRole("status")).toContainText("确认订单");
  await advance.press("Enter");
  await expect(advance).toBeDisabled();
  await expect(onboarding.getByRole("status")).toContainText("部署");
  await stages.first().press("Space");
  await expect(stages.first()).toBeFocused();
  await expect(current.last()).toContainText("工作区");
  await page.locator("[data-site-lang-toggle]").click();
  await expect(current.first()).toContainText("Review");
  await expect(current.last()).toContainText("Workspace");
  await expect(previews.locator('[data-status="complete"] .sr-only')).toHaveText(Array(5).fill("(completed)"));
}

async function checkSkeletonLanguage(page) {
  await page.setViewportSize({ width: 320, height: 568 });
  const article = await visit(page, "/components/skeleton?lang=en");
  const previews = article.locator("[data-site-example-preview]");
  const status = previews.getByRole("status");
  const profile = previews.first().locator("[aria-busy]");
  const toggle = previews.getByRole("button");
  await expect(status).toHaveText(["Loading profile", "Loading activity feed", "Loading table rows"]);
  await expect(previews.locator('[aria-busy="true"] [role="status"]')).toHaveCount(0);
  await expect(toggle).toHaveText("Show profile");
  await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
  const height = await profile.evaluate((el) => el.offsetHeight);
  await toggle.press("Enter");
  await expect(toggle).toBeFocused();
  await expect(profile).toHaveAttribute("aria-busy", "false");
  await expect(profile).toContainText("Designer");
  await expect(status.first()).toHaveText("Profile loaded");
  await page.locator("[data-site-lang-toggle]").click();
  await expect(status).toHaveText(["个人资料已加载", "正在加载动态", "正在加载表格数据"]);
  await expect(profile).toContainText("林雨");
  await expect(toggle).toHaveText("显示骨架");
  assert.equal(await profile.evaluate((el) => el.offsetHeight), height);
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
  await toggle.press("Space");
  await expect(toggle).toBeFocused();
  await expect(profile).toHaveAttribute("aria-busy", "true");
  await expect(status.first()).toHaveText("正在加载个人资料");
  await expect(profile.locator('[aria-hidden="true"]')).toHaveCount(3);
  await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
}

async function checkTreeLanguage(page) {
  await page.setViewportSize({ width: 320, height: 568 });
  const article = await visit(page, "/components/tree?lang=en");
  const preview = article.locator("[data-site-example-preview]");
  const tree = preview.getByRole("tree");
  const status = preview.getByRole("status");
  const path = status.locator("code");
  const toggle = preview.getByRole("button");
  const file = tree.getByRole("treeitem", { name: "tree.rs", exact: true });
  await expect(path).toHaveText("src/main.rs");
  await expect(toggle).toHaveText("Expand all");
  await toggle.click();
  await file.press("Space");
  for (const zh of [false, true]) {
    if (zh) await page.locator("[data-site-lang-toggle]").click();
    await expect(tree).toHaveAccessibleName(zh ? "项目文件" : "Project files");
    await expect(status).toContainText(zh ? "已选路径" : "Selected path");
    await expect(toggle).toHaveText(zh ? "全部收起" : "Collapse all");
    await expect(file).toHaveAttribute("aria-selected", "true");
    await checkTouchTargets(article, 8, "[data-dxui-tree-row]");
    await expect(path).toHaveText("src/components/tree.rs");
    const lines = await path.evaluate((code) => {
      const range = document.createRange();
      range.selectNodeContents(code.lastElementChild ?? code);
      return range.getClientRects().length;
    });
    assert.equal(lines, 1, "Wrap the path before splitting the file name");
    await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
    assert.ok(await preview.evaluate((node) => node.scrollWidth <= node.clientWidth &&
      document.documentElement.scrollWidth <= innerWidth), "Tree must fit at double text size");
    await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
    await toggle.click();
    await expect(tree.getByRole("treeitem")).toHaveCount(3);
    await expect(toggle).toHaveText(zh ? "全部展开" : "Expand all");
    await expect(path).toHaveText("src/components/tree.rs");
    await toggle.click();
    await expect(file).toHaveAttribute("tabindex", "0");
    await article.locator("[data-site-density-controls] button").first().click();
  }
}

async function checkRatingLanguage(page) {
  await page.setViewportSize({ width: 320, height: 568 });
  const article = await visit(page, "/components/rating?lang=en");
  const preview = article.locator("[data-site-example-preview]");
  const scores = preview.getByRole("radiogroup");
  const average = preview.getByRole("img");
  const service = scores.last();
  for (const zh of [false, true]) {
    if (zh) await page.locator("[data-site-lang-toggle]").click();
    await expect(scores.first()).toHaveAccessibleName(zh ? "商品质量" : "Product quality");
    await expect(service).toHaveAccessibleName(zh ? "客户服务" : "Customer service");
    await expect(average).toHaveAccessibleName(zh ? "已购用户均分，5 星中 4 星" : "Verified average, 4 of 5 stars");
    for (const [group, max, score] of [[scores.first(), 5, zh ? 2 : 4], [service, 10, zh ? 8 : 7]]) {
      const star = group.getByRole("radio", { name: zh ? `${score} 分，共 ${max} 分` : `${score} of ${max}`, exact: true });
      await expect(star).toBeChecked();
      await expect(group.locator('[data-filled="true"]')).toHaveCount(score);
      await expect(preview.getByText(`${score} / ${max}`, { exact: true })).toBeVisible();
    }
    await checkTouchTargets(article, 15, "input[type=radio]");
    const lines = await service.locator("input").evaluateAll((stars) =>
      Object.values(Object.groupBy(stars, (star) => star.offsetTop)).map((line) => line.length));
    assert.deepEqual(lines, [5, 5]);
    if (!zh) await scores.first().getByRole("radio").nth(1).click();
    await service.locator("input:checked").press(zh ? "ArrowLeft" : "ArrowRight");
    await expect(preview.getByText(zh ? "7 / 10" : "8 / 10", { exact: true })).toBeVisible();
    await expect(preview.getByText("2 / 5", { exact: true })).toBeVisible();
    await expect(average.locator('[data-filled="true"]')).toHaveCount(4);
    await expect(average.locator("input")).toHaveCount(0);
    await article.locator("[data-site-density-controls] button").first().click();
  }
}

async function checkBreadcrumbLanguage(page) {
  await page.setViewportSize({ width: 320, height: 568 });
  const article = await visit(page, "/components/breadcrumb?lang=en");
  const preview = article.locator("[data-site-example-preview]");
  const site = "https://ui.dioxuspress.dev";
  const repo = "https://github.com/dioxuspress/dioxus-ui";
  for (const lang of ["en", "zh"]) {
    const zh = lang === "zh";
    if (zh) await page.locator("[data-site-lang-toggle]").click();
    const home = `${site}/?lang=${lang}`;
    const paths = [
      [zh ? "组件路径" : "Component path", zh ? "面包屑" : "Breadcrumb",
        [zh ? "首页" : "Home", home], [zh ? "组件目录" : "Catalog", home + "#catalog"]],
      [zh ? "仓库路径" : "Repository path", "dioxus-shadcn",
        [zh ? "代码仓库" : "Repository", repo], [zh ? "包目录" : "Crates", repo + "/tree/main/crates"]],
      [zh ? "文件路径" : "File path", zh ? "设计" : "Design",
        [zh ? "区块" : "Blocks", `${site}/blocks?lang=${lang}`],
        [zh ? "文件管理器" : "Files", `${site}/blocks/files?lang=${lang}`]],
    ];
    for (const [label, current, ...parents] of paths) {
      const nav = preview.getByRole("navigation", { name: label });
      await expect(nav.locator('ol [aria-current="page"]')).toContainText(current);
      await expect(nav.getByRole("listitem")).toHaveCount(3);
      for (const [name, href] of parents) {
        const link = nav.getByRole("link", { name, exact: true });
        await expect(link).toHaveAttribute("href", href);
        await expect(link).toHaveAttribute("aria-current", "false");
      }
    }
    await checkTouchTargets(article, 6, "a");
    const fits = await preview.evaluateAll((nodes) => {
      document.documentElement.style.fontSize = "200%";
      const fits = document.documentElement.scrollWidth <= innerWidth &&
        nodes.every((node) => node.scrollWidth <= node.clientWidth &&
          [...node.querySelectorAll("li")].every((item) => item.querySelector('a, [aria-current="page"]')));
      document.documentElement.style.fontSize = "";
      return fits;
    });
    assert.ok(fits, "Breadcrumb page and its grouped separators must fit at 200% text");
  }
}

async function checkTooltipLanguage(page) {
  await page.setViewportSize({ width: 320, height: 568 });
  const article = await visit(page, "/components/tooltip?lang=en");
  const preview = (name) => article.locator(`[data-example-module="tooltip_${name}"] [data-site-example-preview]`);
  const basic = preview("basic");
  const copy = basic.getByRole("button");
  const url = "https://ui.dioxuspress.dev/components/tooltip";
  await expect(copy).toHaveAccessibleName("Copy link");
  await expect(basic.locator("code")).toHaveText(url);
  await checkTouchTargets(article, 9, "button");
  const chromium = page.context().browser().browserType() !== webkit;
  if (chromium) {
    await page.evaluate(() => navigator.clipboard.writeText("pending"));
    await copy.press("Enter");
    await expect(basic.getByRole("status")).toContainText("Copied");
    await checkExampleOutline(copy);
    await expect.poll(() => page.evaluate(() => navigator.clipboard.readText())).toBe(url);
  }
  const sides = preview("sides");
  const right = sides.getByRole("button").nth(1);
  const border = sides.getByRole("img");
  await expect(border).toHaveCSS("border-right-style", "dashed");
  await right.press("Space");
  await expect(border).toHaveCSS("border-right-style", "solid");
  const tools = preview("shortcut");
  const sample = tools.locator("p").last();
  const bold = tools.locator('[aria-keyshortcuts="B"]');
  await expect(bold).toHaveAccessibleName("Bold");
  await expect(tools.locator("kbd")).toHaveText(["B", "I", "U", "M"]);
  await bold.press("b");
  await expect(sample).toHaveCSS("font-weight", "700");
  for (const guard of [{ isComposing: true }, { repeat: true }, { ctrlKey: true }, { metaKey: true }]) {
    await bold.dispatchEvent("keydown", { key: "b", ...guard });
    await expect(bold).toHaveAttribute("aria-pressed", "true");
  }
  await right.press("b");
  await expect(bold).toHaveAttribute("aria-pressed", "true");
  await page.locator("[data-site-lang-toggle]").click();
  await expect(copy).toHaveAccessibleName("复制链接");
  await expect(right).toHaveAccessibleName("右侧");
  await expect(right).toHaveAttribute("aria-pressed", "true");
  await expect(border).toHaveCSS("border-right-style", "solid");
  await expect(bold).toHaveAccessibleName("加粗");
  await expect(sample).toHaveText("文字预览");
  await expect(sample).toHaveCSS("font-weight", "700");
  await checkTouchTargets(article, 9, "button");
  await bold.press("i");
  await expect(sample).toHaveCSS("font-style", "italic");
  await bold.press("u");
  await expect(sample).toHaveCSS("text-decoration-line", "underline");
  await bold.press("m");
  await expect(sample).toHaveCSS("font-family", /mono/i);
  await bold.click();
  await expect(bold).toHaveAttribute("aria-pressed", "false");
  if (chromium) {
    await expect(basic.getByRole("status")).toContainText("已复制");
    await page.evaluate(() => navigator.clipboard.writeText("unchanged"));
    await page.context().clearPermissions();
    await page.context().grantPermissions(["clipboard-read"]);
    try {
      await copy.click();
      await expect(basic.getByRole("status")).toContainText("手动复制");
      const fallback = basic.getByRole("textbox", { name: "文档地址" });
      await expect(fallback).toHaveValue(url);
      await expect(fallback).toHaveAttribute("readonly", /.*/);
      await page.keyboard.press("Tab");
      await checkExampleOutline(fallback);
      await page.keyboard.press("ControlOrMeta+a");
      assert.equal(await fallback.evaluate((el) => el.value.slice(el.selectionStart, el.selectionEnd)), url);
      await expect.poll(() => page.evaluate(() => navigator.clipboard.readText())).toBe("unchanged");
    } finally {
      await page.context().grantPermissions(["clipboard-read", "clipboard-write"]);
    }
    await copy.click();
    await expect(basic.getByRole("status")).toContainText("已复制");
  }
}

async function checkHoverCardLanguage(page) {
  await page.setViewportSize({ width: 320, height: 568 });
  const article = await visit(page, "/components/hover-card?lang=en");
  const preview = article.locator("[data-site-example-preview]");
  const link = preview.getByRole("link", { name: "@dioxus" });
  const panel = preview.locator("[data-dxui-hover-content]");
  const summary = preview.locator("summary");
  const profile = preview.locator("details p");
  await expect(link).toHaveAttribute("href", "https://dioxuslabs.com");
  await checkTouchTargets(article, 2, "a, summary");
  await expect(summary).toHaveText("Project details");
  // Scripts can move on before the first open request reaches the renderer.
  await preview.evaluate(async (el) => {
    el.querySelector("a").focus();
    el.querySelector("summary").focus();
    await new Promise(requestAnimationFrame);
    await new Promise(requestAnimationFrame);
  });
  await expect(summary).toBeFocused();
  await expect(panel).toBeHidden();
  await link.focus();
  await expect(panel).toHaveCSS("position", "fixed");
  const english = await panel.locator("p").innerText();
  assert.match(english, /desktop and mobile apps/);
  await summary.press("Enter");
  await expect(panel).toBeHidden();
  await expect(profile).toBeVisible();
  await expect(profile).toHaveText(english);
  await page.locator("[data-site-lang-toggle]").click();
  await expect(summary).toHaveText("项目简介");
  await expect(profile).toBeVisible();
  const chinese = await profile.innerText();
  assert.match(chinese, /桌面和移动应用/);
  await summary.click();
  await expect(profile).toBeHidden();
  await checkTouchTargets(article, 2, "a, summary");
  await link.focus();
  await expect(panel).toBeVisible();
  await expect(panel.locator("p")).toHaveText(chinese);
  await link.press("Escape");
  await expect(panel).toBeHidden();
  await expect(link).toBeFocused();
}

async function checkPopoverLanguage(page) {
  await page.setViewportSize({ width: 320, height: 640 });
  const article = await visit(page, "/components/popover?lang=en");
  const language = page.locator("[data-site-lang-toggle]");
  const previews = article.locator("[data-site-example-preview]");
  const column = previews.first();
  const edit = column.getByRole("button");
  const width = column.getByRole("textbox");
  const reading = column.getByRole("status");
  await expect(edit).toHaveAccessibleName("Edit width");
  await edit.press("Enter");
  await expect(width).toHaveAccessibleName("Width (%)");
  // Before placement the panel can still stretch the preview grid.
  await expect(column.getByRole("dialog")).toHaveCSS("position", "fixed");
  await width.fill("100");
  await expect(reading).toContainText("100%");
  const guide = column.locator("[aria-hidden=true][style]").first();
  const full = (await guide.boundingBox()).width;
  await width.fill("50");
  await expect.poll(async () => Math.round((await guide.boundingBox()).width * 100 / full)).toBe(50);
  for (const invalid of ["", "0", "101", "1.5", "red"]) {
    await width.fill(invalid);
    await expect(width).toHaveAttribute("aria-invalid", "true");
    await expect(column.getByRole("alert")).toContainText("1–100");
    await expect(reading).toContainText("50%");
  }
  await width.fill("1");
  await expect(width).toHaveAttribute("aria-invalid", "false");
  await expect(reading).toContainText("1%");
  await width.fill("35");
  await width.fill("");
  await width.press("Escape");
  await expect(edit).toBeFocused();
  await expect(reading).toContainText("35%");

  const filter = previews.last();
  const trigger = filter.locator("[aria-haspopup=dialog]");
  const rows = filter.getByRole("listitem");
  await expect(rows).toHaveCount(2);
  await trigger.click();
  await filter.getByLabel("Paused").check();
  await expect(rows).toHaveCount(2);
  await filter.getByRole("button", { name: "Reset" }).press("Enter");
  await expect(filter.getByRole("checkbox", { checked: true })).toHaveCount(0);
  await page.keyboard.press("Escape");
  await expect(trigger).toBeFocused();
  await trigger.click();
  await expect(filter.getByLabel("Paused")).not.toBeChecked();
  await expect(filter.getByRole("checkbox", { checked: true })).toHaveCount(2);
  await filter.getByRole("button", { name: "Reset" }).click();
  await filter.getByLabel("Paused").check();
  await filter.getByRole("button", { name: "Apply" }).press("Enter");
  await expect(trigger).toBeFocused();
  await expect(rows).toHaveCount(1);
  await expect(rows).toContainText("Paused");

  await language.click();
  await expect(edit).toHaveAccessibleName("调整宽度");
  await edit.click();
  await expect(width).toHaveValue("35");
  await expect(width).toHaveAccessibleName("宽度（%）");
  await width.press("Escape");
  await expect(rows).toContainText("已暂停");
  await trigger.click();
  await expect(filter.getByLabel("已暂停")).toBeChecked();
  await filter.getByRole("button", { name: "重置" }).click();
  await filter.getByRole("button", { name: "应用" }).press("Enter");
  await expect(rows).toHaveCount(3);
  await expect(trigger).toContainText("全部");
  await language.click();
  await expect(trigger).toContainText("All");
  await expect(reading).toContainText("35%");
}

async function checkContextMenuLanguage(page) {
  await page.setViewportSize({ width: 320, height: 640 });
  const article = await visit(page, "/components/context-menu?lang=en");
  const language = page.locator("[data-site-lang-toggle]");
  const previews = article.locator("[data-site-example-preview]");
  const file = previews.first();
  const canvas = previews.last();
  const actions = file.getByRole("button");
  const tools = canvas.getByRole("button");
  await expect(actions).toHaveAccessibleName("File actions");
  await expect(tools).toHaveAccessibleName("Canvas actions");
  await actions.click();
  await expect(actions).toHaveAttribute("aria-expanded", "true");
  const box = await actions.boundingBox();
  await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2);
  await expect(actions).toHaveAttribute("aria-expanded", "false");
  await actions.press("Shift+F10");
  await expect(file.getByRole("menuitem", { name: "Duplicate" })).toBeFocused();
  await expect(file.getByRole("menuitem", { name: "Delete copy" })).toBeDisabled();
  await page.keyboard.press("Enter");
  await checkExampleOutline(actions);
  await expect(file.getByRole("status")).toContainText("Field notes copy");
  await actions.press("s");
  await actions.press("Space");
  await expect(file.getByRole("menuitemcheckbox")).toBeChecked();
  await expect(file.getByRole("menuitem", { name: "Duplicate" })).toBeDisabled();
  await page.keyboard.press("Escape");
  const print = canvas.getByRole("img");
  const sky = print.locator("rect").first();
  const dawn = await sky.getAttribute("fill");
  await print.click({ button: "right" });
  await expect(canvas.getByRole("menuitem", { name: "Light" })).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await expect(canvas.getByRole("menuitem", { name: "Dawn" })).toBeFocused();
  await page.keyboard.press("End");
  await page.keyboard.press("Enter");
  await expect(canvas.getByRole("menu")).toHaveCount(0);
  assert.notEqual(await sky.getAttribute("fill"), dawn);
  await tools.click();
  await canvas.getByRole("menuitemradio", { name: "150%" }).click();
  await expect(tools).toBeFocused();
  await expect(print.locator("g").first()).toHaveAttribute("transform", /scale\(1\.5\)/);
  await language.click();
  await expect(actions).toHaveAccessibleName("文件操作");
  await expect(file.getByRole("status")).toContainText("已加星");
  await actions.click();
  await file.getByRole("menuitem", { name: "删除副本" }).click();
  await expect(file.getByRole("status")).not.toContainText("副本");
  await expect(tools).toHaveAccessibleName("画布操作");
  await expect(canvas.getByRole("status")).toContainText("暮色");
  await tools.press("Enter");
  await expect(canvas.getByRole("menuitemradio", { name: "150%" })).toBeChecked();
  await page.keyboard.press("Escape");
  await checkExampleOutline(tools);
  await tools.press("Enter");
  await canvas.getByRole("menuitemradio", { name: "75%" }).click();
  await language.click();
  await expect(canvas.getByRole("status")).toContainText("Dusk");
  await expect(canvas.getByRole("status")).toContainText("75%");
}

async function checkMenubarLanguage(page) {
  await page.setViewportSize({ width: 320, height: 640 });
  const article = await visit(page, "/components/menubar?lang=en");
  const language = page.locator("[data-site-lang-toggle]");
  const editor = article.locator('[data-example-module="menubar_editor"] [data-site-example-preview]');
  const note = editor.getByRole("status");
  const item = (name) => editor.getByRole("menuitem", { name, exact: true });
  const workspace = article.locator('[data-example-module="menubar_submenu"] [data-site-example-preview]');
  const command = (name) => workspace.getByRole("menuitem", { name, exact: true });
  const project = workspace.getByRole("status");
  await expect(note).toContainText("Try Touch");
  await item("File").click();
  await expect(item("Share")).toBeDisabled();
  await item("New note").click();
  await expect(note).toContainText("Empty note");
  await item("Edit").click();
  await expect(item("Delete line")).toBeDisabled();
  await item("Add line").click();
  await expect(note).toContainText("Release checklist");
  await expect(note).not.toContainText("Try Touch");
  for (const guard of [{ isComposing: true }, { repeat: true }, { altKey: true }]) {
    await item("View").dispatchEvent("keydown", { key: "/", ctrlKey: true, ...guard });
    await expect(note.getByText("1", { exact: true })).toBeVisible();
  }
  await item("View").press("Control+/");
  await expect(note.getByText("1", { exact: true })).toBeHidden();
  await command("Project").press("Control+/");
  await command("Project").press("ArrowDown");
  await expect(command("Open")).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await expect(command("Atlas")).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(command("Project")).toBeFocused();
  await command("Layout").click();
  await workspace.getByRole("menuitemradio", { name: "Grid" }).click();
  await expect(project).toContainText("Orbit");
  await expect(project).toContainText("Stars");
  const files = project.getByRole("listitem");
  await expect(files).toHaveCount(3);
  const intact = await files.evaluateAll((items) => {
    document.documentElement.style.fontSize = "200%";
    const range = document.createRange();
    const fits = items.every((item) => {
      range.selectNodeContents(item.lastChild);
      return range.getClientRects().length === 1;
    });
    document.documentElement.style.removeProperty("font-size");
    return fits;
  });
  assert.ok(intact, "Grid should keep each file name on one line at 200%");
  await language.click();
  await expect(editor.getByRole("menubar")).toHaveAccessibleName("编辑器");
  await expect(note).toContainText("发布清单");
  await expect(note).not.toContainText("试用触控");
  await item("视图").click();
  const numbers = editor.getByRole("menuitemcheckbox");
  await expect(numbers).toHaveAttribute("aria-checked", "false");
  const hint = numbers.getByText("Ctrl+/");
  assert.equal(await hint.evaluate((node) => {
    const range = document.createRange();
    range.selectNodeContents(node);
    return range.getClientRects().length;
  }), 1, "Keep the shortcut on one line beside the Chinese label");
  await numbers.click();
  await expect(note.getByText("1", { exact: true })).toBeVisible();
  await item("文件").click();
  await item("打开示例").click();
  await expect(note).toContainText("检查深色模式");
  await item("编辑").click();
  await expect(item("添加一行")).toBeDisabled();
  await item("删除末行").click();
  await expect(note).not.toContainText("检查深色模式");
  await expect(workspace.getByRole("menubar")).toHaveAccessibleName("工作区");
  await expect(project).toContainText("恒星");
  await command("布局").click();
  await expect(workspace.getByRole("menuitemradio", { name: "网格" })).toBeChecked();
  await page.keyboard.press("Escape");
  await command("项目").click();
  await command("重置").click();
  await expect(project).toContainText("地图");
  await language.click();
  await expect(project).toContainText("Atlas");
  await command("Layout").click();
  await expect(workspace.getByRole("menuitemradio", { name: "List" })).toBeChecked();
  await page.keyboard.press("Escape");
}

async function checkDropdownLanguage(page) {
  await page.setViewportSize({ width: 320, height: 640 });
  const article = await visit(page, "/components/dropdown?lang=en");
  const language = page.locator("[data-site-lang-toggle]");
  const actions = article.locator('[data-example-module="dropdown_actions"] [data-site-example-preview]');
  const project = actions.getByRole("status");
  const trigger = actions.getByRole("button");
  const item = (name) => actions.getByRole("menuitem", { name, exact: true });
  const options = article.locator('[data-example-module="dropdown_options"] [data-site-example-preview]');
  const view = options.getByRole("button");
  const status = options.getByRole("status");
  await expect(project).toContainText("Private");
  await trigger.click();
  await item("Pin").click();
  await expect(project).toContainText("Pinned");
  await trigger.click();
  await expect(item("Unpin")).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await expect(item("Share")).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await expect(item("Only me")).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(trigger).toBeFocused();
  await expect(project).toContainText("Shared with team");

  await trigger.press("Control+/");
  await expect(options.getByText("UTF-8")).toBeVisible();
  await view.press("Control+/");
  await expect(options.getByText("UTF-8")).toBeHidden();
  for (const guard of [{ isComposing: true }, { repeat: true }, { altKey: true }]) {
    await view.dispatchEvent("keydown", { key: "/", ctrlKey: true, ...guard });
    await expect(options.getByText("UTF-8")).toBeHidden();
  }
  await view.click();
  const checkbox = options.getByRole("menuitemcheckbox").first();
  await expect(checkbox).toHaveAttribute("aria-checked", "false");
  await options.getByRole("menuitemcheckbox", { name: "Minimap" }).click();
  await view.click();
  await options.getByRole("menuitemradio", { name: "Right" }).click();
  await expect(status).toContainText("Panel on right");
  await language.click();
  await expect(trigger).toHaveText("操作");
  await expect(project).toContainText("已置顶");
  await expect(project).toContainText("团队可见");
  await expect(view).toHaveText("视图");
  await expect(status).toContainText("面板在右侧");
  await view.click();
  await expect(checkbox).toBeFocused();
  await expect(checkbox).toHaveAttribute("aria-checked", "false");
  await expect(options.getByRole("menuitemcheckbox", { name: "缩略图" })).toBeChecked();
  await expect(options.getByRole("menuitemradio", { name: "右侧" })).toBeChecked();
  await page.keyboard.press("Control+/");
  await expect(checkbox).toBeChecked();
  await page.keyboard.press("Escape");
  await expect(options.getByText("UTF-8")).toBeVisible();
  await trigger.click();
  await item("移除").click();
  await expect(project).toContainText("已移除");
  await trigger.click();
  await expect(item("分享")).toBeDisabled();
  await expect(item("恢复")).toBeFocused();
  await page.keyboard.press("Space");
  await language.click();
  await expect(project).toContainText("Shared with team");
  await expect(project).toContainText("Pinned");
}

async function checkComboboxLanguage(page) {
  await page.setViewportSize({ width: 320, height: 640 });
  const article = await visit(page, "/components/combobox?lang=en");
  const language = page.locator("[data-site-lang-toggle]");
  const search = article.locator('[data-example-module="combobox_search"] [data-site-example-preview]');
  const field = search.getByRole("combobox");
  const status = search.getByRole("status");
  const models = article.locator('[data-example-module="combobox_groups"] [data-site-example-preview]');
  const trigger = models.getByRole("combobox");
  await expect(field).toHaveAccessibleName("Framework");
  await expect(trigger).toHaveAccessibleName("Default model");
  await checkForcedListbox(field, null, "dioxus");
  await checkForcedListbox(trigger, "gemini", "r1");
  await trigger.click();
  await models.getByRole("option", { name: "Claude Sonnet" }).click();
  await expect(models.getByRole("status")).toHaveText("Selected Claude Sonnet");
  await field.fill("missing");
  await expect(search.getByText("No matches")).toBeVisible();
  await expect(status).toHaveText("No results");
  await expect(search.getByRole("option")).toHaveCount(0);
  assert.deepEqual(await accessibilityViolations(page), []);
  await language.click();
  await expect(field).toHaveAccessibleName("框架");
  await expect(field).toHaveValue("missing");
  await expect(field).toHaveAttribute("placeholder", "搜索…");
  await expect(trigger).toHaveAccessibleName("默认模型");
  await expect(models.getByRole("status")).toHaveText("已选择 Claude Sonnet");
  await field.click();
  await expect(search.getByText("没有匹配项")).toBeVisible();
  await expect(status).toHaveText("没有匹配的框架");
  await field.fill("Y");
  await expect(status).toHaveText("2 个结果");
  await field.fill("YE");
  await expect(status).toHaveText("1 个结果");
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(field).toHaveValue("Yew");
  await checkExampleRing(field);
  await expect(status).toHaveText("");
  await trigger.click();
  await expect(models.getByText("推理")).toBeVisible();
  await expect(models.getByText("通用")).toBeVisible();
  await expect(models.getByText("端侧")).toBeVisible();
  await expect(models.getByRole("option", { selected: true })).toHaveText("Claude Sonnet");
  await page.keyboard.press("Escape");
  await language.click();
  await expect(field).toHaveValue("Yew");
  await expect(models.getByRole("status")).toHaveText("Selected Claude Sonnet");
}

async function checkSelectLanguage(page) {
  await page.setViewportSize({ width: 320, height: 640 });
  const article = await visit(page, "/components/select?lang=en");
  const language = page.locator("[data-site-lang-toggle]");
  const fruit = article.locator("#select-basic-trigger");
  const multi = article.locator('[data-example-module="select_multiple"] [data-site-example-preview]');
  const trigger = multi.getByRole("combobox");
  const list = multi.getByRole("listbox");
  await checkTouchTargets(article, 2, "[role=combobox]");
  await checkForcedListbox(fruit, "banana", "grape");
  await checkForcedListbox(trigger, "rust", "go");
  await fruit.press("ArrowDown");
  await expect(article.getByRole("option", { name: "Cherry" })).toBeDisabled();
  await expect(fruit).toHaveAttribute("aria-activedescendant", /.+/);
  await page.keyboard.press("g");
  await page.keyboard.press("Enter");
  await expect(fruit).toHaveText("Grape");
  await trigger.click();
  await expect(list).toHaveAttribute("aria-multiselectable", "true");
  await list.getByRole("option", { name: "TypeScript" }).click();
  await page.keyboard.press("End");
  await page.keyboard.press("Space");
  await expect(list.locator('[aria-selected="true"]')).toHaveCount(3);
  await page.keyboard.press("Escape");
  await expect(trigger).toHaveText("3 selected");
  await language.click();
  await expect(fruit).toHaveAccessibleName("水果");
  await expect(fruit).toHaveText("葡萄");
  await expect(trigger).toHaveAccessibleName("编程语言");
  await expect(trigger).toHaveText("已选 3 项");
  await expect(trigger).toHaveAccessibleDescription("Rust、TypeScript、Zig");
  await page.evaluate(() => document.documentElement.style.fontSize = "200%");
  assert.ok(await multi.evaluate((el) => el.scrollWidth <= el.clientWidth));
  await page.evaluate(() => document.documentElement.style.removeProperty("font-size"));
  await trigger.press("Enter");
  for (const name of ["Rust", "Zig", "TypeScript"]) {
    await list.getByRole("option", { name }).click();
  }
  await expect(list.locator('[aria-selected="true"]')).toHaveCount(0);
  await page.keyboard.press("Escape");
  await expect(trigger).toHaveText("请选择");
  await language.click();
  await expect(trigger).toHaveText("Choose");
  await page.setViewportSize(viewport);
}

async function checkNativeSelectLanguage(page) {
  await page.setViewportSize({ width: 320, height: 640 });
  const native = await visit(page, "/components/native-select?lang=en");
  const view = native.locator("[data-site-example-preview]");
  const zone = view.getByRole("combobox");
  await checkTouchTargets(native, 1, "select");
  await checkFieldFocus(view, 1);
  await zone.selectOption("sao-paulo");
  await expect(view.getByRole("status")).toContainText("São Paulo");
  await page.locator("[data-site-lang-toggle]").click();
  await expect(zone).toHaveAccessibleName("时区");
  await expect(zone).toHaveValue("sao-paulo");
  await expect(zone.locator("optgroup").first()).toHaveAttribute("label", "美洲");
  await expect(zone.locator("option:checked")).toHaveText("圣保罗");
  await expect(zone.locator("option:disabled")).toHaveText("上海");
  await expect(view.getByRole("status")).toContainText("圣保罗");
  await page.setViewportSize(viewport);
}

async function checkMenuLanguage(page) {
  await page.setViewportSize({ width: 320, height: 640 });
  const article = await visit(page, "/components/menu?lang=en");
  const view = article.locator("[data-site-example-preview]");
  const nav = view.getByRole("navigation");
  const group = nav.locator("button[aria-expanded]");
  const current = nav.locator('[aria-current="page"]');
  const command = view.getByRole("status").locator("code");
  await checkTouchTargets(article, 6, "button:enabled");
  await expect(command).toHaveText("dxui init");
  await checkMenuIndicators(nav);
  await nav.getByRole("button", { name: "Themes" }).press("Space");
  await expect(command).toHaveText("dxui theme add nord");
  const macWebKit = process.platform === "darwin" && page.context().browser().browserType() === webkit;
  await page.keyboard.press(macWebKit ? "Alt+Tab" : "Tab");
  await expect(group).toBeFocused();
  await nav.getByRole("button", { name: "Dialog" }).press("Enter");
  await group.press("Space");
  await expect(nav.getByRole("button", { name: "Dialog" })).toBeHidden();
  await page.locator("[data-site-lang-toggle]").click();
  await expect(nav).toHaveAccessibleName("文档");
  await expect(group).toHaveAttribute("aria-expanded", "false");
  await expect(command).toHaveText("dxui add dialog");
  await expect(view.getByRole("status")).toContainText("对话框");
  await group.press("Enter");
  await expect(current).toHaveText("对话框");
  await nav.getByRole("button", { name: "菜单" }).click();
  await expect(command).toHaveText("dxui add menu");
  await page.locator("[data-site-lang-toggle]").click();
  await expect(current).toHaveText("Menu");
  await page.setViewportSize({ width: 320, height: 480 });
  await page.evaluate(() => document.documentElement.style.fontSize = "200%");
  assert.ok(await view.evaluate((el) => el.scrollWidth <= el.clientWidth));
  await current.evaluate((el) => el.scrollIntoView({ block: "center" }));
  await current.focus();
  for (const label of ["Dialog", "Button", "UI kit", "Themes", "Setup"]) {
    await page.keyboard.press(macWebKit ? "Shift+Alt+Tab" : "Shift+Tab");
    const item = nav.getByRole("button", { name: label, exact: true });
    await expect(item).toBeFocused();
    await expect.poll(() => item.evaluate((el) => {
      const box = el.getBoundingClientRect();
      return box.top >= document.querySelector("header").getBoundingClientRect().bottom && box.bottom <= innerHeight;
    }), { message: label + " must clear the sticky header" }).toBe(true);
  }
  await page.evaluate(() => document.documentElement.style.removeProperty("font-size"));
  await page.setViewportSize(viewport);
}

async function checkCommandLanguage(page) {
  await page.setViewportSize({ width: 320, height: 540 });
  const article = await visit(page, "/components/command?lang=en");
  const preview = (id) => article.locator(`[data-example-module="command_${id}"] [data-site-example-preview]`);
  const inline = preview("palette");
  const input = inline.getByRole("combobox");
  const palette = inline.locator("[data-dxui-listbox]");
  const language = page.locator("[data-site-lang-toggle]");
  await expect(input).toHaveAccessibleName("Filter commands");
  const restingShadow = await palette.evaluate((el) => getComputedStyle(el).boxShadow);
  await checkForcedCommand(input, "command-palette-calendar", "command-palette-search");
  await input.click();
  await page.keyboard.type(" se ");
  await expect(inline.getByRole("option")).toHaveCount(2);
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(inline.getByRole("status").last()).toHaveText("Selected Settings");
  await checkExampleRing(input, palette);
  await page.keyboard.press("Tab");
  await expect(palette).toHaveCSS("box-shadow", restingShadow);
  await language.click();
  await expect(input).toHaveValue(" se ");
  await expect(input).toHaveAccessibleName("筛选命令");
  await expect(inline.getByRole("status").first()).toHaveText("2 个结果");
  await expect(inline.getByRole("status").last()).toHaveText("已选择设置");
  await input.fill("找不到");
  await expect(input).not.toHaveAttribute("aria-activedescendant", /./);
  assert.deepEqual(await accessibilityViolations(page), []);
  await page.keyboard.press("Enter");
  await expect(inline.getByRole("status").last()).toHaveText("已选择设置");
  await input.fill("资料");
  await inline.getByRole("option", { name: "个人资料" }).click();
  await checkExampleRing(input, palette);
  await language.click();
  await expect(inline.getByRole("option")).toHaveAccessibleName("Profile");
  await expect(inline.getByRole("status").last()).toHaveText("Selected Profile");

  const demo = preview("dialog");
  const trigger = demo.getByRole("button", { name: /Open command palette|打开命令面板/ });
  const dialog = demo.getByRole("dialog");
  const field = dialog.getByRole("combobox");
  const clipboard = () => page.evaluate(() => navigator.clipboard.readText());
  await page.evaluate(() => navigator.clipboard.writeText("pending"));
  await trigger.press("Enter");
  await expect(field).toBeFocused();
  await checkForcedCommand(field, "command-dialog-command", "command-dialog-dialog");
  await field.fill("zzz");
  await expect(dialog.getByRole("status")).toHaveText("No results");
  await expect(dialog).toHaveCSS("opacity", "1");
  assert.deepEqual(await accessibilityViolations(page), []);
  await page.keyboard.press("Enter");
  await expect(dialog).toBeVisible();
  await field.fill("dxui add command");
  await expect(dialog.getByRole("option")).toHaveCount(2);
  await page.keyboard.press("Enter");
  await expect(trigger).toBeFocused();
  await expect.poll(clipboard).toBe("dxui add command");
  await expect(demo.getByRole("status")).toContainText("Copied");
  await language.click();
  await expect(demo.getByRole("status")).toContainText("已复制");
  await page.context().clearPermissions();
  await page.context().grantPermissions(["clipboard-read"]);
  try {
    await trigger.press("Space");
    await expect(field).toBeFocused();
    await expect(field).toHaveValue("");
    await field.fill("示例");
    await dialog.getByRole("option").click();
    await expect(trigger).toBeFocused();
    await expect(demo.getByRole("status")).toContainText("手动复制");
    await expect(demo.getByRole("status").locator("code")).toHaveText("dxui add command button dialog");
    await expect.poll(clipboard).toBe("dxui add command");
  } finally {
    await page.context().grantPermissions(["clipboard-read", "clipboard-write"]);
  }
  await trigger.press("Enter");
  await expect(field).toBeFocused();
  await page.setViewportSize({ width: 320, height: 320 });
  await page.evaluate(() => document.documentElement.style.fontSize = "200%");
  await expect(dialog).toBeInViewport({ ratio: 1 });
  await page.evaluate(() => document.documentElement.style.removeProperty("font-size"));
  await dialog.getByRole("option", { name: /主题/ }).click();
  await expect.poll(clipboard).toBe("dxui add theme-controller");
  await expect(demo.getByRole("status")).toContainText("已复制");
  await page.setViewportSize(viewport);
}

async function checkToolbarLanguage(page) {
  await page.setViewportSize({ width: 320, height: 640 });
  const article = await visit(page, "/components/toolbar?lang=en");
  const view = article.locator("[data-site-example-preview]");
  const bar = view.getByRole("toolbar");
  const button = (name) => bar.getByRole("button", { name, exact: true });
  const status = view.getByRole("status");
  const canvas = view.locator("svg");
  const language = page.locator("[data-site-lang-toggle]");
  await expect(button("Undo")).toBeDisabled();
  await expect(button("Redo")).toBeDisabled();
  await checkTouchTargets(article, 5, "button");
  await expect(bar).toHaveAccessibleName("Canvas controls");
  await expect(bar.locator("[aria-pressed]")).toHaveCount(2);
  if (page.context().browser().browserType().name() === "chromium") {
    await page.emulateMedia({ forcedColors: "active" });
    await button("Grid").press("ArrowRight");
    await expect(button("Snap")).toBeFocused();
    await expect(button("Snap")).toHaveCSS("outline-style", "solid");
    // A 2 px gap leaves no room for an offset beyond the 2 px outline.
    await expect(button("Snap")).toHaveCSS("outline-offset", "0px");
    const mark = (el) => getComputedStyle(el, "::before").borderBottomWidth;
    assert.equal(await button("Grid").evaluate(mark), "2px");
    assert.equal(await button("Snap").evaluate(mark), "0px");
    await page.keyboard.press("End");
    await expect(button("Fit")).toBeFocused();
    await expect(button("Fit")).toHaveCSS("outline-style", "solid");
    assert.equal(await button("Fit").evaluate(mark), "0px");
    await page.emulateMedia({ forcedColors: "none" });
  }
  await button("Grid").press("Space");
  await expect(canvas.locator("line")).toHaveCount(0);
  await button("Undo").press("Enter");
  await expect(button("Grid")).toHaveAttribute("aria-pressed", "true");
  await expect(canvas.locator("g:has(line)")).toBeVisible();
  await expect(button("Undo")).toBeFocused();
  await page.keyboard.press("Space");
  await expect(status).toHaveText("Grid on Snap off 150%");
  await page.keyboard.press("ArrowRight");
  await expect(button("Redo")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(button("Grid")).toHaveAttribute("aria-pressed", "false");
  await expect(button("Redo")).toBeFocused();
  const shape = canvas.locator("g[transform]");
  const free = await shape.getAttribute("transform");
  await button("Snap").press("Space");
  await expect(shape).not.toHaveAttribute("transform", free);
  const zoom = await canvas.getAttribute("viewBox");
  await button("Fit").press("Enter");
  await expect(canvas).not.toHaveAttribute("viewBox", zoom);
  await expect(button("Zoom")).toBeFocused();
  await language.click();
  await expect(bar).toHaveAccessibleName("画布工具");
  await expect(bar.getByRole("group", { name: "操作历史" })).toBeVisible();
  await expect(status).toHaveText("网格关闭 吸附开启 100%");
  await checkTouchTargets(article, 5, "button");
  await button("撤销").press("Space");
  await expect(canvas).toHaveAttribute("viewBox", zoom);
  await button("撤销").press("Space");
  await expect(shape).toHaveAttribute("transform", free);
  await button("网格").press("Enter");
  await expect(button("重做")).toBeDisabled();
  await button("重做").press("Enter");
  await expect(status).toHaveText("网格开启 吸附关闭 150%");
  for (const lang of ["zh", "en"]) {
    for (const size of ["150%", "200%", ""]) {
      await page.evaluate((size) => { document.documentElement.style.fontSize = size; }, size);
      assert.ok(await view.evaluate((el) => el.scrollWidth <= el.clientWidth), `Toolbar ${lang} at ${size}`);
      assert.ok(await bar.locator("button").evaluateAll((items) =>
        items.every((item) => item.scrollWidth <= item.clientWidth + 1)), "Keep hit areas within their own buttons");
      await expect(bar.locator("button[tabindex='0']")).toHaveCount(1);
      await button(lang === "zh" ? "重做" : "Redo").press("ArrowRight");
      await expect(button(lang === "zh" ? "网格" : "Grid")).toBeFocused();
    }
    if (lang === "zh") await language.click();
  }
  await page.keyboard.press("End");
  await expect(button("Fit")).toBeFocused();
  await page.keyboard.press("Home");
  await expect(button("Undo")).toBeFocused();
  await expect(status).toHaveText("Grid on Snap off 150%");
  await page.setViewportSize(viewport);
}

async function checkButtonGroupLanguage(page) {
  await page.setViewportSize({ width: 320, height: 640 });
  const article = await visit(page, "/components/button-group?lang=en");
  await article.locator("[data-site-density-controls] button").last().click();
  const view = article.locator("[data-site-example-preview]");
  const button = (name) => view.getByRole("button", { name, exact: true });
  const pressed = view.getByRole("button", { pressed: true });
  const sample = view.getByRole("status");
  const alignment = view.getByRole("group", { name: "Text alignment" });
  await checkButtonGroupEdges(alignment);
  const macWebKit = process.platform === "darwin" && page.context().browser().browserType() === webkit;
  await button("Left").press(macWebKit ? "Alt+Tab" : "Tab");
  const center = button("Center");
  await expect(center).toBeFocused();
  await expect(center).toHaveCSS("z-index", "10");
  if (page.context().browser().browserType().name() === "chromium") {
    await page.emulateMedia({ forcedColors: "active" });
    await expect(center).toHaveCSS("outline-style", "solid");
    await page.emulateMedia({ forcedColors: "none" });
  }
  await expect(center.locator("svg")).toBeHidden();
  await page.evaluate(() => document.documentElement.style.fontSize = "200%");
  const fits = () => view.evaluate((node) => document.documentElement.scrollWidth <= innerWidth &&
    [node, ...node.querySelectorAll("button, [role=group], [role=status]")]
      .every((el) => el.scrollWidth <= el.clientWidth + 1));
  assert.ok(await fits(), "Fit the English alignment group at double text size");
  await expect(center).toBeFocused();
  await expect(alignment.locator("svg:visible")).toHaveCount(3);
  await checkButtonGroupEdges(alignment);
  for (const item of await alignment.getByRole("button").all()) {
    assert.deepEqual((await item.evaluate(hitGrid)).misses, []);
  }
  await button("Right").click();
  await button("Undo").click();
  await expect(pressed).toHaveText("Left");
  await expect(button("Undo")).toBeDisabled();
  await button("Redo").press("Enter");
  await button("Right").press("Space");
  await button("Center").click();
  await button("Undo").click();
  await page.locator("[data-site-lang-toggle]").click();
  await expect(view.getByRole("group", { name: "文本对齐" })).toBeVisible();
  await expect(view.getByRole("group", { name: "操作历史" })).toBeVisible();
  assert.ok(await fits(), "Fit the Chinese alignment group at double text size");
  await expect(button("右对齐").locator("svg")).toBeVisible();
  await page.evaluate(() => document.documentElement.style.fontSize = "");
  await expect(pressed).toHaveText("右对齐");
  await expect(sample).toHaveCSS("text-align", "right");
  await button("重做").click();
  await expect(sample).toHaveCSS("text-align", "center");
  await button("撤销").click();
  await button("撤销").click();
  await expect(pressed).toHaveText("左对齐");
  await expect(button("撤销")).toBeDisabled();
  await button("居中").click();
  await expect(button("重做")).toBeDisabled();
  await button("右对齐").click();
  await button("撤销").click();
  await button("清空历史").click();
  await page.locator("[data-site-lang-toggle]").click();
  await expect(pressed).toHaveText("Center");
  await expect(sample).toHaveCSS("text-align", "center");
  for (const name of ["Undo", "Redo", "Clear history"]) await expect(button(name)).toBeDisabled();
  await page.setViewportSize(viewport);
}

async function checkSwapAndTextRotateLanguage(page) {
  await page.setViewportSize({ width: 320, height: 760 });
  await page.emulateMedia({ reducedMotion: "reduce" });
  for (const slug of ["swap", "text-rotate"]) {
    const article = await visit(page, "/components/" + slug + "?lang=en");
    const preview = article.locator("[data-site-example-preview]");
    const buttons = preview.getByRole("button");
    const swap = slug === "swap";
    await checkTouchTargets(article, swap ? 3 : 4, "button");
    if (swap && page.context().browser().browserType().name() === "chromium") {
      await page.emulateMedia({ forcedColors: "active" });
      await buttons.first().press("Tab");
      await expect(buttons.nth(1)).toBeFocused();
      await expect(buttons.nth(1)).toHaveCSS("outline-style", "solid");
      await page.emulateMedia({ forcedColors: "none" });
    }
    for (const zh of [false, true]) {
      if (zh) await page.locator("[data-site-lang-toggle]").click();
      await expect(preview.locator(":scope > [lang]")).toHaveAttribute("lang", zh ? "zh" : "en");
      if (swap) {
        const names = zh ? ["菜单", "喜欢", "声音"] : ["Menu", "Like", "Sound"];
        for (const [i, name] of names.entries()) {
          const button = buttons.nth(i);
          const pressed = i === 2 ? !zh : zh;
          await expect(button).toHaveAccessibleName(name);
          await expect(button).toHaveAttribute("aria-pressed", String(pressed));
          await button.press(zh ? "Space" : "Enter");
          await expect(button).toHaveAttribute("aria-pressed", String(!pressed));
          await expect(button).toHaveAccessibleName(name);
          const layers = button.locator(":scope > span");
          await expect(layers.nth(pressed ? 0 : 1)).toHaveAttribute("aria-hidden", "true");
          await expect(layers.nth(pressed ? 1 : 0)).not.toHaveAttribute("aria-hidden", "true");
        }
      } else {
        const headline = preview.locator("[data-active-index]");
        const words = zh ? ["网页开发", "桌面开发", "移动开发"] : ["the web", "desktop", "mobile"];
        await expect(headline).toHaveAttribute("data-active-index", zh ? "2" : "0");
        await expect(buttons.nth(zh ? 3 : 0)).toHaveAttribute("aria-pressed", "true");
        for (const [i, word] of words.entries()) {
          await buttons.nth(i + 1).press("Space");
          await expect(headline.locator('[aria-hidden="false"]')).toHaveText(word);
          await expect(preview.locator('[aria-pressed="true"]')).toHaveCount(1);
          await expect(buttons.nth(i + 1)).toHaveAttribute("aria-pressed", "true");
        }
      }
      for (const dir of ["ltr", "rtl"]) {
        assert.ok(await preview.evaluate((p, dir) => {
          p.dir = dir;
          const html = document.documentElement;
          html.style.fontSize = "200%";
          const cells = p.querySelectorAll("button, button > span, h2, [data-active-index], [data-active-index] > span");
          return html.scrollWidth <= innerWidth && p.scrollWidth <= p.clientWidth &&
            [...cells].every((el) => el.clientWidth > 0 && el.scrollWidth <= el.clientWidth + 1 &&
              el.scrollHeight <= el.clientHeight + 1 &&
              (getComputedStyle(el).transitionProperty === "none" || getComputedStyle(el).transitionDuration === "0s"));
        }, dir), slug + " must fit with reduced motion at double text in " + dir);
      }
    }
  }
  await page.emulateMedia({ reducedMotion: null });
  await page.setViewportSize(viewport);
}

async function checkItemAndKbdLanguage(page) {
  await page.setViewportSize({ width: 320, height: 760 });
  await page.emulateMedia({ reducedMotion: "reduce" });
  for (const slug of ["item", "kbd"]) {
    const article = await visit(page, "/components/" + slug + "?lang=en");
    const preview = article.locator("[data-site-example-preview]");
    if (slug === "item") await checkTouchTargets(article, 3, "button");
    for (const zh of [false, true]) {
      if (zh) await page.locator("[data-site-lang-toggle]").click();
      await expect(preview.locator(":scope > [lang]")).toHaveAttribute("lang", zh ? "zh" : "en");
      if (slug === "item") {
        const ada = preview.getByRole("button", { name: zh ? /收藏艾达/ : /Favorite Ada/ });
        await expect(ada).toHaveAttribute("aria-pressed", String(zh));
        await ada.press(zh ? "Space" : "Enter");
        await expect(preview.locator("[data-selected=true]")).toHaveCount(zh ? 1 : 2);
        await expect(preview.locator("[data-selected=true] button[aria-pressed=true]")).toHaveCount(zh ? 1 : 2);
        await expect(preview.getByText("grace@example.com")).toBeVisible();
      } else {
        await expect(preview.locator("dt").nth(1)).toHaveText(zh ? "上一个字段" : "Previous field");
        await expect(preview.locator("kbd")).toHaveText(["Tab", "Shift", "Tab", "Space", "Enter"]);
        await expect(preview.locator("dd").nth(1)).toHaveAttribute("dir", "ltr");
      }
      for (const dir of ["ltr", "rtl"]) {
        assert.ok(await preview.evaluate((p, dir) => {
          p.dir = dir;
          const html = document.documentElement;
          html.style.fontSize = "200%";
          const cells = p.querySelectorAll("[data-selected] > div > div, dt, dd, kbd");
          return html.scrollWidth <= innerWidth && p.scrollWidth <= p.clientWidth &&
            [...cells].every((el) => el.clientWidth > 0 && el.scrollWidth <= el.clientWidth + 1 &&
              el.scrollHeight <= el.clientHeight + 1);
        }, dir), slug + " must show full labels at double text in " + dir);
      }
    }
    if (slug === "kbd") {
      const chord = preview.locator("dd").nth(1);
      await chord.evaluate((n) => n.style.letterSpacing = "0.12em");
      assert.ok(await chord.evaluate((n) => n.firstElementChild.offsetTop === n.lastElementChild.offsetTop),
        "Shift and Tab should stay together at double text with increased letter spacing");
      const key = preview.locator("kbd").last();
      await key.evaluate((el) => {
        el.textContent = "PrintScreen";
        el.style.letterSpacing = "0.12em";
      });
      assert.ok(await key.evaluate((k) => k.scrollWidth <= k.clientWidth && document.documentElement.scrollWidth <= innerWidth));
    }
  }
  await page.emulateMedia({ reducedMotion: null });
  await page.setViewportSize(viewport);
}

async function checkNavigationAndProgress(page) {
  await page.setViewportSize({ width: 320, height: 760 });
  await page.emulateMedia({ reducedMotion: "reduce" });
  for (const slug of ["navigation-menu", "progress"]) {
    const article = await visit(page, "/components/" + slug + "?lang=en");
    const views = article.locator("[data-site-example-preview]");
    const navigation = slug === "navigation-menu";
    await page.evaluate(() => document.documentElement.style.fontSize = "200%");
    for (const zh of [false, true]) {
      const lang = zh ? "zh" : "en";
      if (zh) await page.locator("[data-site-lang-toggle]").click();
      await expect(views.locator(":scope > [lang=" + lang + "]")).toHaveCount(navigation ? 2 : 3);
      for (const button of await article.locator("[data-site-density-controls] button:last-child").all()) {
        if (await button.getAttribute("aria-pressed") !== "true") await button.click();
      }
      const fit = async () => {
        assert.ok(await views.evaluateAll((nodes) =>
          document.documentElement.scrollWidth <= innerWidth && nodes.every((n) => n.scrollWidth <= n.clientWidth)
        ), slug + " must fit at double text");
      };
      await fit();
      if (navigation) {
        const docs = views.first().getByRole("button", { name: zh ? "文档" : "Docs" });
        await docs.press("ArrowDown");
        await expect(views.getByRole("link", { name: zh ? "安装指南" : "Install" })).toBeFocused();
        await page.keyboard.press("End");
        await expect(views.getByRole("link", { name: zh ? "主题" : "Themes" })).toBeFocused();
        await expect(views.locator("a[aria-disabled=true]")).not.toHaveAttribute("href");
        await fit();
        await page.keyboard.press("Escape");
        await expect(docs).toBeFocused();
        const mega = views.last();
        const blocks = mega.getByRole("button", { name: zh ? "区块" : "Blocks", exact: true });
        await mega.evaluate((n, rtl) => n.dir = rtl ? "rtl" : "ltr", zh);
        await blocks.press("ArrowDown");
        await expect(mega.getByRole("button", { name: zh ? "办公" : "Work" })).toBeFocused();
        await page.keyboard.press("ArrowDown");
        await page.keyboard.press(zh ? "ArrowLeft" : "ArrowRight");
        await expect(mega.locator('a[href*="/blocks/landing"]')).toBeFocused();
        await fit();
        await page.keyboard.press("Escape");
        await expect(blocks).toBeFocused();
        const links = await views.locator("a[href]").evaluateAll((nodes) => nodes.map((n) => n.href));
        assert.equal(new Set(links).size, 15);
        for (const href of links) {
          const target = new URL(href);
          assert.equal(target.origin, "https://ui.dioxuspress.dev");
          assert.ok(routes.some(({ path }) => path === target.pathname), href);
          assert.equal(target.hash, target.pathname === "/" ? "#catalog" : "");
          assert.equal(target.searchParams.get("lang"), lang);
        }
      } else {
        const upload = views.first();
        await views.evaluateAll((nodes) => nodes.forEach((n) => n.dir = "rtl"));
        await expect(upload.getByRole("status")).toHaveCSS("direction", "ltr");
        await expect(views.last().getByText("4.6 GB", { exact: true })).toHaveCSS("direction", "ltr");
        const bar = upload.getByRole("progressbar");
        await expect(bar).toHaveAccessibleName(zh ? "文件上传" : "File upload");
        await expect(bar).toHaveAttribute("aria-valuemax", "5");
        await expect(bar).toHaveAttribute("aria-valuenow", zh ? "4" : "3");
        await upload.getByRole("button", { name: zh ? "增加" : "Add" }).press("Enter");
        await expect(bar).toHaveAttribute("aria-valuetext", zh ? "已上传 5 个，共 5 个" : "4 of 5 files");
        if (zh) await expect(upload.getByRole("button", { name: "增加" })).toBeDisabled();
        const bars = views.getByRole("progressbar");
        await expect(bars).toHaveCount(10);
        await page.emulateMedia({ reducedMotion: "reduce", forcedColors: "active" });
        assert.ok(await bars.evaluateAll((nodes) => nodes.every((n) => {
          const fill = n.firstElementChild;
          const track = n.getBoundingClientRect();
          const rect = fill.getBoundingClientRect();
          const ratio = Number(n.getAttribute("aria-valuenow")) / Number(n.getAttribute("aria-valuemax"));
          return Math.abs(rect.width - track.width * ratio) < 1 && Math.abs(rect.right - track.right) < 1 &&
            getComputedStyle(fill).transitionProperty === "none" &&
            getComputedStyle(fill).backgroundColor !== getComputedStyle(n).backgroundColor;
        })));
        await page.emulateMedia({ reducedMotion: "reduce", forcedColors: "none" });
        if (zh) {
          await upload.getByRole("button", { name: "减少" }).press("Enter");
          await expect(upload.getByRole("button", { name: "增加" })).toBeEnabled();
        }
        await fit();
      }
    }
    await page.evaluate(() => document.documentElement.style.fontSize = "");
    for (const view of await views.all()) {
      if (navigation) await view.getByRole("button").first().press("ArrowDown");
      for (const control of await view.locator("button:visible, a[href]:visible").all()) {
        assert.deepEqual((await control.evaluate(hitGrid)).misses, []);
      }
      if (navigation) await page.keyboard.press("Escape");
    }
  }
  await page.emulateMedia({ reducedMotion: null, forcedColors: null });
  await page.setViewportSize(viewport);
}

async function checkAvatarAndMaskLanguage(page) {
  await page.setViewportSize({ width: 320, height: 760 });
  for (const slug of ["avatar", "mask"]) {
    const article = await visit(page, "/components/" + slug + "?lang=en");
    const views = article.locator("[data-site-example-preview]");
    await page.evaluate(() => document.documentElement.style.fontSize = "200%");
    for (const zh of [false, true]) {
      if (zh) await page.locator("[data-site-lang-toggle]").click();
      await expect(views.locator(zh ? '[lang="zh"]' : '[lang="en"]')).toHaveCount(slug === "avatar" ? 3 : 2);
      if (slug === "avatar") {
        const profile = views.first();
        const photo = profile.locator("img");
        const fallback = profile.locator("[data-avatar-fallback]");
        await photo.evaluate((img) => img.decode());
        await expect(fallback).toBeHidden();
        await photo.evaluate((img) => { img.src = "data:image/png;base64,AA=="; });
        await expect(photo).toBeHidden();
        await expect(fallback).toBeVisible();
        assert.ok(await fallback.evaluate((n) => n.offsetWidth === n.parentElement.offsetWidth));
        await profile.getByRole("button", { name: zh ? "隐藏照片" : "Hide photo" }).press("Enter");
        await expect(photo).toHaveCount(0);
        await checkExampleOutline(profile.getByRole("button"), "2px");
        await profile.getByRole("button", { name: zh ? "显示照片" : "Show photo" }).press("Space");
        await expect(photo).toBeVisible();
        await expect(fallback).toBeHidden();
        await expect(views.nth(1).locator("figcaption")).toHaveCount(5);
        await expect(views.last().getByRole("img")).toHaveAccessibleName(zh ? /另有 4 人/ : /4 more/);
        await expect(views.last().locator("li > p")).toHaveText(zh ? ["陈米拉", "林雨", "吴凯"] : ["Mira", "Lin", "Kai"]);
        await expect(views.last().locator("li > span")).toHaveText(zh ? ["在线", "离开", "离线"] : ["Online", "Away", "Offline"]);
      } else {
        const shapes = views.locator("[data-mask-shape]");
        assert.equal(await shapes.evaluateAll((nodes) => new Set(nodes.map((n) => n.dataset.maskShape)).size), 15);
        await expect(views.first().locator("figcaption").last()).toHaveText(zh ? "半星" : "Half star");
      }
      for (const dir of ["ltr", "rtl"]) {
        assert.ok(await views.evaluateAll((nodes, dir) => {
          for (const n of nodes) n.dir = dir;
          return document.documentElement.scrollWidth <= innerWidth && nodes.every((n) => n.scrollWidth <= n.clientWidth);
        }, dir), slug + " should fit double text in " + dir);
        if (slug === "avatar") continue;
        // The fill must be inside the clip. A colored wrapper paints a full star.
        const halves = views.locator("[data-mask-shape] > .overflow-clip");
        await expect(halves).toHaveCount(3);
        for (const [i, half] of (await halves.all()).entries()) {
          const hit = await half.evaluate((clip) => {
            const shape = clip.parentElement;
            shape.scrollIntoView({ block: "center" });
            const r = shape.getBoundingClientRect();
            const paint = clip.firstElementChild.firstElementChild;
            const fill = getComputedStyle(paint).backgroundColor;
            if (fill === "rgba(0, 0, 0, 0)" || fill === getComputedStyle(shape).backgroundColor) return [];
            if (Math.abs(paint.getBoundingClientRect().width - r.width) > 1) return [];
            return [0.35, 0.65].map((x) => paint.contains(document.elementFromPoint(r.x + r.width * x, r.y + r.height * 0.48)));
          });
          const left = (dir === "ltr") === (i !== 2);
          assert.deepEqual(hit, [left, !left], "Paint the correct half of star " + i + " in " + dir);
        }
      }
    }
    await page.evaluate(() => document.documentElement.style.fontSize = "");
  }
  await page.setViewportSize(viewport);
}

async function checkAuraLanguage(page) {
  await page.setViewportSize({ width: 320, height: 760 });
  const article = await visit(page, "/components/aura?lang=en");
  const previews = article.locator("[data-site-example-preview]");
  const panels = previews.locator("[data-aura-tone]");
  await expect(panels).toHaveCount(4);
  assert.deepEqual(await panels.evaluateAll((nodes) => nodes.map((node) => node.dataset.auraTone)),
    ["primary", "accent", "secondary", "destructive"]);
  // A separate stacking context on each Aura lets the second glow tint the first card.
  assert.ok(await panels.evaluateAll((nodes) => nodes.every((node) =>
    getComputedStyle(node).isolation === "auto" && getComputedStyle(node.parentElement).isolation === "isolate")));
  await page.evaluate(() => document.documentElement.style.fontSize = "200%");
  for (const zh of [false, true]) {
    if (zh) await page.locator("[data-site-lang-toggle]").click();
    await expect(panels.locator("time")).toHaveText(["06:24", "19:08"]);
    const names = zh ? ["日出", "日落", "东码头", "西码头"] : ["Sunrise", "Sunset", "East pier", "West pier"];
    for (const [i, name] of names.entries()) await expect(panels.nth(i)).toContainText(name);
    await expect(panels.locator("p")).toHaveText(zh ? ["开放", "关闭"] : ["Open", "Closed"]);
    for (const dir of ["ltr", "rtl"]) {
      assert.ok(await previews.evaluateAll((views, dir) => {
        for (const view of views) view.dir = dir;
        return document.documentElement.scrollWidth <= innerWidth && views.every((view) =>
          view.scrollWidth <= view.clientWidth && [...view.querySelectorAll("time, p")].every((label) =>
            label.offsetHeight <= parseFloat(getComputedStyle(label).lineHeight) + 1));
      }, dir), `Keep both Aura examples readable at 200% in ${dir}`);
    }
  }
  await page.evaluate(() => document.documentElement.style.fontSize = "");
  await page.setViewportSize(viewport);
}

async function checkSeparatorLanguage(page) {
  await page.setViewportSize({ width: 320, height: 680 });
  const article = await visit(page, "/components/separator?lang=en");
  const view = article.locator("[data-site-example-preview]");
  const line = view.getByRole("separator");
  const dividers = view.locator('[role="presentation"][aria-hidden="true"]');
  const fits = () => view.evaluate((root) => {
    const labels = [...root.querySelectorAll("span")];
    const items = [...root.querySelectorAll('span, [role="presentation"]')];
    const centers = items.map((el) => {
      const rect = el.getBoundingClientRect();
      return rect.top + rect.height / 2;
    });
    return document.documentElement.scrollWidth <= innerWidth && root.scrollWidth <= root.clientWidth &&
      Math.max(...centers) - Math.min(...centers) < 1 &&
      labels.every((label) => label.offsetHeight <= parseFloat(getComputedStyle(label).lineHeight) + 1);
  });
  await expect(view.locator("span")).toHaveText(["Fri", "14:00", "UTC"]);
  await expect(line).toHaveAttribute("aria-orientation", "horizontal");
  await expect(line).toHaveCSS("height", "1px");
  await expect(dividers).toHaveCount(2);
  for (const divider of await dividers.all()) {
    await expect(divider).not.toHaveAttribute("aria-orientation");
    await expect(divider).toHaveCSS("width", "1px");
  }
  if (page.context().browser().browserType().name() === "chromium") {
    await page.emulateMedia({ forcedColors: "active" });
    assert.ok(await line.or(dividers).evaluateAll((nodes) => nodes.every((node) =>
      getComputedStyle(node).backgroundColor === getComputedStyle(node).color)));
    await page.emulateMedia({ forcedColors: "none" });
  }
  await page.evaluate(() => document.documentElement.style.fontSize = "200%");
  assert.ok(await fits(), "Keep the English schedule on one line at 200%");
  await page.locator("[data-site-lang-toggle]").click();
  await expect(view.locator("span")).toHaveText(["周五", "14:00", "UTC"]);
  await expect(view).toContainText("用 Rust 做工具栏");
  await view.evaluate((root) => {
    root.dir = "rtl";
    root.querySelectorAll("span").forEach((label) => label.style.letterSpacing = "0.12em");
  });
  assert.ok(await fits(), "Keep the Chinese schedule on one line in RTL");
  await view.evaluate((root) => {
    root.removeAttribute("dir");
    root.querySelectorAll("span").forEach((label) => label.style.letterSpacing = "");
  });
  await page.evaluate(() => document.documentElement.style.fontSize = "");
  await page.locator("[data-site-lang-toggle]").click();
  await expect(view).toContainText("Build a toolbar in Rust.");
  await page.setViewportSize(viewport);
}

async function checkPaginationLanguage(page) {
  await page.setViewportSize({ width: 320, height: 780 });
  const article = await visit(page, "/components/pagination?lang=en");
  const previews = article.locator("[data-site-example-preview]");
  const basic = previews.first();
  const summary = previews.last();
  const nav = (view) => view.getByRole("navigation");
  const button = (view, name) => view.getByRole("button", { name, exact: true });
  const current = (view) => nav(view).locator('[aria-current="page"]');
  const size = (name) => button(summary.getByRole("group"), name);
  const checkLayout = async () => {
    for (const view of [basic, summary]) {
      assert.ok(await view.evaluate((root) => document.documentElement.scrollWidth <= innerWidth &&
        [root, ...root.querySelectorAll("nav, ul, li, button, div, p")]
          .every((el) => el.scrollWidth <= el.clientWidth + 1)), "Keep pagination inside the preview");
      for (const item of await view.locator("button:enabled").all()) {
        assert.deepEqual((await item.evaluate(hitGrid)).misses, []);
      }
    }
  };
  for (const control of await article.locator("[data-site-density-controls] button:last-child").all()) {
    await control.click();
  }
  for (const view of [basic, summary]) {
    // The leading ellipsis shifts page 5 one slot to the left.
    await nav(view).locator("button").filter({ hasText: /^5$/ }).press("Enter");
    await expect(current(view)).toHaveText("5");
    await expect(current(view)).toBeFocused();
    await expect(current(view)).toHaveAccessibleName("Page 5");
    await expect(nav(view).getByText("...", { exact: true })).toHaveCount(2);
    await expect(button(view, "Previous").locator('[aria-hidden="true"]')).toBeVisible();
    const rows = await nav(view).locator("li").evaluateAll((items) =>
      new Set(items.map((item) => {
        const { top, height } = item.getBoundingClientRect();
        return Math.round(top + height / 2);
      })).size);
    assert.equal(rows, 3);
  }
  await expect(basic.getByRole("status")).toHaveText("Page 5 of 10");
  await expect(summary.getByRole("status")).toHaveText("41–50 of 128 results");
  await expect(size("10")).toHaveAttribute("aria-pressed", "true");
  await size("10").press("Enter");
  await expect(current(summary)).toHaveText("5");
  const centers = (items) => items.evaluateAll((nodes) => nodes.map((node) => {
    const { left, width } = node.getBoundingClientRect();
    return Math.round(left + width / 2);
  }));
  assert.deepEqual(await centers(summary.getByRole("group").getByRole("button")),
    await centers(nav(summary).locator("li:nth-child(-n+3)")));
  await checkLayout();
  await size("25").press("Space");
  await expect(current(summary)).toHaveText("1");
  await expect(button(summary, "Previous")).toBeDisabled();
  await button(summary, "Next").press("Enter");
  await page.evaluate(() => document.documentElement.style.fontSize = "200%");
  await checkLayout();
  await page.locator("[data-site-lang-toggle]").click();
  await expect(nav(basic)).toHaveAccessibleName("文章分页");
  await expect(nav(summary)).toHaveAccessibleName("结果分页");
  await expect(current(basic)).toHaveAccessibleName("第 5 页");
  await expect(basic.getByRole("status")).toHaveText("第 5 页，共 10 页");
  await expect(summary.getByRole("group")).toHaveAccessibleName("每页条数");
  await expect(size("25")).toHaveAttribute("aria-pressed", "true");
  await expect(summary.getByRole("status")).toHaveText("第 26–50 条，共 128 条");
  await previews.evaluateAll((views) => views.forEach((view) => view.dir = "rtl"));
  await checkLayout();
  await button(summary, "第 6 页").press("Space");
  await expect(button(summary, "下一页")).toBeDisabled();
  await expect(summary.getByRole("status")).toHaveText("第 126–128 条，共 128 条");
  await button(basic, "上一页").press("Enter");
  await expect(current(basic)).toHaveText("4");
  await previews.evaluateAll((views) => views.forEach((view) => view.removeAttribute("dir")));
  await page.evaluate(() => document.documentElement.style.fontSize = "");
  await page.locator("[data-site-lang-toggle]").click();
  await expect(basic.getByRole("status")).toHaveText("Page 4 of 10");
  await expect(summary.getByRole("status")).toHaveText("126–128 of 128 results");
  await page.setViewportSize(viewport);
}

async function checkTagsInputLanguage(page) {
  await page.setViewportSize({ width: 320, height: 680 });
  const article = await visit(page, "/components/tags-input?lang=en");
  const view = article.locator("[data-site-example-preview]");
  const field = view.getByRole("textbox");
  const count = view.getByRole("status");
  const remove = (name) => view.getByRole("button", { name, exact: true });
  const checkTargets = async () => {
    assert.ok(await view.evaluate((node) => document.documentElement.scrollWidth <= innerWidth &&
      [node, ...node.querySelectorAll("ul, li, button, p")]
        .every((el) => el.scrollWidth <= el.clientWidth + 1)), "Fit wrapped tags inside the preview");
    for (const button of await view.getByRole("button").all()) {
      const { name, misses } = await button.evaluate(hitGrid);
      assert.deepEqual(misses, [], name);
    }
  };
  await expect(field).toHaveAccessibleName("Topics");
  await expect(field).toHaveAccessibleDescription("Press Enter or type a comma to add a topic.");
  await expect(field).toHaveAttribute("placeholder", "Add topic");
  await field.fill("a,b,c,d,e,f,g,h,i,dioxuspresscomponentlibrary,草稿");
  await checkExampleRing(field, field.locator(".."));
  await expect(count).toHaveText("12 topics");
  await article.locator("[data-site-density-controls] button").last().click();
  await checkTargets();
  await page.evaluate(() => document.documentElement.style.fontSize = "200%");
  await checkTargets();
  await page.locator("[data-site-lang-toggle]").click();
  await expect(field).toHaveAccessibleName("话题");
  await expect(field).toHaveAccessibleDescription("按回车或输入英文逗号添加话题。");
  await expect(field).toHaveAttribute("placeholder", "添加话题");
  await expect(count).toHaveText("12 个话题");
  await expect(field).toHaveValue("草稿");
  await view.evaluate((node) => node.dir = "rtl");
  await checkTargets();
  await remove("移除 a").click();
  await expect(remove("移除 b")).toBeVisible();
  await expect(count).toHaveText("11 个话题");
  await expect(field).not.toBeFocused();
  await remove("移除 b").press("Enter");
  await expect(count).toHaveText("10 个话题");
  await checkExampleRing(field, field.locator(".."));
  await expect(field).toHaveValue("草稿");
  await page.keyboard.press("Enter");
  await expect(remove("移除 草稿")).toBeVisible();
  await checkExampleRing(field, field.locator(".."));
  await view.evaluate((node) => node.removeAttribute("dir"));
  await page.evaluate(() => document.documentElement.style.fontSize = "");
  await page.locator("[data-site-lang-toggle]").click();
  await expect(count).toHaveText("11 topics");
  await expect(remove("Remove 草稿")).toBeVisible();
  for (let i = 0; i < 10; i++) await field.press("Backspace");
  await expect(count).toHaveText("1 topic");
  await remove("Remove dioxus").press("Space");
  await expect(count).toHaveText("0 topics");
  await expect(view.getByRole("list")).toHaveCount(0);
  await checkExampleRing(field, field.locator(".."));
  await page.setViewportSize(viewport);
}

async function checkCalendarLanguage(page) {
  await page.setViewportSize({ width: 320, height: 640 });
  const article = await visit(page, "/components/calendar?lang=en");
  const preview = (name) => article.locator(`[data-example-module="calendar_${name}"] [data-site-example-preview]`);
  const month = preview("month");
  const wheel = preview("wheel");
  const day = (root, date) => root.locator(`[data-date="${date}"]`);
  const stop = (root) => root.locator('[role=gridcell][tabindex="0"]');
  for (const button of await article.locator("[data-site-density-controls] button:last-child").all()) {
    await button.click();
  }
  for (const root of [month, wheel]) await checkCalendarFocus(root);
  // Home on a Sunday already at the start of the week must not leave
  // a focus request that the next change in a different grid can take.
  const sunday = day(month, "2026-10-11");
  await day(month, "2026-10-15").press("Home");
  await expect(sunday).toBeFocused();
  await sunday.press("Home");
  const monthWheel = wheel.getByRole("listbox", { name: "Month" });
  await monthWheel.press("ArrowDown");
  await expect(day(wheel, "2026-11-15")).toHaveAttribute("aria-selected", "true");
  await expect(monthWheel).toBeFocused();
  await monthWheel.press("ArrowUp");
  await expect(day(wheel, "2026-10-15")).toHaveAttribute("aria-selected", "true");
  // A click on the original option can follow a drag. Release must
  // preserve the value reached by the gesture.
  await monthWheel.press("Home");
  await monthWheel.evaluate((el) => el.scrollIntoView({ block: "center", behavior: "instant" }));
  const currentMonth = monthWheel.locator('[aria-selected="true"]');
  await expect(currentMonth).toHaveText("01");
  await expect(currentMonth).toBeInViewport();
  const column = await monthWheel.boundingBox();
  const x = column.x + column.width / 2;
  const y = column.y + column.height / 2;
  const centered = () => expect.poll(async () => currentMonth.evaluate((el) => {
    const box = el.getBoundingClientRect();
    const list = el.closest('[role=listbox]').getBoundingClientRect();
    return Math.abs(box.top + box.height / 2 - list.top - list.height / 2) < 1;
  })).toBe(true);
  await centered();
  await page.mouse.move(x, y);
  await page.mouse.down();
  await page.mouse.move(x, y - 53);
  await expect(currentMonth).toHaveText("03");
  await centered();
  await page.mouse.up();
  await expect(currentMonth).toHaveText("03");
  await monthWheel.getByRole("option", { name: "04" }).click();
  await expect(currentMonth).toHaveText("04");
  await monthWheel.press("PageDown");
  await monthWheel.press("ArrowDown");
  await expect(currentMonth).toHaveText("10");
  for (const root of [month, wheel]) {
    const thirteenth = day(root, "2026-10-13");
    const box = await thirteenth.evaluate((el) => {
      el.scrollIntoView({ block: "center", behavior: "instant" });
      return el.getBoundingClientRect().toJSON();
    });
    assert.equal(box.height, 44);
    await page.mouse.click(Math.floor(box.right - 1), box.y + 22);
    await expect(thirteenth).toHaveAttribute("aria-selected", "true");
    await expect(stop(root)).toHaveAttribute("data-date", "2026-10-13");
    await thirteenth.press("ArrowRight");
    await expect(day(root, "2026-10-14")).toBeFocused();
    await expect(root.getByRole("status")).toContainText("2026-10-13");
    await day(root, "2026-10-31").click();
    await day(root, "2026-10-31").press("ArrowRight");
    await expect(day(root, "2026-11-01")).toBeFocused();
    await expect(stop(root)).toHaveAttribute("data-date", "2026-11-01");
    await expect(root.getByRole("status")).toHaveText("Selected: 2026-10-31");
  }
  const next = month.getByRole("button", { name: "Next month" });
  await next.press("Enter");
  await expect(next).toBeFocused();
  await expect(stop(month)).toHaveAttribute("data-date", "2026-12-01");
  await page.locator("[data-site-lang-toggle]").click();
  await expect(month.getByRole("grid")).toHaveAccessibleName("2026年12月");
  for (const root of [month, wheel]) {
    await expect(root.getByRole("columnheader")).toHaveText(["日", "一", "二", "三", "四", "五", "六"]);
    await expect(root.getByRole("status")).toHaveText("已选日期：2026-10-31");
  }
  await month.getByRole("button", { name: "上个月" }).click();
  await expect(stop(month)).toHaveAttribute("data-date", "2026-11-01");
  await stop(month).press("PageUp");
  await expect(day(month, "2026-10-01")).toBeFocused();
  await stop(month).press("Enter");
  await expect(month.getByRole("status")).toContainText("2026-10-01");
  const year = wheel.getByRole("combobox", { name: "年", exact: true });
  await year.selectOption("2028");
  await wheel.getByRole("combobox", { name: "月", exact: true }).selectOption("1");
  await expect(stop(wheel)).toHaveAttribute("data-date", "2028-01-01");
  await day(wheel, "2028-01-31").click();
  const months = wheel.getByRole("listbox", { name: "月", exact: true });
  await months.press("ArrowDown");
  await expect(wheel.getByRole("status")).toContainText("2028-02-29");
  await wheel.getByRole("listbox", { name: "年", exact: true }).press("ArrowDown");
  await expect(stop(wheel)).toHaveAttribute("data-date", "2029-02-28");
  await expect(wheel.getByRole("listbox", { name: "日", exact: true }).getByRole("option")).toHaveCount(28);
  await page.locator("[data-site-lang-toggle]").click();
  await expect(wheel.getByRole("status")).toHaveText("Selected: 2029-02-28");
  await expect(wheel.getByRole("combobox", { name: "Year" })).toHaveValue("2029");
  await page.setViewportSize(viewport);
}

async function checkDatePickerLanguage(page) {
  await page.setViewportSize({ width: 320, height: 640 });
  const article = await visit(page, "/components/date-picker?lang=en");
  const previews = article.locator("[data-site-example-preview]");
  const input = previews.getByRole("textbox");
  const basic = previews.first().locator("[aria-haspopup=dialog]");
  const trigger = previews.last().locator("[aria-haspopup=dialog]");
  for (const button of await article.locator("[data-site-density-controls] button:last-child").all()) {
    await button.click();
  }
  await checkDatePickerFocus(previews.first(), "date_picker_basic");
  await checkDatePickerFocus(previews.last(), "date_picker_input");
  await expect(basic).toHaveText("Pick a date");
  await expect(input).toHaveAccessibleName("Start date");
  await input.fill("02/29/2028");
  await page.locator("[data-site-lang-toggle]").click();
  await expect(input).toHaveAccessibleName("开始日期");
  await expect(input).toHaveValue("02/29/2028");
  await expect(trigger).toHaveAccessibleName("打开日历");
  await expect(basic).toHaveText("选择日期");
  await page.setViewportSize({ width: 320, height: 740 });
  await trigger.press("Enter");
  const typedPanel = previews.last().getByRole("dialog");
  await expect(typedPanel.locator('[tabindex="0"][role=gridcell]')).toBeFocused();
  // A shrink-to-fit fixed panel can change width when placed. If
  // focus then scrolls it, the last day can move during a tap.
  const bounds = await typedPanel.boundingBox();
  assert.ok(bounds.x >= 8 && bounds.x + bounds.width <= 312, JSON.stringify(bounds));
  await page.keyboard.press("Escape");
  await expect(trigger).toBeFocused();
  await page.setViewportSize({ width: 320, height: 320 });
  for (const opener of [basic, trigger]) {
    const typed = opener === trigger;
    const selected = typed ? "2028-02-29" : "2026-10-15";
    const target = typed ? "2028-03-29" : "2026-11-15";
    const dialog = article.getByRole("dialog");
    const stop = dialog.locator('[role=gridcell][tabindex="0"]');
    await opener.press("Enter");
    await expect(stop).toBeFocused();
    await expect(stop).toHaveAttribute("data-date", selected);
    await expect(dialog).toBeInViewport({ ratio: 0.99 });
    await expect(stop).toBeInViewport();
    await dialog.getByRole("button", { name: "下个月" }).press("Enter");
    await expect(stop).toHaveAttribute("data-date", target);
    await page.keyboard.press("Escape");
    await expect(opener).toBeFocused();
    if (typed) await expect(input).toHaveValue("02/29/2028");
    else await expect(basic).toHaveText("选择日期");
    await opener.press("Enter");
    await expect(stop).toBeFocused();
    await expect(stop).toHaveAttribute("data-date", selected);
    await stop.press("PageDown");
    await expect(dialog.locator(`[data-date="${target}"]`)).toBeFocused();
    const box = await stop.boundingBox();
    assert.equal(box.height, 44);
    await page.mouse.click(Math.floor(box.x + box.width - 1), box.y + 22);
    await expect(dialog).toBeHidden();
    if (typed) await expect(input).toHaveValue("03/29/2028");
    else await expect(basic).toHaveText(target);
    await opener.press("Enter");
    await expect(stop).toBeFocused();
    await expect(stop).toHaveAttribute("aria-selected", "true");
    await expect(stop).toHaveAttribute("data-date", target);
    await page.keyboard.press("Escape");
    await expect(opener).toBeFocused();
  }
  await page.locator("[data-site-lang-toggle]").click();
  await expect(basic).toHaveText("2026-11-15");
  await expect(input).toHaveValue("03/29/2028");
  await input.fill("02/29/2027");
  await expect(input).toHaveAttribute("aria-invalid", "true");
  await page.setViewportSize(viewport);
}

async function checkDateTimeLanguage(page) {
  await page.setViewportSize({ width: 320, height: 568 });
  const article = await visit(page, "/components/date-time-picker?lang=en");
  const panels = article.locator("[data-site-example-preview]");
  const meeting = panels.first();
  const wheels = panels.last();
  const trigger = meeting.locator("[aria-haspopup=dialog]");
  const dialog = meeting.getByRole("dialog");
  const stop = dialog.locator('[role=gridcell][tabindex="0"]');
  const input = wheels.getByRole("textbox");
  const status = wheels.getByRole("status");
  for (const button of await article.locator("[data-site-density-controls] button:last-child").all()) {
    await button.click();
  }
  await checkDatePickerFocus(meeting, "date_time_picker_calendar");
  await checkDatePickerFocus(wheels, "date_time_picker_wheel");
  const groups = await wheels.locator("[data-date-time-wheel] [role=listbox]").evaluateAll(
    (columns) => columns.map((el) => Math.round(el.getBoundingClientRect().top)),
  );
  assert.equal(groups.length, 5);
  assert.equal(new Set(groups.slice(0, 3)).size, 1, "Keep year, month and day together");
  assert.equal(groups[3], groups[4], "Keep hours and minutes together");
  await trigger.press("Enter");
  await expect(stop).toBeFocused();
  await expect(dialog).toBeInViewport({ ratio: 0.99 });
  await dialog.getByRole("combobox", { name: "Month" }).selectOption("11");
  await expect(stop).toHaveAttribute("data-date", "2026-11-15");
  await stop.press("Enter");
  await dialog.getByRole("listbox", { name: "Minute" }).press("ArrowDown");
  await dialog.getByRole("button", { name: "Done" }).press("Enter");
  await expect(dialog).toBeHidden();
  await expect(trigger).toHaveText("2026-11-15 14:35");
  await input.fill("2028-02-29 18:07");
  await input.blur();
  await page.locator("[data-site-lang-toggle]").click();
  await expect(trigger).toHaveAccessibleName("会议时间");
  await expect(trigger).toHaveText("2026-11-15 14:35");
  await trigger.press("Enter");
  await expect(stop).toBeFocused();
  await expect(stop).toHaveAttribute("data-date", "2026-11-15");
  await expect(dialog.getByRole("listbox", { name: "分钟" }).locator('[aria-selected=true]')).toHaveText("35");
  await dialog.getByRole("button", { name: "重置" }).click();
  await expect(stop).toHaveAttribute("data-date", "2026-10-15");
  await dialog.getByRole("button", { name: "完成" }).click();
  await expect(dialog).toBeHidden();
  await expect(trigger).toHaveText("2026-10-15 14:30");
  await expect(input).toHaveValue("2028-02-29 18:07");
  await wheels.getByRole("listbox", { name: "年", exact: true }).press("ArrowDown");
  await expect(input).toHaveValue("2029-02-28 18:07");
  await wheels.getByRole("listbox", { name: "秒", exact: true }).press("ArrowDown");
  await expect(status.last()).toHaveText("时间：09:15:01");
  await expect(status.first()).toHaveText("已选时间：2029-02-28 18:07");
  await input.fill("2040-10-15 18:07");
  await expect(input).toHaveAttribute("aria-invalid", "true");
  await expect(status.first()).toContainText("2020");
  await input.clear();
  await expect(status.first()).toHaveText("未选择日期和时间");
  await wheels.getByRole("listbox", { name: "日", exact: true }).press("ArrowDown");
  await expect(input).toHaveValue("2026-10-16 14:30");
  await page.locator("[data-site-lang-toggle]").click();
  await expect(status.last()).toHaveText("Time: 09:15:01");
  await expect(input).toHaveValue("2026-10-16 14:30");
  await page.setViewportSize(viewport);
}

async function checkPanelLanguage(page) {
  await page.setViewportSize({ width: 320, height: 568 });
  const toggle = page.locator("[data-site-lang-toggle]");
  const preview = (module) => page.locator(`[data-example-module="${module}"] [data-site-example-preview]`);
  const button = (root, name) => root.getByRole("button", { name, exact: true });
  await visit(page, "/components/drawer?lang=zh");
  const basic = preview("drawer_basic");
  const open = button(basic, "设置每日目标");
  const goal = basic.getByRole("dialog", { name: "运动目标" });
  // A previous display transition can leave the reopened panel without
  // a layout box for the first focus frame. Reproduce it without timers.
  await open.evaluate(async (trigger) => {
    trigger.focus();
    trigger.click();
    await new Promise(requestAnimationFrame);
    const panel = document.getElementById(trigger.getAttribute("aria-controls"));
    if (panel.hidden || document.activeElement !== trigger) throw new Error("Missed the opening frame");
    panel.style.transition = "none";
    panel.style.display = "none";
    await new Promise(requestAnimationFrame);
    panel.style.removeProperty("display");
    panel.style.removeProperty("transition");
  });
  await expect(button(goal, "减少目标")).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(open).toBeFocused();
  for (const exit of ["取消", "Escape", "提交"]) {
    await open.press("Enter");
    await expect(button(goal, "减少目标")).toBeFocused();
    await expect(goal.getByText("350")).toBeVisible();
    await button(goal, "增加目标").press("Enter");
    await expect(goal.getByText("360")).toBeVisible();
    if (exit === "Escape") await page.keyboard.press(exit);
    else await button(goal, exit).press("Enter");
    await expect(open).toBeFocused();
    await expect(basic.getByRole("status")).toHaveText(exit === "提交" ? "每日目标：360" : "每日目标：350");
  }
  const actions = preview("drawer_actions");
  await button(actions, "打开操作列表").press("Enter");
  const list = actions.getByRole("dialog", { name: "项目操作" });
  await expect(list.getByRole("button", { name: /复制分享链接/ })).toBeFocused();
  await list.getByRole("button", { name: /导出 CSV 报表/ }).press("Enter");
  await expect(actions.getByRole("status")).toHaveText("上次操作：导出 CSV 报表");
  await toggle.click();
  await expect(actions.getByRole("status")).toHaveText("Last action: Export CSV report");
  await expect(basic.getByRole("status")).toHaveText("Daily goal: 360");
  await button(basic, "Set daily goal").press("Enter");
  await expect(button(basic, "Decrease")).toBeFocused();
  await button(basic, "Decrease").press("Enter");
  await expect(basic.getByRole("dialog").getByText("350")).toBeVisible();
  await button(basic, "Cancel").press("Enter");

  await visit(page, "/components/sheet?lang=zh");
  const sides = preview("sheet_side");
  const panel = sides.getByRole("dialog", { name: "面板位置" });
  for (const [label, edge] of [["左侧", "Left"], ["右侧", "Right"], ["顶部", "Top"], ["底部", "Bottom"]]) {
    await button(sides, label).press("Enter");
    await expect(button(panel, "完成")).toBeFocused();
    await expect(panel).toHaveAttribute("data-side", edge.toLowerCase());
    await expect(panel.locator("code")).toHaveText("SheetSide::" + edge);
    await expect(button(panel, "关闭")).toBeInViewport({ ratio: 1 });
    await button(panel, "完成").press("Enter");
    await expect(button(sides, label)).toBeFocused();
  }
  const filters = preview("sheet_filter");
  const filter = filters.getByRole("dialog", { name: "筛选商品" });
  await filters.getByRole("button", { name: /筛选.*1/ }).press("Enter");
  await expect(filter.getByLabel("关键词")).toBeFocused();
  await filter.getByLabel("关键词").fill("白鹭 A-42");
  await filter.getByRole("switch", { name: "仅看特价" }).press("Space");
  await button(filter, "应用筛选").press("Enter");
  await expect(filters.getByRole("status")).toHaveText("已启用 3 项筛选");
  await toggle.click();
  await expect(filters.getByRole("status")).toHaveText("3 active filters");
  await filters.getByRole("button", { name: /Filters.*3/ }).press("Enter");
  await expect(filters.getByLabel("Keyword")).toHaveValue("白鹭 A-42");
  await expect(filters.getByRole("switch", { name: "On sale" })).toBeChecked();
  await button(filters, "Reset").press("Enter");
  await button(filters, "Close").press("Enter");
  await expect(filters.getByRole("status")).toHaveText("0 active filters");
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
  await page.setViewportSize(viewport);
}

async function checkAlertLanguage(page) {
  await page.setViewportSize({ width: 320, height: 375 });
  const article = await visit(page, "/components/alert-dialog?lang=en");
  for (const demo of ["confirm", "input"]) {
    const card = article.locator(`[data-example-module="alert_dialog_${demo}"]`);
    await card.locator("[data-site-density-controls] button").last().click();
    await checkAlertDialogFocus(card.locator("[data-site-example-preview]"), demo === "input");
  }
  await page.setViewportSize({ width: 320, height: 568 });
  const toggle = page.locator("[data-site-lang-toggle]");
  await toggle.click();
  const confirm = article.locator('[data-example-module="alert_dialog_confirm"] [data-site-example-preview]');
  const remove = confirm.getByRole("button", { name: "删除项目" });
  const warning = confirm.getByRole("alertdialog", { name: "删除项目？" });
  await expect(confirm.getByRole("status")).toHaveText("结果：待确认");
  for (const [button, zh, en] of [["取消", "已取消", "cancelled"], ["删除", "已删除", "deleted"]]) {
    await remove.press("Enter");
    await expect(warning).toHaveAccessibleDescription(/永久删除/);
    await expect(warning.getByRole("button", { name: "取消" })).toBeFocused();
    await warning.getByRole("button", { name: button, exact: true }).press("Enter");
    await expect(remove).toBeFocused();
    await expect(confirm.getByRole("status")).toHaveText("结果：" + zh);
    await toggle.click();
    await expect(confirm.getByRole("status")).toHaveText("Result: " + en);
    await toggle.click();
  }

  const transfer = article.locator('[data-example-module="alert_dialog_input"] [data-site-example-preview]');
  const open = transfer.getByRole("button", { name: "转移工作区" });
  const panel = transfer.getByRole("alertdialog");
  const slug = panel.getByLabel("工作区标识");
  const submit = panel.getByRole("button", { name: "确认转移" });
  await open.press("Enter");
  await expect(panel).toHaveAccessibleName("确认转移工作区");
  await expect(slug).toBeFocused();
  await expect(panel).toHaveAccessibleDescription(/acme-prod/);
  await expect(submit).toBeDisabled();
  await slug.fill("acme-pro");
  await expect(submit).toBeDisabled();
  await slug.press("Escape");
  await expect(open).toBeFocused();
  await toggle.click();
  await focusEarlyDialogAction(transfer.getByRole("button", { name: "Transfer workspace" }));
  await expect(panel.getByLabel("Workspace slug")).toHaveValue("acme-pro");
  await expect(panel.getByRole("button", { name: "Cancel" })).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(transfer.getByRole("status")).toHaveText("Status: transfer cancelled");
  await toggle.click();
  await expect(transfer.getByRole("status")).toHaveText("状态：已取消转移");
  await open.press("Enter");
  await expect(slug).toHaveValue("");
  await slug.fill(" acme-prod ");
  await expect(submit).toBeEnabled();
  await submit.press("Enter");
  await expect(open).toBeFocused();
  await expect(transfer.getByRole("status")).toHaveText("状态：已安排转移");
  await toggle.click();
  await expect(transfer.getByRole("status")).toHaveText("Status: transfer scheduled");
  await page.setViewportSize(viewport);
}

async function checkDialogHeaders(page) {
  await page.setViewportSize({ width: 320, height: 375 });
  for (const [component, modules] of Object.entries({
    dialog: ["dialog_form", "dialog_share"],
    sheet: ["sheet_side", "sheet_filter"],
    drawer: ["drawer_basic", "drawer_actions"],
  })) {
    const article = await visit(page, `/components/${component}?lang=zh`);
    if (component === "drawer") await page.locator("#site-theme").selectOption("acid");
    for (const module of modules) {
      const card = article.locator(`[data-example-module="${module}"]`);
      await card.locator("[data-site-density-controls] button").last().click();
      await checkDialogCloseFocus(card.locator("[data-site-example-preview]"), module);
    }
    if (component === "drawer") await page.locator("#site-theme").selectOption("system");
  }
}

async function checkDialogLanguage(page) {
  await page.setViewportSize({ width: 320, height: 568 });
  const article = await visit(page, "/components/dialog?lang=zh");
  const form = article.locator('[data-example-module="dialog_form"]');
  const trigger = form.getByRole("button", { name: "重命名项目" });
  await checkEarlyDialogClose(trigger);
  await checkEarlyDialogClose(trigger, page.locator("[data-site-lang-toggle]"));
  await trigger.press("Enter");
  const panel = form.getByRole("dialog", { name: "重命名项目" });
  const field = panel.getByLabel("项目名称");
  await expect(field).toBeFocused();
  await field.fill("白鹭 Egret");
  await panel.getByRole("button", { name: "保存" }).press("Enter");
  await expect(trigger).toBeFocused();
  await expect(form.getByText("项目：白鹭 Egret")).toBeVisible();
  await trigger.press("Enter");
  await expect(field).toBeFocused();
  await expect(field).toHaveValue("白鹭 Egret");
  await panel.getByRole("button", { name: "关闭" }).press("Enter");
  await expect(trigger).toBeFocused();

  const terms = article.locator('[data-example-module="dialog_scrollable"]');
  await terms.getByRole("button", { name: "查看发布条款" }).press("Enter");
  const review = terms.getByRole("dialog", { name: "发布清单与条款" });
  await expect(review).toHaveAccessibleDescription(/确认发布/);
  assert.ok(await review.locator('[tabindex="0"]').evaluate((n) => n.scrollHeight > n.clientHeight));
  await review.getByRole("button", { name: "同意并发布" }).press("Enter");
  await expect(terms.getByRole("status")).toHaveText("已接受条款。");

  const share = article.locator('[data-example-module="dialog_share"]');
  await share.getByRole("button", { name: "触控", exact: true }).click();
  await share.getByRole("button", { name: "分享预览" }).press("Enter");
  const link = share.getByRole("dialog", { name: "分享链接" });
  const copy = link.getByRole("button", { name: /复制/ });
  const lines = () => copy.evaluate((button) => {
    const range = document.createRange();
    range.selectNodeContents(button);
    return new Set([...range.getClientRects()].map((rect) => rect.top)).size;
  });
  assert.equal(await lines(), 1, "Copy should fit on one line");
  await page.evaluate(() => navigator.clipboard.writeText("pending"));
  await copy.click();
  await expect(link.getByRole("status")).toHaveText("链接已复制，可以粘贴了。");
  assert.equal(await lines(), 1, "Copied should fit on one line");
  await expect(copy).toBeInViewport({ ratio: 1 });
  assert.equal(await page.evaluate(() => navigator.clipboard.readText()), await link.getByLabel("预览链接").inputValue());
  await link.getByRole("button", { name: "关闭" }).press("Enter");
  await page.locator("[data-site-lang-toggle]").click();
  await expect(terms.getByRole("status")).toHaveText("Terms accepted.");
  await expect(form.getByText("Project: 白鹭 Egret")).toBeVisible();
  await form.getByRole("button", { name: "Rename project" }).press("Enter");
  await form.getByLabel("Name", { exact: true }).fill("Egret".repeat(40));
  await form.getByRole("button", { name: "Save" }).press("Enter");
  assert.ok(await form.evaluate((node) => node.scrollWidth <= node.clientWidth));
  await share.getByRole("button", { name: "Share preview" }).press("Enter");
  await expect(share.getByRole("status")).toBeEmpty();
  await share.getByRole("button", { name: "Close", exact: true }).press("Enter");
  await page.setViewportSize(viewport);
}

async function checkExampleLayout(page) {
  const sheets = await visit(page, "/components/sheet?lang=en");
  const sides = sheets.locator('[data-example-module="sheet_side"]');
  const panel = sides.locator('[aria-modal="true"]');
  await sides.evaluate((node) => node.style.setProperty("--dxui-duration-fast", "2s"));
  for (const side of ["Left", "Top", "Bottom", "Right"]) {
    const trigger = sides.getByRole("button", { name: side, exact: true });
    await trigger.press("Enter");
    await expect(panel).toHaveAttribute("data-side", side.toLowerCase());
    await expect(sides.getByRole("button", { name: "Done" })).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(trigger).toBeFocused();
    await expect(panel).toHaveAttribute("data-state", "closed");
    assert.equal(await panel.getAttribute("data-side"), side.toLowerCase());
  }
  const article = await visit(page, "/components/dialog?lang=en");
  await expect(article.getByRole("group", { name: "Example installation" })).toHaveCount(1);
  const card = article.locator('[data-example-module="dialog_form"]');
  const rename = card.getByRole("button", { name: "Rename project" });
  for (const width of [320, 360, 375, 390, 768, 1280]) {
    await page.setViewportSize({ width, height: width === 320 ? 568 : 740 });
    await expect(rename).toBeInViewport({ ratio: 1 });
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), width);
  }
  await page.setViewportSize({ width: 320, height: 740 });
  await rename.press("Enter");
  const dialog = card.getByRole("dialog");
  await dialog.getByLabel("Name", { exact: true }).fill("Example");
  await dialog.getByRole("button", { name: "Save" }).press("Enter");
  await expect(rename).toBeFocused();
  await card.getByRole("button", { name: "Touch", exact: true }).click();
  await expect(rename).toHaveCSS("min-height", "48px");
  const terms = article.locator('[data-example-module="dialog_scrollable"]');
  await expect(terms.getByRole("button", { name: "Default" })).toHaveAttribute("aria-pressed", "true");
  await article.locator('[data-example-mode="source"]').click();
  await expect(article.locator("[data-example-commands]")).toHaveCount(3);
  await expect(terms.locator("[data-example-commands]")).toContainText("dxui add dialog button");
  await expect(terms.locator("[data-example-entry]")).not.toContainText("UiDensity");
  const summary = card.locator("[data-example-cargo] summary");
  await summary.press("Enter");
  await checkExampleOutline(summary);
  await page.locator("[data-site-lang-toggle]").click();
  await expect(card.getByText("项目：Example")).toBeVisible();
  await card.getByRole("tab", { name: "代码", exact: true }).click();
  const manifest = card.locator("[data-example-manifest]");
  await expect(manifest).toBeVisible();
  const entry = card.locator("[data-example-entry]");
  const source = card.locator("[data-site-example-source]");
  for (const local of [true, false]) {
    await article.locator(local ? '[data-example-mode="source"]' : '[data-example-mode="crate"]').click();
    await expect(article.locator("[data-example-commands]")).toHaveCount(local ? 3 : 0);
    await expect(card.locator("[data-example-commands]")).toHaveCount(local ? 1 : 0);
    await expect(source).toContainText(local ? "use crate::components::ui" : "use dioxus_shadcn::");
    await expect(manifest).toContainText(local ? "serde_json" : '"dialog", "button", "input", "label"');
    await expect(entry).toContainText(local ? "ui::density::DensityProvider" : "dioxus_shadcn::DensityProvider");
    await summary.press("Space");
    await expect(manifest).toBeHidden();
    await checkExampleOutline(summary);
    await page.keyboard.press("Enter");
    await expect(manifest).toBeVisible();
    await checkExampleOutline(summary);
    const commands = card.locator("[data-example-commands]");
    for (const block of local ? [commands, manifest, entry] : [manifest, entry]) {
      if (block !== manifest) {
        await page.keyboard.press("Tab");
        await expect(block.getByRole("link")).toBeFocused();
      }
      await page.keyboard.press("Tab");
      await expect(block.locator("[data-site-copy]")).toBeFocused();
      await page.keyboard.press("Enter");
      await expect.poll(() => page.evaluate(() => navigator.clipboard.readText())).toBe(await block.locator("code").textContent());
    }
    await expect(entry).toContainText("UiDensity::Touch");
    await expect(entry).toContainText('DialogFormDemo { zh: true, name: "Example".to_string() }');
  }
  await card.getByRole("button", { name: "紧凑", exact: true }).click();
  await expect(entry).toContainText("UiDensity::Compact");
  await card.getByRole("tab", { name: "预览", exact: true }).click();
  await expect(card.getByText("项目：Example")).toBeVisible();
  for (const id of ["api", "keyboard", "accessibility", "install", "related"]) {
    await article.locator('a[href="#' + id + '"]').first().click();
    await expect(article.locator("#" + id)).toBeFocused();
    await expect(article.locator("#" + id)).toBeInViewport({ ratio: 1 });
  }
  await expect(article.locator('a[href="/blocks/schedule"]')).toBeVisible();
  await page.setViewportSize({ width: 640, height: 800 });
  await visit(page, "/components/dialog?lang=zh#api");
  await expect(page.locator("#api")).toBeFocused();
  await expect(page).toHaveURL(/#api$/);
  await page.evaluate(() => document.body.style.zoom = "200%");
  await expect(page.locator("[data-site-lang-toggle]")).toBeInViewport({ ratio: 1 });
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 640);
  assert.deepEqual(await accessibilityViolations(page), []);
  await visit(page, "/components/badge?lang=en");
  await expect(page.locator('[data-example-module="badge_variants"] [data-site-density-controls]')).toHaveCount(0);
  await page.setViewportSize(viewport);
  console.log("Dialog preview, copy modes, density, localization, links and narrow layouts passed");
}

async function checkFileInputLanguage(page) {
  const article = await visit(page, "/components/file-input?lang=en");
  const card = article.locator('[data-example-module="file_input_upload"]');
  const documents = card.locator("[data-site-example-preview]");
  await card.locator("[data-site-density-controls] button").last().click();
  const drop = article.locator('[data-example-module="file_input_dropzone"]');
  const area = drop.locator("[data-site-example-preview]");
  await drop.locator("[data-site-density-controls] button").last().click();
  await checkFieldFocus(documents, 1);
  for (const lang of ["en", "zh"]) {
    if (lang === "zh") {
      const input = documents.locator("input");
      await input.setInputFiles({ name: "文档.md", mimeType: "text/plain", buffer: Buffer.from("x") });
      await area.locator("input").setInputFiles({ name: "notes.md", mimeType: "text/plain", buffer: Buffer.from("x") });
      await expect(area.getByRole("list", { name: "Skipped files" })).toContainText("Unsupported format");
      await area.locator("button").press("Space");
      await page.locator("[data-site-lang-toggle]").click();
      await expect(documents.getByRole("listitem")).toHaveText("文档.md");
      expect(await input.evaluate((el) => el.files[0]?.name)).toBe("文档.md");
      await expect(area.getByRole("list", { name: "已跳过的文件" })).toContainText("不支持的格式");
      await expect(area.getByRole("status")).toHaveText("已选择 5 个文件");
      await expect(area.getByRole("list", { name: "已选择的文件" })).toContainText("ok.png");
      await expect(area.locator("input")).toBeDisabled();
    }
    for (const [width, size] of [[viewport.width, "100%"], [320, "200%"]]) {
      await page.setViewportSize({ width, height: 560 });
      await page.evaluate((size) => { document.documentElement.style.fontSize = size; }, size);
      await checkDocumentPicker(documents, lang);
    }
    if (lang === "zh") {
      // Run the full batch again with a clean selection.
      await visit(page, "/components/file-input?lang=zh");
      await drop.locator("[data-site-density-controls] button").last().click();
      await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
    }
    await checkDropzone(area, lang);
    await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
  }
  await page.setViewportSize(viewport);
}

async function checkAlertExamples(page) {
  const article = await visit(page, "/components/alert?lang=en");
  const preview = (module) => article.locator(`[data-example-module="${module}"] [data-site-example-preview]`);
  const actions = preview("alert_actions");
  await article.locator('[data-example-module="alert_actions"] [data-site-density-controls] button').last().click();
  for (const lang of ["en", "zh"]) {
    if (lang === "zh") {
      await actions.getByRole("button", { name: "Dismiss" }).press("Space");
      await page.locator("[data-site-lang-toggle]").click();
      await expect(actions.getByRole("alert")).toHaveCount(1);
      await expect(actions.getByRole("alert")).toContainText("第 2 次重试已排队。");
      await actions.getByRole("button", { name: "显示更新通知" }).press("Enter");
      await expect(actions.getByRole("button", { name: "关闭" })).toBeFocused();
    }
    for (const [width, size] of [[viewport.width, "100%"], [320, "200%"]]) {
      await page.setViewportSize({ width, height: 560 });
      await page.evaluate((size) => { document.documentElement.style.fontSize = size; }, size);
      for (const module of ["alert_variants", "alert_status"]) {
        await checkAlertMessages(preview(module), module, lang);
      }
    }
    await checkAlertActions(actions, lang, lang === "zh" ? 2 : 0);
    await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
  }
  await page.setViewportSize(viewport);
}

async function checkStatusExamples(page) {
  await page.setViewportSize({ width: 320, height: 560 });
  for (const [slug, modules] of [
    ["status", ["status_presence", "status_sizes"]],
    ["spinner", ["spinner_sizes"]],
    ["loading", ["loading_variants"]],
  ]) {
    const article = await visit(page, "/components/" + slug + "?lang=en");
    await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
    for (const lang of ["en", "zh"]) {
      if (lang === "zh") await page.locator("[data-site-lang-toggle]").press("Enter");
      for (const module of modules) {
        await checkStatusExample(article.locator(`[data-example-module="${module}"] [data-site-example-preview]`), module, lang);
      }
    }
  }
  await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
  await page.setViewportSize(viewport);
}

async function checkAspectRatioLanguage(page) {
  const article = await visit(page, "/components/aspect-ratio?lang=en");
  const root = article.locator("[data-site-example-preview]");
  await checkAspectRatioExample(root, "en", "side-by-side");
  // Exercise a narrow embed without changing the desktop viewport.
  await root.evaluate((el) => { el.style.width = "206px"; });
  await checkAspectRatioExample(root, "en");
  await page.locator("[data-site-lang-toggle]").press("Enter");
  await root.evaluate((el) => { el.dir = "rtl"; });
  await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
  try {
    await checkAspectRatioExample(root, "zh");
  } finally {
    await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
  }
}

async function checkDirectionLanguage(page) {
  const article = await visit(page, "/components/direction?lang=en");
  const root = article.locator("[data-site-example-preview]");
  await expect(root.getByRole("button", { pressed: true })).toHaveText("Right to left");
  await checkDirectionExample(root, "en");
  await root.getByRole("button", { name: "Left to right" }).press("Enter");
  await root.evaluate((el) => { el.dir = "rtl"; });
  await page.locator("[data-site-lang-toggle]").press("Enter");
  await page.setViewportSize({ width: 320, height: 560 });
  await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
  try {
    await expect(root.getByRole("button", { pressed: true })).toHaveText("从左到右");
    await expect(root.getByRole("tabpanel")).toContainText("集市");
    await checkDirectionExample(root, "zh");
  } finally {
    await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
    await page.setViewportSize(viewport);
  }
}

async function checkStackLanguage(page) {
  const article = await visit(page, "/components/stack?lang=en");
  const root = article.locator("[data-site-example-preview]");
  const layers = root.locator("figure > .inline-grid > *");
  await root.evaluate((el) => { el.dir = "rtl"; });
  await checkStackExample(root, "en");
  await root.evaluate((el) => { el.dataset.dxuiMotion = "off"; });
  await expect(layers.last()).toHaveCSS("transition-property", "none");
  // Bypass the demo controls to exercise inherited direction in the bundled CSS.
  const end = root.locator("figure > .inline-grid").last();
  await end.evaluate((el) => el.removeAttribute("dir"));
  await expect(layers.last()).toHaveCSS("translate", /^-/);
  await end.evaluate((el) => { el.dir = "ltr"; });
  await root.evaluate((el) => { delete el.dataset.dxuiMotion; });
  await page.locator("[data-site-lang-toggle]").press("Enter");
  await page.setViewportSize({ width: 320, height: 560 });
  await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
  await page.emulateMedia({ reducedMotion: "reduce" });
  try {
    await checkStackExample(root, "zh");
    await expect(layers.last()).toHaveCSS("transition-property", "none");
  } finally {
    await page.emulateMedia({ reducedMotion: null });
    await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
    await page.setViewportSize(viewport);
  }
}

async function checkHoverGalleryLanguage(page) {
  const article = await visit(page, "/components/hover-gallery?lang=en");
  const root = article.locator("[data-site-example-preview]");
  await page.setViewportSize({ width: 320, height: 560 });
  await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
  await checkHoverGalleryExample(root, "en");
  await page.locator("[data-site-lang-toggle]").press("Enter");
  await expect(root.getByRole("img")).toHaveAccessibleName("相机背面和取景屏");
  await root.evaluate((el) => { el.dir = "rtl"; });
  await page.emulateMedia({ reducedMotion: "reduce" });
  try {
    await expect(root.locator("img").first()).toHaveCSS("transition-property", "none");
    await checkHoverGalleryExample(root, "zh");
  } finally {
    await page.emulateMedia({ reducedMotion: null });
    await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
    await page.setViewportSize(viewport);
  }
}

async function checkLinkLanguage(page) {
  const article = await visit(page, "/components/link?lang=en");
  const root = article.locator("[data-site-example-preview]");
  await page.setViewportSize({ width: 320, height: 560 });
  await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
  await checkLinkExample(root, "en");
  await page.locator("[data-site-lang-toggle]").press("Enter");
  await root.evaluate((el) => { el.dir = "rtl"; });
  await checkLinkExample(root, "zh");
  await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
  // At regular size the three-character Toast link needs a width floor too.
  await checkLinkExample(root, "zh");
  await page.setViewportSize(viewport);
}

async function checkMessageScrollerLanguage(page) {
  const article = await visit(page, "/components/message-scroller?lang=en");
  const root = article.locator("[data-site-example-preview]");
  await article.locator("[data-site-density-controls] button").last().click();
  await page.setViewportSize({ width: 320, height: 560 });
  await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
  await checkMessageScrollerExample(root, "en");
  const panel = root.getByRole("region");
  await panel.evaluate((el) => { el.scrollTop = 0; });
  await expect(root.locator("[data-intent]")).toHaveAttribute("data-intent", "hold");
  await root.getByRole("button").first().press("Enter");
  await page.locator("[data-site-lang-toggle]").press("Enter");
  await expect(root.getByRole("status")).toHaveText("1 条未读");
  await expect(root.getByRole("listitem").last()).toHaveText("消息 13");
  await root.evaluate((el) => { el.dir = "rtl"; });
  await root.getByRole("button", { name: "跳到最新消息" }).click();
  await expect(panel).toBeFocused();
  await expect(root.locator("[data-intent]")).toHaveAttribute("data-intent", "follow");
  // At double text a large focus scroll margin can push the last row off a short screen.
  await page.setViewportSize({ width: 568, height: 320 });
  await panel.evaluate((el) => { el.scrollTop = 0; });
  await checkMessageScrollerExample(root, "zh");
  await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
  await page.setViewportSize(viewport);
}

async function checkCodeTabsLanguage(page) {
  const article = await visit(page, "/components/code-tabs?lang=en");
  const root = article.locator("[data-site-example-preview]");
  await article.locator("[data-site-density-controls] button").last().click();
  await page.setViewportSize({ width: 320, height: 560 });
  for (const lang of ["en", "zh"]) {
    if (lang === "zh") await page.locator("[data-site-lang-toggle]").press("Enter");
    await expect(root.getByRole("tab", { selected: true })).toHaveText(lang === "zh" ? "LaTeX" : "Typst");
    await root.evaluate((el, dir) => { el.dir = dir; }, lang === "zh" ? "rtl" : "ltr");
    for (const size of ["200%", "100%"]) {
      await page.evaluate((size) => { document.documentElement.style.fontSize = size; }, size);
      await checkCodeTabsExample(root, lang);
    }
  }
  await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
  await page.setViewportSize(viewport);
}

async function checkDiffLanguage(page) {
  const article = await visit(page, "/components/diff?lang=en");
  const root = article.locator("[data-site-example-preview]");
  await page.setViewportSize({ width: 320, height: 560 });
  for (const lang of ["en", "zh"]) {
    if (lang === "zh") await page.locator("[data-site-lang-toggle]").press("Enter");
    await expect(root.getByRole("slider")).toHaveValue(lang === "zh" ? "99" : "50");
    for (const size of ["200%", "100%"]) {
      await page.evaluate((size) => { document.documentElement.style.fontSize = size; }, size);
      await checkDiffExample(root, lang);
    }
  }
  await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
  await page.setViewportSize(viewport);
}

async function checkResizableLanguage(page) {
  const article = await visit(page, "/components/resizable?lang=en");
  const root = article.locator("[data-site-example-preview]");
  await article.locator("[data-site-density-controls] button").last().click();
  await page.setViewportSize({ width: 320, height: 560 });
  for (const lang of ["en", "zh"]) {
    if (lang === "zh") await page.locator("[data-site-lang-toggle]").press("Enter");
    await expect(root.getByRole("separator")).toHaveAttribute("aria-valuenow", lang === "zh" ? "70" : "35");
    for (const size of ["200%", "100%"]) {
      await page.evaluate((size) => { document.documentElement.style.fontSize = size; }, size);
      await checkResizableExample(root, lang);
    }
  }
  await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
  await page.setViewportSize(viewport);
}

async function checkFilterLanguage(page) {
  const article = await visit(page, "/components/filter?lang=en");
  const root = article.locator("[data-site-example-preview]");
  await page.setViewportSize({ width: 320, height: 560 });
  for (const lang of ["en", "zh"]) {
    if (lang === "zh") await page.locator("[data-site-lang-toggle]").press("Enter");
    await expect(root.getByRole("status")).toHaveText(lang === "zh" ? "已选 SSR" : "Selected Rust");
    for (const size of ["100%", "200%"]) {
      await page.evaluate((size) => { document.documentElement.style.fontSize = size; }, size);
      await checkFilterExample(root, lang);
    }
  }
  await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
  await page.setViewportSize(viewport);
}

async function checkFabLanguage(page) {
  const article = await visit(page, "/components/fab?lang=en");
  const root = article.locator("[data-site-example-preview]");
  await expect(root.getByRole("status")).toHaveText("Nothing yet");
  await page.setViewportSize({ width: 320, height: 560 });
  for (const lang of ["en", "zh"]) {
    if (lang === "zh") {
      await root.getByRole("button", { name: "Create" }).press("Enter");
      await page.locator("[data-site-lang-toggle]").press("Enter");
      await expect(root.getByRole("status")).toHaveText("已创建日程");
      await root.getByRole("button", { name: "照片" }).press("Escape");
    }
    for (const size of ["100%", "200%"]) {
      await page.evaluate((size) => { document.documentElement.style.fontSize = size; }, size);
      await checkFabExample(root, lang);
    }
  }
  await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
  await page.setViewportSize(viewport);
}

async function checkSliderExamples(page) {
  const article = await visit(page, "/components/slider?lang=en");
  const preview = (module) => article.locator(`[data-example-module="${module}"] [data-site-example-preview]`);
  const basic = preview("slider_basic");
  const range = preview("slider_range");
  for (const controls of await article.locator("[data-site-density-controls]").all()) {
    await controls.getByRole("button").last().click();
  }
  await page.setViewportSize({ width: 320, height: 560 });
  await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
  for (const lang of ["en", "zh"]) {
    if (lang === "zh") await page.locator("[data-site-lang-toggle]").press("Enter");
    await expect(basic.getByRole("slider").first()).toHaveAttribute("aria-valuenow", lang === "zh" ? "100" : "40");
    await expect(basic.getByRole("slider").last()).toHaveAttribute("aria-valuenow", lang === "zh" ? "100" : "50");
    await expect(range).toContainText(lang === "zh" ? "$40 – $200" : "$20 – $80");
    await checkSliderExample(basic, "slider_basic", lang);
    await checkSliderExample(range, "slider_range", lang);
  }
  await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
  await page.setViewportSize(viewport);
}

async function checkToastExamples(page) {
  const article = await visit(page, "/components/toast?lang=en");
  const preview = (module) => article.locator(`[data-example-module="${module}"] [data-site-example-preview]`);
  const undo = preview("toast_undo");
  const variants = preview("toast_variants");
  for (const controls of await article.locator("[data-site-density-controls]").all()) {
    await controls.getByRole("button").last().click();
  }
  await page.setViewportSize({ width: 320, height: 560 });
  await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
  for (const lang of ["en", "zh"]) {
    if (lang === "zh") {
      await variants.getByRole("button", { name: "Warning" }).press("Enter");
      const message = variants.getByRole("status");
      const timer = await message.getAttribute("data-dxui-dismiss-timer");
      await page.locator("[data-site-lang-toggle]").press("Enter");
      await expect(message).toContainText("配额即将用尽");
      await expect(message).toHaveAttribute("data-dxui-dismiss-timer", timer);
      await expect(variants.getByRole("region")).toHaveAttribute("data-placement", "top-center");
      await variants.getByRole("button", { name: "关闭通知" }).press("Enter");
      await expect(variants.getByRole("button", { name: "警告" })).toBeFocused();
      await expect(undo.locator("p")).toContainText("手动关闭");
    }
    await checkToastExample(undo, "toast_undo", lang);
    await checkToastExample(variants, "toast_variants", lang);
  }
  await page.mouse.move(1, 1);
  await undo.getByRole("button", { name: "归档消息" }).press("Enter");
  const outside = variants.getByRole("button", { name: "成功" });
  await outside.focus();
  await expect(undo.locator("p")).toContainText("自动关闭", { timeout: 8500 });
  await expect(outside).toBeFocused();
  await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
  await page.setViewportSize(viewport);
}

async function checkBadgeLanguage(page) {
  const article = await visit(page, "/components/badge?lang=en");
  const preview = (module) => article.locator(`[data-example-module="${module}"] [data-site-example-preview]`);
  const tags = preview("badge_composition");
  await article.locator('[data-example-module="badge_composition"] [data-site-density-controls] button').last().click();
  for (const lang of ["en", "zh"]) {
    if (lang === "zh") {
      await tags.getByRole("button", { name: /^Inbox/ }).press("Enter");
      await tags.getByRole("button", { name: "Remove Dioxus 0.7" }).press("Space");
      await page.locator("[data-site-lang-toggle]").click();
      const inbox = tags.getByRole("button", { name: /^收件箱，全部已读/ });
      await expect(inbox).toBeVisible();
      await expect(tags.getByText("Dioxus 0.7")).toHaveCount(0);
      await inbox.press("Space");
      await tags.getByRole("button", { name: "重置标签" }).press("Enter");
      await expect(tags.getByRole("button", { name: "移除 Dioxus 0.7" })).toBeFocused();
    }
    for (const width of [320, viewport.width]) {
      await page.setViewportSize({ width, height: 560 });
      for (const size of ["100%", "200%"]) {
        await page.evaluate((size) => { document.documentElement.style.fontSize = size; }, size);
        for (const module of ["badge_variants", "badge_status"]) {
          await checkBadgeLabels(preview(module), module, lang);
        }
        await checkBadgeComposition(tags, lang);
      }
    }
    await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
  }
  await page.setViewportSize(viewport);
}

async function checkMarkerAndIndicator(page, slug) {
  const article = await visit(page, "/components/" + slug + "?lang=en");
  const root = article.locator("[data-site-example-preview]");
  const indicator = slug === "indicator";
  if (indicator) await article.locator("[data-site-density-controls] button").last().click();
  for (const lang of ["en", "zh"]) {
    if (lang === "zh") {
      const button = root.getByRole("button");
      if (indicator) await button.press("Enter");
      await page.locator("[data-site-lang-toggle]").click();
      if (indicator) {
        await expect(button).toHaveAccessibleName(/^收件箱，全部已读/);
        await button.press("Space");
      }
    }
    for (const width of [320, viewport.width]) {
      await page.setViewportSize({ width, height: 560 });
      for (const size of ["100%", "200%"]) {
        await page.evaluate((size) => { document.documentElement.style.fontSize = size; }, size);
        if (indicator) await checkIndicator(root, lang);
        else await checkMarker(root, lang);
      }
    }
    await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
  }
  await page.setViewportSize(viewport);
}

async function checkAttachmentLanguage(page) {
  const article = await visit(page, "/components/attachment?lang=en");
  const gallery = article.locator('[data-example-module="attachment_gallery"] [data-site-example-preview]');
  const card = article.locator('[data-example-module="attachment_states"]');
  const states = card.locator("[data-site-example-preview]");
  for (const lang of ["en", "zh"]) {
    if (lang === "zh") {
      await states.getByRole("button", { name: "Remove photo.png" }).press("Enter");
      await page.locator("[data-site-lang-toggle]").click();
      await expect(states.locator("[data-state]")).toContainText(["已上传", "扫描中", "上传失败"]);
      await expect(states.locator("[data-state]")).toHaveCount(3);
      await states.getByRole("button", { name: "恢复文件" }).press("Enter");
      await expect(states.getByRole("button", { name: "移除 photo.png" })).toBeFocused();
    }
    for (const width of [320, viewport.width]) {
      await page.setViewportSize({ width, height: 560 });
      for (const size of ["100%", "200%"]) {
        await page.evaluate((size) => { document.documentElement.style.fontSize = size; }, size);
        await checkAttachmentGallery(gallery, lang);
        assert.deepEqual(await states.evaluate(previewTextOverflow), []);
      }
    }
    await page.setViewportSize({ width: 320, height: 375 });
    for (const density of await card.locator("[data-site-density-controls] button").all()) {
      await density.click();
      assert.deepEqual(await states.evaluate(previewTextOverflow), []);
    }
    await checkAttachmentStates(states, lang);
    await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
    for (const action of await states.locator("button:enabled").all()) {
      assert.deepEqual((await action.evaluate(hitGrid)).misses, []);
    }
  }
  await page.setViewportSize(viewport);
}

async function checkHeroLanguage(page) {
  await page.setViewportSize({ width: 320, height: 560 });
  const article = await visit(page, "/components/hero?lang=en");
  for (const lang of ["en", "zh"]) {
    if (lang === "zh") {
      await page.locator("[data-site-lang-toggle]").click();
      const auth = article.locator('[data-example-module="hero_auth"] [data-site-example-preview]');
      await expect(auth.getByRole("status")).toContainText("演示");
      await expect(auth.getByLabel("邮箱", { exact: true })).toHaveValue("second@example.org");
    }
    for (const module of ["hero_showcase", "hero_split", "hero_auth"]) {
      const card = article.locator(`[data-example-module="${module}"]`);
      const view = card.locator("[data-site-example-preview]");
      for (const density of await card.locator("[data-site-density-controls] button").all()) {
        await density.click();
        for (const size of ["100%", "200%"]) {
          await page.evaluate((size) => { document.documentElement.style.fontSize = size; }, size);
          assert.deepEqual(await view.evaluate(previewTextOverflow), [], module);
        }
      }
      if (module === "hero_auth") {
        const macWebKit = process.platform === "darwin" && page.context().browser().browserType() === webkit;
        const email = view.locator('input[type="email"]');
        const submit = view.getByRole("button");
        const visibleEmail = async () => {
          await expect(email).toBeFocused();
          await expect.poll(() => email.evaluate((el) => {
            const box = el.getBoundingClientRect();
            const header = document.querySelector("[data-site-root] > header").getBoundingClientRect();
            return header.top === 0 && box.top >= header.bottom &&
              document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2) === el;
          })).toBe(true);
        };
        await submit.evaluate(hitGrid);
        await submit.focus();
        for (let i = 0; i < 2; i++) await page.keyboard.press(macWebKit ? "Shift+Alt+Tab" : "Shift+Tab");
        await visibleEmail();
        await email.fill("invalid");
        await submit.evaluate(hitGrid);
        await submit.click();
        await visibleEmail();
      }
      await checkHero(view, module, lang);
      await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
    }
  }
  await page.setViewportSize(viewport);
}

async function checkDockLanguage(page) {
  await page.setViewportSize({ width: 320, height: 560 });
  const article = await visit(page, "/components/dock?lang=en");
  const dock = article.locator("[data-site-example-preview]");
  await checkPhoneDock(dock, "en");
  await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
  const webkit = page.context().browser().browserType().name() === "webkit";
  await page.emulateMedia({ reducedMotion: "reduce", forcedColors: webkit ? "none" : "active" });
  try {
    await expect(dock.getByRole("button").first()).toHaveCSS("transition-property", "none");
    await checkPhoneDock(dock, "en");
  } finally {
    await page.emulateMedia({ reducedMotion: null, forcedColors: null });
  }
  await page.locator("[data-site-lang-toggle]").click();
  await expect(dock.locator('[aria-current="page"]')).toHaveText("我的");
  await expect(dock.getByRole("status")).toContainText("我的");
  await checkPhoneDock(dock, "zh");
  await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
  await page.setViewportSize(viewport);
}

async function checkSidebarLanguage(page) {
  const article = await visit(page, "/components/sidebar?lang=en");
  const toggle = page.locator("[data-site-lang-toggle]");
  for (const module of ["sidebar_collapsible", "sidebar_right_rail"]) {
    const card = article.locator(`[data-example-module="${module}"]`);
    const view = card.locator("[data-site-example-preview]");
    await card.locator("[data-site-density-controls] button").last().click();
    assert.deepEqual((await view.locator("button[aria-expanded]").evaluate(hitGrid)).misses, []);
    await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
    if (module === "sidebar_collapsible") {
      await page.setViewportSize({ width: 768, height: 560 });
      await expect(view.locator("aside")).toHaveAttribute("data-mobile", "false");
      const macWebKit = process.platform === "darwin" && page.context().browser().browserType() === webkit;
      const stops = await view.locator("button:enabled").all();
      await stops[0].focus();
      // A sticky header can cover a focused button that is still in the viewport.
      const tab = macWebKit ? "Alt+Tab" : "Tab";
      const path = stops.slice(1).concat(stops.slice(0, -1).reverse());
      for (const [i, stop] of path.entries()) {
        await page.keyboard.press(i < stops.length - 1 ? tab : "Shift+" + tab);
        await expect(stop).toBeFocused();
        expect(await stop.evaluate((el) => {
          const r = el.getBoundingClientRect();
          return el.contains(document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2));
        })).toBe(true);
      }
    }
    await checkSidebar(view, module, "en");
    await toggle.click();
    await expect(view.getByRole("status")).toContainText(module === "sidebar_collapsible" ? "草稿" : "布局");
    await checkSidebar(view, module, "zh");
    await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
    await toggle.click();
  }
  await page.setViewportSize(viewport);
}

async function checkActionLabels(page) {
  await page.setViewportSize({ width: 320, height: 560 });
  for (const module of ["dialog_scrollable", "drawer_actions", "textarea_form", "sonner_async", "sonner_variants"]) {
    const slug = module.split("_")[0];
    const article = await visit(page, "/components/" + slug + "?lang=en");
    const card = article.locator('[data-example-module="' + module + '"]');
    const view = card.locator("[data-site-example-preview]");
    const toggle = page.locator("[data-site-lang-toggle]");
    for (const lang of ["en", "zh"]) {
      if (lang === "zh") await toggle.click();
      for (const density of await card.locator("[data-site-density-controls] button").all()) {
        await density.click();
        await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
        assert.deepEqual(await view.evaluate(buttonLabelOverflow), [], module + " " + lang);
      }
      await checkNarrowAction(view, module, lang);
      await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
    }
    if (module === "sonner_async") {
      await view.getByRole("button", { name: "开始部署" }).press("Enter");
      await view.getByRole("button", { name: "模拟失败" }).press("Enter");
      await toggle.click();
      const error = view.getByRole("region", { name: "Deployment notifications" }).getByRole("status");
      await expect(error).toHaveAttribute("aria-live", "assertive");
      await expect(error).toContainText("Deploy failed");
      await error.getByRole("button", { name: "Retry" }).press("Enter");
      await toggle.click();
      await expect(view.getByRole("status")).toContainText("正在部署");
      await view.getByRole("button", { name: "关闭通知" }).press("Enter");
    }
  }
  await page.setViewportSize(viewport);
}

async function checkNavigation(page) {
  await visit(page, "/components/dialog?lang=en");
  await page.keyboard.press("Tab");
  const skip = page.getByRole("link", { name: "Skip to content" });
  await expect(skip).toBeFocused();
  await expect(skip).toBeInViewport({ ratio: 1 });
  await page.keyboard.press("Enter");
  await expect(page.locator("main")).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(page.locator('main [data-example-mode="crate"]').first()).toBeFocused();
  const sidebar = page.locator("aside");
  await expect(sidebar.locator('[aria-current="page"]')).toBeInViewport({ ratio: 1 });
  await sidebar.getByRole("link", { name: "Installation", exact: true }).click();
  await expect(page.locator('[data-site-page="getting-started"]')).toBeVisible();
  await expect(page.locator("main code.language-bash").first()).toContainText(cliInstall);
  await page.locator("header").getByRole("link", { name: "Components" }).click();
  await expect(page.locator("#catalog")).toBeFocused();
  await expect(page.locator("#catalog")).toBeInViewport({ ratio: 1 });
  await visit(page, "/components/validator");
  await expect(sidebar.locator('[aria-current="page"]')).toBeInViewport({ ratio: 1 });
  assert.equal(await page.evaluate(() => scrollY), 0);

  for (const width of [320, 375]) {
    await page.setViewportSize({ width, height: 800 });
    await visit(page, "/components/dialog?lang=en");
    await expect(page.locator("[data-site-lang-toggle]")).toBeInViewport({ ratio: 1 });
    await page.locator("[data-site-lang-toggle]").click();
    await expect(page.locator("html")).toHaveAttribute("lang", "zh-CN");
    await page.locator("#site-theme").selectOption("dark");
    await expect(page.locator("html")).toHaveClass(/\bdark\b/);
    await page.getByRole("button", { name: "打开组件导航菜单" }).click();
    const sheet = page.getByRole("dialog");
    await expect(sheet.locator('[aria-current="page"]')).toBeInViewport({ ratio: 1 });
    await expect(sheet.locator('[aria-current="page"]')).toBeFocused();
    await expect(sheet.getByRole("link", { name: /GitHub/ })).toBeVisible();
    await expect(sheet.getByRole("link", { name: /DxCraft/ })).toHaveAttribute("href", "https://dxcraft.dev/");
    await page.keyboard.press("Escape");
    await expect(sheet).toBeHidden();
    await expect(page.getByRole("button", { name: "打开组件导航菜单" })).toBeFocused();
    const card = page.locator('[data-example-module="dialog_form"]');
    await card.getByRole("tab", { name: "代码", exact: true }).click();
    const pre = card.locator("[data-site-example-source]");
    const button = pre.locator("..").locator("[data-site-copy]");
    await pre.evaluate((el) => { el.scrollLeft = el.scrollWidth; });
    expect(await pre.evaluate((el) => el.scrollLeft)).toBeGreaterThan(0);
    await button.click();
    await expect.poll(() => page.evaluate(() => navigator.clipboard.readText())).toBe(await pre.textContent());
    const control = await button.boundingBox();
    expect(control.y + control.height).toBeLessThanOrEqual((await pre.boundingBox()).y);
    await page.locator("#site-theme").selectOption("system");
    for (const lang of ["en", "zh"]) {
      await visit(page, "/?lang=" + lang);
      await expect(page.locator("[data-site-root]")).toHaveAttribute("data-site-lang", lang);
      // Follow actual router links, including those in the collapsed rail.
      // The sheet and its focus behavior are exercised separately above.
      const failures = await page.evaluate(async (routes) => {
        const frame = () => new Promise((resolve) => requestAnimationFrame(resolve));
        const failures = [];
        const destinations = new Set();
        const linksToCheck = [];
        for (const { path, page, slug, block } of routes) {
          const links = [...document.querySelectorAll("aside a, header a")];
          const link = links.find((a) => a.origin === location.origin && a.pathname === path);
          if (!link) throw new Error("Missing catalog link " + path);
          link.click();
          await frame();
          await frame();
          const article = document.querySelector("main [data-site-page]")?.dataset;
          if (article?.sitePage !== page || article.component !== slug || article.block !== block) {
            throw new Error("Wrong route " + path);
          }
          const heading = document.querySelector("main [data-site-page] h1");
          const expected = page === "home" ? heading.textContent : heading.textContent + " · dioxus-shadcn";
          if (document.title !== expected) failures.push([path, document.title, expected]);
          const root = document.documentElement;
          if (root.scrollWidth > root.clientWidth) failures.push([path, root.scrollWidth]);
          if (root.clientWidth === 320) {
            destinations.add(path);
            for (const el of document.querySelectorAll("main [id]")) destinations.add(path + "#" + el.id);
            for (const a of document.querySelectorAll("[data-site-example-preview] a[href], [data-site-reference] a[href]")) {
              if (a.origin === location.origin || a.origin === "https://ui.dioxuspress.dev") {
                linksToCheck.push([path, a.pathname + a.hash]);
              }
            }
          }
          if ((slug || page === "getting-started") && root.clientWidth === 320) {
            root.style.fontSize = "200%";
            if (heading.scrollWidth > heading.clientWidth) failures.push([path, "Title at 200%"]);
            if (root.scrollWidth > root.clientWidth) failures.push([path, "Page at 200%", root.scrollWidth]);
            const reference = document.querySelector("[data-site-reference]");
            if (reference && reference.scrollWidth > reference.clientWidth + 1) {
              failures.push([path, "Reference at 200%", reference.scrollWidth, reference.clientWidth]);
            }
            for (const preview of document.querySelectorAll("[data-site-example-preview]")) {
              const name = preview.closest("[data-example-module]").dataset.exampleModule;
              if (preview.scrollWidth > preview.clientWidth + 1) {
                failures.push([path, name, preview.scrollWidth, preview.clientWidth]);
              }
              // Reproduce wide labels even when the system font is narrow.
              if (["alert_dialog_input", "button_variants", "file_input_dropzone"].includes(name)) {
                preview.style.letterSpacing = "0.08em";
                if (preview.scrollWidth > preview.clientWidth + 1) failures.push([path, name, "letter spacing"]);
                preview.style.letterSpacing = "";
              }
            }
            root.style.fontSize = "";
          }
          for (const button of document.querySelectorAll("main [data-site-copy]")) {
            const rect = button.getBoundingClientRect();
            if (!rect.width) continue;
            const pre = button.closest(":has(> pre)")?.querySelector(":scope > pre")?.getBoundingClientRect();
            if (!pre || rect.bottom > pre.top || rect.right > root.clientWidth) failures.push([path, "Copy"]);
          }
        }
        for (const [from, to] of linksToCheck) {
          if (!destinations.has(to)) failures.push([from, "Missing destination", to]);
        }
        return failures;
      }, routes);
      assert.deepEqual(failures, [], `${lang} at ${width}px: ${JSON.stringify(failures.slice(0, 10))}`);
      console.log(`${lang} at ${width}px: ${routes.length} routes fit`);
    }
  }
  await page.setViewportSize(viewport);
  await visit(page, "/?lang=en");
}

async function run() {
  const browser = await launchBrowser("scripts/site-verify.mjs");
  try {
    const context = await browser.newContext({
      viewport,
      locale: "en-US",
      permissions: ["clipboard-read", "clipboard-write"],
    });
    if (!contrastOnly && !navigationOnly) {
      await checkEvalRefused(browser);
      const scripts = await context.newPage();
      await checkSiteScripts(scripts, await watchSite(scripts));
      await scripts.close();
      console.log("Strict site CSP passed (eval control, countdown, navigation, theme, clipboard and denial)");
      if (scriptsOnly) return;
    }
    if (!contrastOnly) {
      await checkSearch(browser);
      if (options["webkit-search"]) {
        const safari = await webkit.launch();
        try {
          await checkSearch(safari);
          await checkTextFieldVisibility(await safari.newPage({ hasTouch: true }));
          await checkNativeSelectLanguage(await safari.newPage({ hasTouch: true }));
          await checkInputGroupLanguage(await safari.newPage({ hasTouch: true }));
          await checkOtpLanguage(await safari.newPage({ hasTouch: true }));
          await checkTagsInputLanguage(await safari.newPage({ hasTouch: true }));
          await checkColorEdits(await safari.newPage({ hasTouch: true }));
          await checkCartEdits(await safari.newPage({ hasTouch: true }));
          await checkAlertLanguage(await safari.newPage({ hasTouch: true }));
          await checkAttachmentLanguage(await safari.newPage({ hasTouch: true }));
          await checkDockLanguage(await safari.newPage({ hasTouch: true }));
          await checkDialogHeaders(await safari.newPage({ hasTouch: true }));
          await checkSwitchLanguage(await safari.newPage({ hasTouch: true }));
        } finally {
          await safari.close();
        }
      }
      await checkHome(browser);
      const navigation = await context.newPage();
      const navErrors = await watchSite(navigation);
      await checkThemePreview(navigation);
      await checkThemeEdits(navigation);
      await checkDialogHeaders(navigation);
      await checkDialogLanguage(navigation);
      await checkAlertLanguage(navigation);
      await checkPanelLanguage(navigation);
      await checkDataTableLanguage(navigation);
      await checkTableLanguage(navigation);
      await checkTextFieldVisibility(navigation);
      await checkTextareaLanguage(navigation);
      await checkInputLanguage(navigation);
      await checkFieldLanguage(navigation);
      await checkValidatorLanguage(navigation);
      await checkInputGroupLanguage(navigation);
      await checkOtpLanguage(navigation);
      await checkCheckboxLanguage(navigation);
      await checkRadioLanguage(navigation);
      await checkSwitchLanguage(navigation);
      await checkCarouselLanguage(navigation);
      await checkButtonPlayground(navigation);
      await checkFormDrafts(navigation);
      await checkButtonLanguage(navigation);
      await checkButtonHover(navigation);
      await checkButtonProject(navigation);
      await checkCardHover(navigation);
      await checkToggleLanguage(navigation);
      await checkToggleGroupLanguage(navigation);
      await checkThemePicker(navigation);
      await checkToolbarLanguage(navigation);
      await checkCommandLanguage(navigation);
      await checkComboboxLanguage(navigation);
      await checkDropdownLanguage(navigation);
      await checkMenubarLanguage(navigation);
      await checkContextMenuLanguage(navigation);
      await checkPopoverLanguage(navigation);
      await checkTooltipLanguage(navigation);
      await checkHoverCardLanguage(navigation);
      await checkBreadcrumbLanguage(navigation);
      await checkRatingLanguage(navigation);
      await checkTreeLanguage(navigation);
      await checkSkeletonLanguage(navigation);
      await checkStepsLanguage(navigation);
      await checkSelectLanguage(navigation);
      await checkNativeSelectLanguage(navigation);
      await checkMenuLanguage(navigation);
      await checkButtonGroupLanguage(navigation);
      await checkSidebarLanguage(navigation);
      await checkDockLanguage(navigation);
      await checkHeroLanguage(navigation);
      await checkAttachmentLanguage(navigation);
      await checkAlertExamples(navigation);
      await checkFabLanguage(navigation);
      await checkFilterLanguage(navigation);
      await checkAspectRatioLanguage(navigation);
      await checkDirectionLanguage(navigation);
      await checkStackLanguage(navigation);
      await checkHoverGalleryLanguage(navigation);
      await checkLinkLanguage(navigation);
      await checkMessageScrollerLanguage(navigation);
      await checkCodeTabsLanguage(navigation);
      await checkDiffLanguage(navigation);
      await checkResizableLanguage(navigation);
      await checkSliderExamples(navigation);
      await checkStatusExamples(navigation);
      await checkToastExamples(navigation);
      await checkBadgeLanguage(navigation);
      await checkFileInputLanguage(navigation);
      await checkMarkerAndIndicator(navigation, "marker");
      await checkMarkerAndIndicator(navigation, "indicator");
      await checkPaginationLanguage(navigation);
      await checkSeparatorLanguage(navigation);
      await checkTagsInputLanguage(navigation);
      await checkCalendarLanguage(navigation);
      await checkDatePickerLanguage(navigation);
      await checkDateTimeLanguage(navigation);
      await checkExampleLayout(navigation);
      await checkActionLabels(navigation);
      await checkNavigation(navigation);
      assert.deepEqual(navErrors, []);
      await navigation.close();
      if (navigationOnly) return;
    }
    const page = await context.newPage();
    const errors = await watchSite(page);
    await checkThemeTransition(page);
    if (contrastOnly) {
      await visit(page, "/");
      await checkPresets(page, ["/components/badge", "/components/badge"]);
      assert.deepEqual(errors, []);
      return;
    }
    const checked = pr ? routes.filter(({ path }) => prPaths.includes(path)) : routes;
    if (pr) assert.equal(checked.length, prPaths.length, "missing PR sample");
    for (const route of checked) {
      const article = await visit(page, route.path);
      const rendered = await article.getAttribute("data-site-page");
      if (rendered !== route.page) {
        throw new Error(`${route.path}: expected the ${route.page} page, got ${rendered}`);
      }
      if (route.slug && (await article.getAttribute("data-component")) !== route.slug) {
        throw new Error(`${route.path}: the page does not show ${route.slug}`);
      }
      if (route.slug) {
        await expectExamples(page, route);
        // The docs page renders on the site, from its API Surface on.
        const reference = article.locator("[data-site-reference]");
        for (const heading of ["API Surface", "Accessibility Notes"]) {
          await expect(reference.getByRole("heading", { name: heading, exact: true })).toHaveCount(1);
        }
      }
      if (route.block) {
        await expectBlock(page, route);
      }
      await expectReadable(page, route.path, { audit: true });
      if (route.slug === "field") await checkField(page);
      if (route.block === "dashboard") await checkMetrics(page);
      await expectNoSidewaysScroll(page, route.path);
      if (errors.length > 0) {
        throw new Error(`${route.path}: console errors: ${errors.join("; ")}`);
      }
    }

    if (pr) {
      console.log(`PR site checks passed, including both themes on ${prPaths.join(", ")}`);
      return;
    }
    console.log(`Checked ${routes.length} routes and ${examples.length} live examples`);
    for (const path of missingRoutes) await visit(page, path);

    // Code blocks and example sources copy to the clipboard.
    await visit(page, "/components/button");
    const clipboard = () => page.evaluate(() => navigator.clipboard.readText());
    await page.getByRole("button", { name: "Copy code", exact: true }).first().click();
    await expect.poll(clipboard).toBe("dxui add button");
    const example = page.locator("[data-site-example]").first();
    await example.getByRole("tab", { name: "Code", exact: true }).click();
    const copySource = example.getByRole("button", { name: /^Copy .+ source$/ });
    await copySource.click();
    await expect(copySource).toHaveText("Copied");
    await expect(example.getByRole("status")).toHaveText("Copied to the clipboard");
    const shown = await example.locator("[data-site-example-source]").textContent();
    await expect.poll(clipboard).toBe(shown);
    await expect(copySource).toHaveText("Copy", { timeout: 4000 });
    // Blocks work as screens: the login block checks its fields, the
    // settings block tracks unsaved changes, and the dashboard sorts orders.
    await visit(page, "/blocks/login");
    const login = page.locator("main [data-site-block-preview]");
    await login.getByRole("button", { name: "Sign in", exact: true }).click();
    const email = login.getByRole("textbox", { name: "Email", exact: true });
    await expect(email).toHaveAttribute("aria-invalid", "true");
    await expect(email).toHaveAccessibleDescription("Enter your email address.");
    await email.fill("ada@acme.example");
    await expect(email).toHaveAttribute("aria-invalid", "false");
    await visit(page, "/blocks/settings");
    const settings = page.locator("main [data-site-block-preview]");
    const save = settings.getByRole("button", { name: "Save", exact: true });
    await expect(save).toBeDisabled();
    await settings.getByRole("textbox", { name: "Name", exact: true }).fill("");
    await expect(settings.getByRole("status")).toHaveText("Unsaved changes");
    await save.click();
    await expect(settings.getByRole("textbox", { name: "Name", exact: true })).toHaveAttribute("aria-invalid", "true");
    await settings.getByRole("textbox", { name: "Name", exact: true }).fill("Grace Hopper");
    await save.click();
    await expect(settings.getByRole("status")).toHaveText("All changes saved");
    // The signup block rates the password as it is typed and refuses a weak one.
    await visit(page, "/blocks/signup");
    const signup = page.locator("main [data-site-block-preview]");
    const newPassword = signup.getByLabel("Password", { exact: true });
    const strength = signup.getByRole("progressbar", { name: "Password strength" });
    await newPassword.fill("abc");
    await expect(strength).toHaveAttribute("aria-valuetext", "Weak");
    await signup.getByRole("button", { name: "Create account", exact: true }).click();
    await expect(newPassword).toHaveAttribute("aria-invalid", "true");
    await expect(newPassword).toHaveAccessibleDescription(/Use 8 or more characters/);
    await newPassword.fill("Correct-Horse-9");
    await expect(strength).toHaveAttribute("aria-valuetext", "Strong");
    await expect(newPassword).toHaveAttribute("aria-invalid", "false");
    // The checkout block refuses missing fields, follows the shipping choice
    // in its total, and confirms a complete order.
    await visit(page, "/blocks/checkout");
    const checkout = page.locator("main [data-site-block-preview]");
    const total = checkout.locator("[data-checkout-total]");
    await expect(total).toHaveText("$84.00");
    await checkout.getByRole("radio", { name: "Express, 1 to 2 days" }).click();
    await expect(total).toHaveText("$96.00");
    await checkout.getByRole("button", { name: "Pay $96.00" }).click();
    const checkoutEmail = checkout.getByRole("textbox", { name: "Email" });
    await expect(checkoutEmail).toHaveAttribute("aria-invalid", "true");
    await expect(checkoutEmail).toHaveAccessibleDescription("Enter your email address.");
    await expect(checkout.getByRole("combobox", { name: "Country" })).toHaveAccessibleDescription("Choose a country.");
    await checkoutEmail.fill("ada@acme.example");
    await checkout.getByRole("textbox", { name: "Full name" }).fill("Ada Lovelace");
    await checkout.getByRole("textbox", { name: "Street address" }).fill("12 St James's Square");
    await checkout.getByRole("textbox", { name: "City" }).fill("Berlin");
    await checkout.getByRole("textbox", { name: "Postal code" }).fill("10115");
    await checkout.getByRole("combobox", { name: "Country" }).selectOption("DE");
    await checkout.getByRole("textbox", { name: "Card number" }).fill("4242 4242 4242 4242");
    await checkout.getByRole("textbox", { name: "Expiry" }).fill("12/29");
    await checkout.getByRole("textbox", { name: "CVC" }).fill("123");
    await checkout.getByRole("button", { name: "Pay $96.00" }).click();
    await expect(checkout.getByRole("status")).toHaveText("Thanks, Ada Lovelace. We sent the receipt to ada@acme.example.");
    // The chat block appends a sent message and takes files dropped on the composer.
    await visit(page, "/blocks/chat");
    const chat = page.locator("main [data-site-block-preview]");
    const transcript = chat.getByRole("log", { name: "Messages" });
    const composerText = chat.getByRole("textbox", { name: "Message", exact: true });
    await composerText.fill("Shipping it today");
    await composerText.press("Enter");
    // Sent last, so it reads after the conversation's last message.
    await expect.poll(async () => {
      const text = await transcript.textContent();
      return text.indexOf("Shipping it today") > text.indexOf("Here are the logs");
    }).toBe(true);
    await expect(composerText).toHaveValue("");
    await chat.getByRole("form", { name: "Message composer" }).evaluate((form) => {
      const data = new DataTransfer();
      data.items.add(new File(["hello"], "notes.txt", { type: "text/plain" }));
      form.dispatchEvent(new DragEvent("dragover", { bubbles: true, cancelable: true, dataTransfer: data }));
      form.dispatchEvent(new DragEvent("drop", { bubbles: true, cancelable: true, dataTransfer: data }));
    });
    const toSend = chat.getByRole("group", { name: "Files to send" });
    await expect(toSend).toContainText("notes.txt");
    await chat.getByRole("button", { name: "Send", exact: true }).click();
    await expect(toSend).toHaveCount(0);
    await expect(transcript).toContainText("notes.txt");
    // The files block: the tree and the breadcrumbs pick the folder, a drop
    // adds a file to it, and the context menu, from a right-click or from
    // Shift+F10, deletes the row it opened on.
    await visit(page, "/blocks/files");
    const filesBlock = page.locator("main [data-site-block-preview]");
    const folderTree = filesBlock.getByRole("tree", { name: "Folders" });
    const fileRows = () => filesBlock.locator("tbody tr");
    const crumbs = filesBlock.getByRole("navigation", { name: "breadcrumb" });
    await expect(fileRows()).toHaveCount(2);
    await folderTree.getByRole("treeitem", { name: "Design" }).locator(":scope > [data-dxui-tree-row]").click();
    await expect(fileRows()).toHaveCount(2);
    await expect(fileRows().first()).toContainText("Logo.svg");
    await expect(crumbs).toContainText("Design");
    await filesBlock.getByRole("region", { name: "Upload area" }).evaluate((area) => {
      const data = new DataTransfer();
      data.items.add(new File(["<svg/>"], "Icon.svg", { type: "image/svg+xml" }));
      area.dispatchEvent(new DragEvent("dragover", { bubbles: true, cancelable: true, dataTransfer: data }));
      area.dispatchEvent(new DragEvent("drop", { bubbles: true, cancelable: true, dataTransfer: data }));
    });
    await expect(fileRows()).toHaveCount(3);
    await expect(fileRows().last()).toContainText("Icon.svg");
    await filesBlock.locator("tbody").getByText("Logo.svg", { exact: true }).click({ button: "right" });
    await page.getByRole("menuitem", { name: "Delete Logo.svg" }).click();
    await expect(fileRows()).toHaveCount(2);
    await expect(filesBlock.locator("tbody")).not.toContainText("Logo.svg");
    // A focused file name opens the same menu with Shift+F10.
    await filesBlock.locator("tbody").getByText("Icon.svg", { exact: true }).focus();
    await page.keyboard.press("Shift+F10");
    await expect(page.getByRole("menuitem", { name: "Delete Icon.svg" })).toBeFocused();
    await page.keyboard.press("Enter");
    await expect(fileRows()).toHaveCount(1);
    await expect(filesBlock.locator("tbody")).not.toContainText("Icon.svg");
    await crumbs.getByRole("button", { name: "My files" }).click();
    await expect(fileRows().first()).toContainText("Roadmap.pdf");
    await expect(folderTree.getByRole("treeitem", { name: "My files" })).toHaveAttribute("aria-selected", "true");
    // The schedule block adds an event to its day, checks the times, and
    // follows the week picked in its month calendar.
    await visit(page, "/blocks/schedule");
    const schedule = page.locator("main [data-site-block-preview]");
    const days = schedule.locator("section[aria-label]");
    await expect(days).toHaveCount(7);
    for (const width of [1280, 1024, 768, 320]) {
      await page.setViewportSize({ ...viewport, width });
      assert.ok(await days.evaluateAll((cols) => cols.every((col) => col.scrollWidth <= col.clientWidth)),
        `Schedule days overlap at ${width}px`);
      assert.ok(await schedule.evaluate((frame) => frame.scrollWidth <= frame.clientWidth),
        `Schedule preview overflows at ${width}px`);
    }
    await page.setViewportSize(viewport);
    const thursday = schedule.getByRole("region", { name: "Thursday, October 15" });
    await expect(thursday.getByRole("listitem")).toHaveCount(2);
    await schedule.getByRole("button", { name: "New event", exact: true }).click();
    const newEvent = page.getByRole("dialog", { name: "New event" });
    await newEvent.getByRole("textbox", { name: "Title" }).fill("Design review");
    await newEvent.getByLabel("End").fill("09:00");
    await newEvent.getByRole("button", { name: "Save" }).click();
    await expect(newEvent.getByLabel("End")).toHaveAttribute("aria-invalid", "true");
    await newEvent.getByLabel("End").fill("15:00");
    await newEvent.getByLabel("Start").fill("14:00");
    await newEvent.getByRole("button", { name: "Save" }).click();
    await expect(newEvent).toBeHidden();
    await expect(thursday.getByRole("listitem")).toHaveCount(3);
    await expect(thursday.getByRole("listitem").last()).toContainText("Design review");
    await schedule.getByRole("button", { name: "Next week", exact: true }).click();
    await expect(schedule.getByRole("region", { name: "Thursday, October 22" })).toBeVisible();
    // The month calendar marks the shown week and picks another one.
    const month = schedule.getByRole("grid");
    await expect(month.locator('[data-date="2026-10-18"]')).toHaveAttribute("data-range", "start");
    await expect(month.locator('[data-date="2026-10-24"]')).toHaveAttribute("data-range", "end");
    await schedule.getByRole("button", { name: "Go to next month" }).click();
    await month.locator('[data-date="2026-11-05"]').click();
    await expect(schedule.getByRole("region", { name: "Thursday, November 5" })).toBeVisible();
    await expect(schedule.getByText("November 1 \u2013 7, 2026")).toBeVisible();
    await page.keyboard.press("ArrowDown");
    await expect(month.locator('[data-date="2026-11-12"]')).toBeFocused();
    await expect(schedule.getByRole("region", { name: "Thursday, November 12" })).toBeVisible();
    // The inbox block opens a message in its pane and searches the list.
    await visit(page, "/blocks/inbox");
    const inbox = page.locator("main [data-site-block-preview]");
    const messages = inbox.getByRole("list", { name: "Messages" }).getByRole("listitem");
    const pane = inbox.getByRole("region", { name: "Reading pane" });
    await expect(pane.getByRole("heading", { level: 2 })).toHaveText("Quarterly numbers");
    await messages.filter({ hasText: "Design review notes" }).getByRole("button").click();
    await expect(pane.getByRole("heading", { level: 2 })).toHaveText("Design review notes");
    await expect(messages).toHaveCount(4);
    await inbox.getByRole("searchbox", { name: "Search mail" }).fill("invoice");
    await expect(messages).toHaveCount(1);
    await expect(messages.first()).toContainText("Billing");
    // The landing block's early-access form works from the keyboard alone.
    await visit(page, "/blocks/landing");
    const landing = page.locator("main [data-site-block-preview]");
    const notify = landing.getByRole("button", { name: "Notify me", exact: true });
    const landingEmail = landing.getByRole("textbox", { name: "Email", exact: true });
    await landingEmail.focus();
    await page.keyboard.press("Tab");
    await expect(notify).toBeFocused();
    await page.keyboard.press("Enter");
    await expect(landingEmail).toHaveAttribute("aria-invalid", "true");
    await expect(landingEmail).toHaveAccessibleDescription("Enter your email address.");
    await landingEmail.focus();
    await page.keyboard.type("ada@acme.example");
    await page.keyboard.press("Enter");
    await expect(landing.getByRole("status")).toHaveText("Thanks. We will write to ada@acme.example.");
    // The pricing block's billing switch changes every plan's price.
    await visit(page, "/blocks/pricing");
    const pricing = page.locator("main [data-site-block-preview]");
    const pro = pricing.getByRole("region", { name: "Pro", exact: true });
    await expect(pro).toContainText("$12/month");
    await pricing.getByRole("group", { name: "Billing period" }).getByRole("button", { name: "Yearly" }).click();
    await expect(pro).toContainText("$120/year");
    await expect(pricing.getByRole("region", { name: "Team", exact: true })).toContainText("$290/year");
    await visit(page, "/blocks/dashboard");
    const dashboard = page.locator("main [data-site-block-preview]");
    const revenue = dashboard.getByRole("table", { name: "Revenue by month" });
    await expect(revenue.locator("td:first-of-type")).toHaveText(["Jan", "Feb", "Mar", "Apr", "May", "Jun"]);
    await expect(revenue.locator("td:last-of-type")).toHaveText(["$18k", "$22k", "$19k", "$27k", "$31k", "$36k"]);
    // The chart's fallback table also has rows; the orders table has a Customer column.
    const orderRows = () => dashboard.locator("table", { hasText: "Customer" }).locator("tbody tr");
    const firstOrder = () => orderRows().first();
    await expect(firstOrder()).toContainText("#3210");
    await dashboard.getByRole("button", { name: "Amount", exact: true }).click();
    await expect(firstOrder()).toContainText("#3209");
    await dashboard.getByRole("searchbox", { name: "Search customers" }).fill("sofia");
    await expect(orderRows()).toHaveCount(1);

    // A link to another component's docs opens that page on the site.
    await visit(page, "/components/date-picker");
    await page.locator("[data-site-reference]").getByRole("link", { name: /Calendar/ }).first().click();
    await expect(page.locator("main [data-site-page]")).toHaveAttribute("data-component", "calendar");
    // Version snippets follow the crate version.
    await visit(page, "/docs/getting-started");
    await expect(page.locator("main")).not.toContainText("0.1.0");

    // The theme menu applies a scheme or preset to the document root through
    // the ThemeController (RFC 0071), which remembers it across visits and
    // follows the system scheme while the theme is "system".
    await visit(page, "/");
    const themeMenu = page.getByRole("combobox", { name: "Theme", exact: true });
    const root = page.locator("html");
    await expect(themeMenu).toHaveValue("system");
    for (const [value, scheme] of [["dark", "dark"], ["light", "normal"]]) {
      await themeMenu.selectOption(value);
      await expect(root).toHaveCSS("color-scheme", scheme);
    }
    await themeMenu.selectOption("dark");
    // The page template applies the stored theme before the app loads.
    await page.goto(`${server.url}/`, { waitUntil: "commit" });
    await expect(root).toHaveClass(/\bdark\b/);
    await visit(page, "/");
    await expect(themeMenu).toHaveValue("dark");
    await themeMenu.selectOption("system");
    for (const colorScheme of ["dark", "light"]) {
      await page.emulateMedia({ colorScheme });
      await expect(root).toHaveCSS("color-scheme", colorScheme === "dark" ? "dark" : "normal");
    }

    // Start timing transitions in a fresh renderer after the full catalog
    // sweep. Keep the same sampling deadline and CSP as individual visits.
    const presetPage = await context.newPage();
    const presetErrors = await watchSite(presetPage);
    await visit(presetPage, "/");
    await checkPresets(presetPage, presetPages);
    assert.deepEqual(presetErrors, []);
    await presetPage.close();
    await visit(page, "/");

    // Below md the catalog opens from the header menu.
    await page.setViewportSize({ width: 375, height: 800 });
    await page.getByRole("button", { name: "Open the component menu" }).click();
    const menu = page.getByRole("dialog");
    await expect(menu).toBeVisible();
    await menu.getByRole("link", { name: "Dialog", exact: true }).click();
    await expect(menu).toBeHidden();
    await expect(page.locator("main [data-site-page]")).toHaveAttribute("data-component", "dialog");
    if (errors.length > 0) {
      throw new Error(`console errors: ${errors.join("; ")}`);
    }

    // Bilingual (Chinese / English) auto-detection, ?lang= query sync, live toggle,
    // WCAG contrast, axe-core, and 375px zero-overflow checks.
    const zhContext = await browser.newContext({
      viewport,
      locale: "zh-CN",
      permissions: ["clipboard-read", "clipboard-write"],
    });
    try {
      const zhPage = await zhContext.newPage();
      const zhErrors = await watchSite(zhPage);

      await visit(zhPage, "/");
      await expect(zhPage.locator("html")).toHaveAttribute("lang", "zh-CN");
      await expect(zhPage.getByRole("link", { name: "快速开始", exact: true })).toBeVisible();
      await expect(zhPage.getByRole("heading", { name: "102 个组件", exact: true })).toBeVisible();
      await zhPage.getByRole("link", { name: "快速开始", exact: true }).click();
      await expect(zhPage.locator('[data-site-page="getting-started"]')).toBeVisible();
      const zhSidebar = zhPage.getByRole("navigation", { name: "站点导航" });
      await expect(zhSidebar.getByRole("link", { name: "Dashboard 数据看板", exact: true })).toBeVisible();
      await expect(zhSidebar.getByRole("link", { name: "Button 按钮", exact: true })).toBeVisible();
      await expect(zhSidebar.getByRole("link", { name: "Command 命令面板", exact: true })).toBeVisible();
      const wrappedSidebarLinks = await zhSidebar.locator("a").evaluateAll((links) =>
        links
          .filter((link) => link.getBoundingClientRect().height > 36)
          .map((link) => `${link.textContent?.trim()} (${Math.round(link.getBoundingClientRect().height)}px)`),
      );
      if (wrappedSidebarLinks.length > 0) {
        throw new Error(`zh-CN sidebar links wrapped onto multiple lines: ${wrappedSidebarLinks.join(", ")}`);
      }
      await expect(zhPage.locator("[data-site-back-link]")).toHaveAttribute(
        "href",
        "https://dioxuspress.dev/?lang=zh",
      );
      await expect(zhPage.locator("[data-site-lang-toggle]")).toHaveText("EN");

      for (const zhPath of [
        "/",
        "/docs/getting-started",
        "/docs/theming",
        "/components/button",
        "/blocks",
        "/blocks/dashboard",
        ...missingRoutes,
      ]) {
        const zhArticle = await visit(zhPage, zhPath);
        if (zhPath === "/components/button") {
          await expect(zhArticle.getByRole("heading", { level: 1, name: "Button 按钮", exact: true })).toHaveCount(1);
          const zhRef = zhArticle.locator("[data-site-reference]");
          for (const heading of ["API 概览", "事件处理", "触控密度", "无障碍说明"]) {
            await expect(zhRef.getByRole("heading", { name: heading, exact: true })).toHaveCount(1);
          }
          await expect(zhRef.getByRole("heading", { name: "API Surface", exact: true })).toHaveCount(0);
        }
        if (zhPath === "/blocks/dashboard") {
          const zhBlockRef = zhArticle.locator("[data-site-reference]");
          for (const heading of ["行为与交互", "无障碍说明"]) {
            await expect(zhBlockRef.getByRole("heading", { name: heading, exact: true })).toHaveCount(1);
          }
          await expect(zhBlockRef.getByRole("heading", { name: "Behavior", exact: true })).toHaveCount(0);
        }
        await expectReadable(zhPage, `${zhPath} (zh-CN)`, { audit: true });
        await expectNoSidewaysScroll(zhPage, `${zhPath} (zh-CN)`);
      }

      // Cross-component links inside Chinese reference docs navigate within the site.
      await visit(zhPage, "/components/date-picker");
      await zhPage.locator("[data-site-reference]").getByRole("link", { name: /Calendar/ }).first().click();
      await expect(zhPage.locator("main [data-site-page]")).toHaveAttribute("data-component", "calendar");
      await expect(
        zhPage.locator("[data-site-reference]").getByRole("heading", { name: "API 概览", exact: true }),
      ).toHaveCount(1);

      // ?lang=en overrides browser zh-CN locale and persists across client navigation.
      await visit(zhPage, "/?lang=en");
      await expect(zhPage.locator("html")).toHaveAttribute("lang", "en");
      await expect(zhPage.getByRole("link", { name: "Get started", exact: true })).toBeVisible();
      await expect(zhPage.locator("[data-site-back-link]")).toHaveAttribute(
        "href",
        "https://dioxuspress.dev/?lang=en",
      );
      await expect
        .poll(() => zhPage.evaluate(() => window.localStorage.getItem("dxui-lang")))
        .toBe("en");

      await visit(zhPage, "/components/button");
      await expect(zhPage.getByRole("heading", { level: 1, name: "Button", exact: true })).toBeVisible();
      await expect(zhPage.getByRole("heading", { name: "Examples", exact: true })).toBeVisible();
      await expect(zhPage.getByRole("heading", { name: "API Surface", exact: true })).toBeVisible();

      // Header toggle switches live to Chinese, updates DioxusPress back-link, and fits at 375px.
      await zhPage.locator("[data-site-lang-toggle]").click();
      await expect(zhPage.locator("html")).toHaveAttribute("lang", "zh-CN");
      await expect(zhPage.getByRole("heading", { level: 1, name: "Button 按钮", exact: true })).toBeVisible();
      await expect(zhPage.getByRole("heading", { name: "交互示例", exact: true })).toBeVisible();
      await expect(zhPage.getByRole("heading", { name: "API 概览", exact: true })).toBeVisible();
      await expect(zhPage.locator("[data-site-back-link]")).toHaveAttribute(
        "href",
        "https://dioxuspress.dev/?lang=zh",
      );
      await expect
        .poll(() => zhPage.evaluate(() => window.localStorage.getItem("dxui-lang")))
        .toBe("zh");
      await expectReadable(zhPage, "/components/button (toggled zh-CN)", { audit: true });

      await expectNoSidewaysScroll(zhPage, "/components/button (375px zh-CN)");
      await zhPage.setViewportSize({ width: 375, height: 800 });
      await zhPage.getByRole("button", { name: "打开组件导航菜单" }).click();
      const zhMenu = zhPage.getByRole("dialog");
      await expect(zhMenu).toBeVisible();
      await zhMenu.getByRole("link", { name: "Dialog 对话框", exact: true }).click();
      await expect(zhMenu).toBeHidden();

      if (zhErrors.length > 0) {
        throw new Error(`zh-CN console errors: ${zhErrors.join("; ")}`);
      }
    } finally {
      await zhContext.close();
    }
  } finally {
    await browser.close();
  }
}

try {
  if (!artifact) await server.ready();
  await run();
  if (!pr && !scriptsOnly && !navigationOnly) console.log(contrastOnly
    ? `site contrast passed (two Badge visits, ${presets.length} presets, transition and failure checks)`
    : `site verification passed (${routes.length} routes, ${examples.length} examples, ${presets.length} presets on ${presetPages.length} pages)`,
  );
} catch (error) {
  console.error(error instanceof Error ? error.message : error);
  process.exitCode = 1;
} finally {
  await server.stop();
}
