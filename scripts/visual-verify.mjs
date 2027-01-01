#!/usr/bin/env node
import { mkdirSync, readdirSync } from "node:fs";
import { expect } from "@playwright/test";
import { launchBrowser, lowContrastText, tapTargets, serveDioxusWebWithStrictCsp, watchCspViolations } from "./browser-check-support.mjs";

async function snapshot(page, name) {
  if (!process.argv.includes("--screenshots")) return;
  mkdirSync("target/visual", { recursive: true });
  await page.screenshot({
    path: `target/visual/${name}.png`,
    fullPage: !name.startsWith("modal-"),
    animations: "disabled",
  });
}

async function geometry(view) {
  await view.evaluate((node) => {
    for (const animation of node.getAnimations({ subtree: true })) {
      if (animation instanceof CSSTransition) animation.finish();
    }
  });
  return view.locator(".settings, [aria-haspopup], [role=dialog]").evaluateAll((nodes) =>
    nodes.map((node) => {
      const { borderRadius, boxShadow, borderColor } = getComputedStyle(node);
      return { borderRadius, boxShadow, borderColor, width: node.offsetWidth };
    }));
}

async function settings(page) {
  const plain = page.locator("#plain");
  const raised = page.locator("#raised");
  const scope = "data-dxui-surface";
  await expect(raised).toHaveAttribute(scope, "raised");
  await expect(plain.locator(".settings")).toHaveCSS("border-radius", "6px");
  for (const width of [1120, 320]) {
    await page.setViewportSize({ width, height: 800 });
    for (const theme of ["light", "dark", "acid", "nord"]) {
      await page.locator("#palette").selectOption(theme);
      await expect(page.locator("main")).toHaveAttribute("data-theme", theme);
      const base = await geometry(plain);
      const current = await geometry(raised);
      expect(base[0].borderRadius).toBe(theme === "acid" ? "14px" : "6px");
      expect(await raised.innerText()).toBe(await plain.innerText());
      expect(current.map((s) => s.width)).toEqual(base.map((s) => s.width));
      expect(current.map((s) => s.borderRadius)).toEqual(["20px", "10px", "20px"]);
      expect(current[0].boxShadow).not.toBe(base[0].boxShadow);
      await raised.evaluate((node, key) => node.removeAttribute(key), scope);
      expect(await geometry(raised)).toEqual(base);
      await raised.evaluate((node, key) => node.setAttribute(key, "raised"), scope);
      expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(width);
      await snapshot(page, `${theme}-${width}`);
    }
  }
  for (const view of [plain, raised]) {
    await expect(view.getByRole("status")).toHaveText("Saved");
    await view.getByRole("switch").last().click();
  }
  for (const view of [plain, raised]) {
    const status = view.getByRole("status");
    const toggle = view.getByRole("switch").last();
    const save = view.getByRole("button", { name: "Save", exact: true });
    const modal = view.getByRole("dialog");
    await expect(status).toHaveText("Unsaved");
    await save.click();
    await expect(modal).toBeVisible();
    await expect(modal).toHaveAccessibleName("Save changes?");
    await expect(modal).toContainText("Weekly digestOn");
    await snapshot(page, `modal-${await view.getAttribute("id")}`);
    await modal.getByRole("button", { name: "Cancel" }).click();
    await expect(save).toBeFocused();
    await expect(toggle).toBeChecked();
    await expect(status).toHaveText("Unsaved");
    await save.press("Enter");
    await modal.getByRole("button", { name: "Confirm" }).click();
    await expect(status).toHaveText("Saved");
    await toggle.click();
    await view.getByRole("button", { name: "Reset" }).click();
    await expect(toggle).toBeChecked();
    await expect(status).toHaveText("Saved");
  }
  await page.locator("#language").click();
  await expect(raised.getByRole("switch").last()).toHaveAccessibleName("每周摘要");
  await plain.getByRole("switch").first().click();
  await raised.getByRole("switch").first().click();
  await raised.getByRole("button", { name: "保存" }).click();
  await expect(raised.getByRole("dialog")).toHaveAccessibleName("保存更改？");
  await page.keyboard.press("Escape");
  await expect(raised.getByRole("button", { name: "保存" })).toBeFocused();
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(320);
  await snapshot(page, "zh-320");
  await page.locator("#language").click();
}

async function reflow(page) {
  await page.evaluate(() => document.documentElement.style.fontSize = "200%");
  for (const width of [320, 375]) {
    await page.setViewportSize({ width, height: 760 });
    for (const dir of ["ltr", "rtl"]) {
      await page.locator("main").evaluate((node, dir) => node.dir = dir, dir);
      expect(await page.evaluate(() => document.documentElement.scrollWidth), dir + " at 200%").toBe(width);
      const regions = page.locator(".settings, .states, .toolbar, #inspectors");
      expect(await regions.evaluateAll((nodes) => nodes.every((node) =>
        node.scrollWidth <= node.clientWidth + 1)), dir + " control groups at 200%").toBe(true);
      for (const view of [page.locator("#plain"), page.locator("#raised")]) {
        const save = view.locator("[aria-haspopup=dialog]");
        await save.press("Enter");
        const dialog = view.getByRole("dialog");
        await expect(dialog.getByRole("button").first()).toBeFocused();
        expect(await dialog.evaluate((node) => node.scrollWidth <= node.clientWidth + 1)).toBe(true);
        await page.keyboard.press("Tab");
        await expect(dialog.getByRole("button").last()).toBeFocused();
        await expect(dialog.getByRole("button").last()).toBeInViewport();
        await page.keyboard.press("Escape");
        await expect(save).toBeFocused();
      }
      await page.locator("#language").click();
    }
  }
  await page.locator("main").evaluate((node) => node.removeAttribute("dir"));
  await page.evaluate(() => document.documentElement.style.removeProperty("font-size"));
}

async function controls(page) {
  const view = page.locator("#raised");
  await page.setViewportSize({ width: 1120, height: 960 });
  await page.locator("#palette").selectOption("light");
  await expect(view.locator("input").first()).toHaveCSS("border-radius", "10px");
  await expect(view.locator("[role=status]")).toHaveCSS("border-radius", "10px");
  await expect(view.locator("[data-variant=border]")).toHaveCSS("border-radius", "20px");
  await expect(view.locator("[data-variant=dash]")).toHaveCSS("border-style", "dashed");
  expect(await view.getByText("Draft").evaluate((node) =>
    parseFloat(getComputedStyle(node).borderRadius) >= node.offsetHeight / 2)).toBe(true);
  const busy = view.getByRole("button", { name: "Saving", exact: true });
  await expect(busy).toBeDisabled();
  await expect(busy).toHaveAttribute("aria-busy", "true");
  await expect(view.getByText("Disabled")).toBeDisabled();
  const custom = view.locator(".custom");
  await expect(custom).toHaveCSS("border-radius", "0px");
  await expect(custom).toHaveCSS("padding-left", "8px");
  await expect(custom).not.toHaveClass(/shadow-\[shadow:/);
  const action = view.locator(".tones button").first();
  const depth = () => action.evaluate((node) => {
    for (const animation of node.getAnimations()) animation.finish();
    return getComputedStyle(node).boxShadow;
  });
  await page.mouse.move(0, 0);
  const idle = await depth();
  await action.hover();
  const hover = await depth();
  expect(hover).not.toBe(idle);
  await page.mouse.down();
  expect(await depth()).not.toBe(hover);
  await page.mouse.up();
  await custom.focus();
  await page.keyboard.press("Tab");
  await expect(view.locator("input").first()).toBeFocused();
  await page.keyboard.press("Shift+Tab");
  await expect(custom).toBeFocused();
  await expect(custom).toHaveCSS("box-shadow", /4px/);
  const invalid = view.locator("input[aria-invalid=true]");
  await invalid.focus();
  const destructive = await view.locator(".tones .bg-destructive").evaluate((node) => {
    for (const transition of node.getAnimations()) transition.finish();
    return getComputedStyle(node).backgroundColor;
  });
  await expect(invalid).toHaveCSS("border-color", destructive);
  expect(await invalid.evaluate((node) => getComputedStyle(node).boxShadow)).toContain(destructive);
  await invalid.blur();

  const themes = readdirSync("crates/dioxus-shadcn-cli/themes").filter((file) => file.endsWith(".css"));
  const failures = [];
  const switches = ":is(#plain, #raised) [role=switch]";
  await expect(page.locator(switches)).toHaveCount(4);
  for (const button of await view.locator(".tones button").all()) {
    await button.hover();
    for (const name of ["light", "dark", ...themes.map((file) => file.slice(0, -4))]) {
      await page.locator("main").evaluate((node, theme) => {
        node.classList.toggle("dark", theme === "dark");
        node.dataset.theme = theme;
        for (const animation of node.getAnimations({ subtree: true })) {
          if (animation instanceof CSSTransition) animation.finish();
        }
      }, name);
      for (const failure of await page.evaluate(lowContrastText, { switches })) {
        failures.push([name, failure]);
      }
    }
  }
  expect(failures).toEqual([]);
  await page.emulateMedia({ forcedColors: "active" });
  const first = page.locator(switches).first();
  await first.focus();
  await page.keyboard.press("Tab");
  await expect(page.locator(switches).nth(1)).toHaveCSS("outline-style", "solid");
  for (const control of await page.locator(switches).all()) {
    await expect.poll(() => control.evaluate((track) =>
      getComputedStyle(track).backgroundColor !== getComputedStyle(track.firstElementChild).backgroundColor
    )).toBe(true);
  }
  await page.emulateMedia({ forcedColors: "none" });
  // Prove the non-text check catches a thumb that blends into its track.
  await first.evaluate((node) => {
    node.firstElementChild.style.backgroundColor = getComputedStyle(node).backgroundColor;
  });
  expect(await page.evaluate(lowContrastText, { switches })).toContain("Switch unchecked thumb 1.00:1");
  console.log(themes.length, "presets plus light and dark passed");
}

function dimensions(root) {
  // Changing dir or zoom can start a thumb transition. Measure its final edge.
  for (const animation of root.getAnimations({ subtree: true })) {
    if (animation instanceof CSSTransition) animation.finish();
  }
  const size = (node) => [node.offsetWidth, node.offsetHeight];
  return Array.from(root.querySelectorAll("[data-density]"), (group) => {
    const all = (selector) => [...group.querySelectorAll(selector)];
    const icons = all("button:has(svg)");
    const switches = all("[role=switch]");
    const rtl = getComputedStyle(group).direction === "rtl";
    return {
      name: group.dataset.density,
      buttons: all(".toolbar button").map(size),
      icons: icons.map(size),
      inputs: all("input").map(size),
      switches: switches.map(size),
      centered: icons.every((button) => {
        const icon = button.firstElementChild.getBoundingClientRect();
        const box = button.getBoundingClientRect();
        return Math.abs(icon.x + icon.width / 2 - box.x - box.width / 2) < 1 &&
          Math.abs(icon.y + icon.height / 2 - box.y - box.height / 2) < 1;
      }),
      aligned: switches.every((track) => {
        const thumb = track.firstElementChild.getBoundingClientRect();
        const box = track.getBoundingClientRect();
        const gap = (track.ariaChecked === "true") !== rtl ? box.right - thumb.right : thumb.left - box.left;
        return Math.abs(gap - (thumb.top - box.top)) < 0.5;
      }),
    };
  });
}

async function density(page) {
  const root = page.locator("#inspectors");
  await root.waitFor();
  await expect(root.locator("svg").first()).toBeVisible();
  const touch = root.locator('[data-density="Touch"]');
  const targets = touch.locator("button, input");
  await expect(targets).toHaveCount(13);
  await root.evaluate((node) => node.removeAttribute("data-dxui-surface"));
  const legacy = await root.evaluate(dimensions);
  expect(legacy[0].buttons).toEqual(legacy[1].buttons);
  expect(legacy[0].inputs).toEqual(legacy[1].inputs);
  expect(legacy[2].icons).toEqual([[44, 48], [44, 48], [48, 48]]);
  await root.evaluate((node) => node.dataset.dxuiSurface = "raised");
  const expected = [
    [[28, 32, 32, 48], [32, 32, 48], [32, 32, 48]],
    [[28, 32, 40, 48], [32, 40, 48], [32, 40, 48]],
    [[48, 48, 48, 48], [48, 48, 48], [44, 44, 48]],
  ];
  for (const dir of ["ltr", "rtl"]) {
    await root.evaluate((node, dir) => node.dir = dir, dir);
    await page.evaluate(() => document.documentElement.style.fontSize = "200%");
    for (const item of await root.evaluate(dimensions)) expect(item.aligned, dir).toBe(true);
    await page.evaluate(() => document.documentElement.style.fontSize = "");
    for (const zoom of [1, 2]) {
      await page.setViewportSize({ width: zoom === 1 ? 1120 : 640, height: 900 });
      await root.evaluate((node, zoom) => node.style.zoom = zoom, zoom);
      const report = await root.evaluate(dimensions);
      if (zoom === 1) console.log(dir, JSON.stringify(report));
      for (const [index, item] of report.entries()) {
        const [buttons, icons, inputs] = expected[index];
        expect(item.buttons.map((size) => size[1]), item.name).toEqual(buttons);
        expect(item.icons).toEqual(icons.map((n) => [n, n]));
        expect(item.inputs.map((size) => size[1])).toEqual(inputs);
        expect(item.switches).toEqual([[36, 20], [44, 24], [52, 28]]);
        expect(item.centered).toBe(true);
        expect(item.aligned, dir).toBe(true);
      }
      expect(await root.evaluate((node) => node.scrollWidth <= node.clientWidth)).toBe(true);
      expect(await root.locator("svg").first().evaluate((node) => node.getBoundingClientRect().width)).toBe(16 * zoom);
    }
    await root.evaluate((node) => node.style.zoom = 1);
    await page.setViewportSize({ width: 320, height: 840 });
    await tapTargets(page, touch, targets);
    await expect(touch.getByRole("switch").first()).toBeChecked({ checked: dir === "ltr" });
    expect((await root.evaluate(dimensions))[2].aligned).toBe(true);
  }
  console.log("13 Touch controls × 9 taps in both directions passed");
}

const browser = await launchBrowser("scripts/visual-verify.mjs");
const server = serveDioxusWebWithStrictCsp({ packageName: "dioxus-ui-web-demo", bin: "visual", port: 45249 });
try {
  await server.ready();
  const page = await browser.newPage();
  const csp = await watchCspViolations(page);
  await page.goto(server.url);
  const mobile = await browser.newPage({ hasTouch: true });
  const mobileCsp = await watchCspViolations(mobile);
  await mobile.goto(server.url);
  await density(mobile);
  expect(await mobileCsp.violations()).toEqual([]);
  await mobile.close();
  await settings(page);
  await reflow(page);
  await controls(page);
  expect(await csp.violations()).toEqual([]);
  console.log("Visual comparison passed under strict CSP");
} finally {
  await browser.close();
  await server.stop();
}
