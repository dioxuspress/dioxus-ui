#!/usr/bin/env node
import { mkdirSync } from "node:fs";
import { expect } from "@playwright/test";
import { launchBrowser, serveDioxusWebWithStrictCsp, watchCspViolations } from "./browser-check-support.mjs";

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
    const save = view.getByRole("button", { name: "Save" });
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

const browser = await launchBrowser("scripts/visual-verify.mjs");
const server = serveDioxusWebWithStrictCsp({ packageName: "dioxus-ui-web-demo", bin: "visual", port: 45248 });
try {
  await server.ready();
  const page = await browser.newPage();
  const csp = await watchCspViolations(page);
  await page.goto(server.url);
  await settings(page);
  expect(await csp.violations()).toEqual([]);
  console.log("Visual comparison passed under strict CSP");
} finally {
  await browser.close();
  await server.stop();
}
