#!/usr/bin/env node
import { expect, webkit } from "@playwright/test";
import { launchBrowser, serveDioxusWebWithStrictCsp, watchCspViolations } from "./browser-check-support.mjs";

function running(node) {
  return node.getAnimations({ subtree: true }).map((effect) =>
    effect.transitionProperty ?? effect.animationName);
}

function atEdge(button) {
  const track = button.getBoundingClientRect();
  const thumb = button.firstElementChild.getBoundingClientRect();
  const gap = button.getAttribute("aria-checked") === "true"
    ? track.right - thumb.right : thumb.left - track.left;
  return Math.abs(gap - 2) < 0.1;
}

async function controls(page) {
  const view = page.locator("#raised");
  const action = view.locator(".tones button").first();
  const busy = view.locator("button[aria-busy=true]");
  const toggle = view.getByRole("switch").last();
  const thumb = toggle.locator("span");
  await expect(busy).toHaveAccessibleName("Saving");
  await expect(busy).toBeDisabled();
  await expect.poll(() => busy.evaluate(running)).toEqual(["spin"]);
  await view.evaluate((node) => node.dataset.dxuiMotion = "off");
  await expect(busy.locator("span")).toHaveCSS("animation-name", "none");
  await expect(page.locator("#plain button[aria-busy] span")).toHaveCSS("animation-name", "spin");
  await toggle.click();
  await expect(toggle).toBeChecked();
  expect(await toggle.evaluate(running)).toEqual([]);
  expect(await toggle.evaluate(atEdge)).toBe(true);
  await view.evaluate((node) => delete node.dataset.dxuiMotion);
  await expect(action).toHaveCSS("transition-duration", "0.135s");
  await expect(thumb).toHaveCSS("transition-duration", "0.2s");
  await expect(thumb).toHaveCSS("transition-timing-function", "ease-out");
  await expect(view.getByText("Disabled")).toHaveCSS("transition-property", "none");
  await expect(busy).toHaveCSS("transition-property", "none");

  // Stretch the period so interruptions do not depend on machine speed.
  await view.evaluate((node) => {
    node.style.setProperty("--dxui-duration-fast", "2s");
    node.style.setProperty("--dxui-duration", "2s");
  });
  await action.hover();
  expect(await action.evaluate(running)).toContain("box-shadow");
  const box = await action.boundingBox();
  await page.mouse.down();
  expect(await action.boundingBox()).toEqual(box);
  await page.mouse.up();
  await toggle.press("Space");
  await expect(toggle).not.toBeChecked();
  expect(await thumb.evaluate(running)).toContain("translate");
  await page.emulateMedia({ reducedMotion: "reduce" });
  await expect(thumb).toHaveCSS("transition-property", "none");
  expect(await toggle.evaluate(atEdge)).toBe(true);
  expect(await action.evaluate(running)).toEqual([]);
  expect(await busy.evaluate(running)).toEqual([]);
  await expect(busy).toHaveAccessibleName("Saving");
  await page.emulateMedia({ reducedMotion: "no-preference" });
  await expect(thumb).toHaveCSS("transition-duration", "2s");
  await toggle.click();
  expect(await thumb.evaluate(running)).toContain("translate");
  await view.evaluate((node) => node.dataset.dxuiMotion = "off");
  expect(await toggle.evaluate(running)).toEqual([]);
  expect(await toggle.evaluate(atEdge)).toBe(true);
  await view.evaluate((node) => {
    delete node.dataset.dxuiMotion;
    node.style.removeProperty("--dxui-duration");
    node.style.removeProperty("--dxui-duration-fast");
  });
  for (const checked of [false, true, false, true, false]) {
    await toggle.press("Space");
    await expect(toggle).toBeChecked({ checked });
  }
  await expect.poll(() => toggle.evaluate(running)).toEqual([]);
  expect(await toggle.evaluate(atEdge)).toBe(true);
  await toggle.click();
  await toggle.evaluate((node) => node.disabled = true);
  await expect(thumb).toHaveCSS("transition-property", "none");
  expect(await toggle.evaluate(running)).toEqual([]);
  expect(await toggle.evaluate(atEdge)).toBe(true);
  await toggle.evaluate((node) => node.disabled = false);
  console.log("Button and Switch passed local, system and interrupted motion checks");
}

const server = serveDioxusWebWithStrictCsp({ packageName: "dioxus-ui-web-demo", bin: "visual", port: 45250 });
try {
  await server.ready();
  for (const browserType of ["chromium", "webkit"]) {
    const browser = browserType === "webkit" ? await webkit.launch() : await launchBrowser("scripts/motion-verify.mjs");
    try {
      console.log(browserType, browser.version());
      const page = await browser.newPage({ reducedMotion: "no-preference" });
      const csp = await watchCspViolations(page);
      await page.goto(server.url);
      await controls(page);
      expect(await csp.violations()).toEqual([]);
    } finally {
      await browser.close();
    }
  }
} finally {
  await server.stop();
}
