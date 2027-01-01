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

async function dialogs(page) {
  const root = page.locator("html");
  const locks = (count) => expect.poll(() => root.getAttribute("data-dxui-scroll-locks")).toBe(count);
  const view = page.locator("#raised");
  const trigger = view.locator("[aria-haspopup=dialog]");
  const panel = view.locator("[role=dialog]");
  const overlay = view.locator("[aria-haspopup=dialog] + div");
  const cancel = panel.getByRole("button", { name: "Cancel" });
  const open = async () => {
    await trigger.press("Enter");
    await expect(cancel).toBeFocused();
    await locks("1");
    expect(await panel.evaluate((node) => {
      const box = node.getBoundingClientRect();
      return Math.abs(box.x + box.width / 2 - innerWidth / 2) < 1 &&
        Math.abs(box.y + box.height / 2 - innerHeight / 2) < 1;
    })).toBe(true);
  };
  const close = async () => {
    await page.keyboard.press("Escape");
    await expect(trigger).toBeFocused();
    await locks(null);
    await expect(view.getByRole("dialog")).toHaveCount(0);
    for (const part of [overlay, panel]) {
      expect(await part.evaluate((node) => node.hidden && node.inert &&
        !node.contains(document.elementFromPoint(innerWidth / 2, innerHeight / 2)))).toBe(true);
    }
  };
  await expect(panel).toHaveCSS("transition-duration", "0.135s");
  await view.evaluate((node) => {
    node.style.setProperty("--dxui-duration", "3s");
    node.style.setProperty("--dxui-duration-fast", "3s");
  });
  await open();
  for (const part of [overlay, panel]) expect(await part.evaluate(running)).toContain("opacity");
  await close();
  expect(await panel.evaluate(running)).toContain("display");
  await open();
  await page.emulateMedia({ reducedMotion: "reduce" });
  await expect(panel).toHaveCSS("transition-property", "none");
  await expect(panel).toHaveCSS("opacity", "1");
  await close();
  expect(await panel.evaluate(running)).toEqual([]);
  await page.emulateMedia({ reducedMotion: "no-preference" });
  await open();
  await panel.evaluate((node) => node.getAnimations().forEach((animation) => animation.finish()));
  await close();
  expect(await panel.evaluate(running)).toContain("opacity");
  await view.evaluate((node) => node.dataset.dxuiMotion = "off");
  await expect(panel).toHaveCSS("display", "none");
  for (const mode of ["off", "zero", "fallback"]) {
    if (mode === "zero") await view.evaluate((node) => {
      delete node.dataset.dxuiMotion;
      node.style.setProperty("--dxui-duration", "0ms");
      node.style.setProperty("--dxui-duration-fast", "0ms");
    });
    if (mode === "fallback") await view.evaluate((node) => {
      node.style.removeProperty("--dxui-duration");
      node.style.removeProperty("--dxui-duration-fast");
      for (const child of node.querySelectorAll("div[data-state]")) child.style.transitionBehavior = "normal";
    });
    await open();
    if (mode !== "fallback") expect(await panel.evaluate(running)).toEqual([]);
    await close();
    for (const part of [overlay, panel]) await expect(part).toHaveCSS("display", "none", { timeout: 500 });
  }

  await page.goto(new URL("/layers", page.url()).href);
  const outer = page.getByRole("button", { name: "Edit alerts" });
  const inner = page.getByRole("button", { name: "Discard changes" });
  const leave = page.getByRole("link", { name: "Leave" });
  await root.evaluate((node) => {
    node.style.paddingRight = "7px";
    node.style.setProperty("--dxui-duration-fast", "3s");
  });
  await outer.press("Enter");
  await locks("1");
  await inner.press("Enter");
  await locks("2");
  await expect(page.getByText("Keep editing")).toBeFocused();
  await page.keyboard.press("Escape");
  await locks("1");
  await expect(inner).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(page.getByRole("button", { name: "Cancel" })).toBeFocused();
  await inner.press("Enter");
  await locks("2");
  await page.evaluate(() => document.activeElement.blur());
  await page.keyboard.press("Escape");
  await locks("1");
  await expect(inner).toBeFocused();
  await page.keyboard.press("Escape");
  await locks(null);
  await expect(outer).toBeFocused();
  await outer.press("Enter");
  await locks("1");
  await inner.press("Enter");
  await locks("2");
  await leave.press("Enter");
  await expect(trigger).toBeVisible();
  await locks(null);
  expect(await root.evaluate((node) => [node.style.overflow, node.style.paddingRight])).toEqual(["", "7px"]);
  console.log("Dialog entrance, exit, fallback, nested focus and route disposal passed");
}

async function panels(page) {
  await page.goto(new URL("/layers", page.url()).href);
  const root = page.locator("#panels");
  const sections = root.locator("section");
  await expect(sections).toHaveCount(6);
  await root.evaluate((node) => {
    node.style.setProperty("--dxui-duration", "3s");
    node.style.setProperty("--dxui-duration-fast", "3s");
  });
  for (const [index, side] of [null, "bottom", "left", "right", "top", "bottom"].entries()) {
    const section = sections.nth(index);
    const trigger = section.locator("[aria-haspopup]");
    const panel = section.locator("[aria-modal]");
    const overlay = section.locator("div[data-state]:not([role])");
    const open = async () => {
      await trigger.press("Enter");
      await expect(panel.locator("button")).toBeFocused();
      await expect(page.locator("html")).toHaveAttribute("data-dxui-scroll-locks", "1");
      if (side) {
        const box = await panel.boundingBox();
        const { width, height } = page.viewportSize();
        expect({ left: box.x, right: width - box.x - box.width, top: box.y,
          bottom: height - box.y - box.height }[side]).toBeCloseTo(0, 0);
      }
    };
    const close = async () => {
      await page.keyboard.press("Escape");
      await expect(trigger).toBeFocused();
      await expect(page.locator("html")).not.toHaveAttribute("data-dxui-scroll-locks");
      await expect(section.getByRole(index ? "dialog" : "alertdialog")).toHaveCount(0);
      for (const part of [overlay, panel]) {
        expect(await part.evaluate((node) => node.hidden && node.inert &&
          getComputedStyle(node).pointerEvents === "none")).toBe(true);
      }
    };
    await open();
    for (const part of [overlay, panel]) expect(await part.evaluate(running)).toContain("opacity");
    await panel.locator("button").dispatchEvent("keydown", { key: "Escape", isComposing: true, bubbles: true });
    await expect(panel).toHaveAttribute("data-state", "open");
    await close();
    expect(await panel.evaluate(running)).toContain("display");
    await open();
    await page.emulateMedia({ reducedMotion: "reduce" });
    await expect(panel).toHaveCSS("transition-property", "none");
    await close();
    await page.emulateMedia({ reducedMotion: "no-preference" });
    await open();
    await close();
    await section.evaluate((node) => node.dataset.dxuiMotion = "off");
    await expect(panel).toHaveCSS("display", "none");
    for (const mode of ["off", "zero", "fallback"]) {
      if (mode === "zero") await section.evaluate((node) => {
        delete node.dataset.dxuiMotion;
        node.style.cssText = "--dxui-duration:0ms;--dxui-duration-fast:0ms";
      });
      if (mode === "fallback") await section.evaluate((node) => {
        node.style.cssText = "";
        for (const part of node.querySelectorAll("div[data-state]")) part.style.transitionBehavior = "normal";
      });
      await open();
      if (mode !== "fallback") expect(await section.evaluate(running)).toEqual([]);
      await close();
      await expect(panel).toHaveCSS("display", "none", { timeout: 500 });
    }
  }
  console.log("Drawer, AlertDialog and four Sheet sides passed motion, focus and dismissal checks");
}

async function uploadProgress(page) {
  const upload = page.locator("#upload");
  const bar = upload.getByRole("progressbar", { name: "File upload" });
  const fill = bar.locator(":scope > div");
  const percent = () => bar.evaluate((node) =>
    Math.round(100 * node.firstElementChild.getBoundingClientRect().width / node.getBoundingClientRect().width));
  async function edit(name, count) {
    const button = upload.getByRole("button", { name });
    await button.press("Enter");
    await expect(button).toBeFocused();
    await expect(bar).toHaveAttribute("aria-valuenow", String(count));
    await expect(bar).toHaveAttribute("aria-valuetext", count + " of 5 files");
    await expect(upload.getByRole("status")).toHaveText(count + " of 5 files");
  }

  await upload.evaluate((node) => {
    node.style.setProperty("--dxui-duration-fast", "2s");
    node.style.setProperty("--dxui-ease", "linear");
  });
  await expect(fill).toHaveCSS("transition-duration", "2s");
  await expect(fill).toHaveCSS("transition-timing-function", "linear");
  await edit("Add", 4);
  // Interrupt halfway between 60% and 80% without a wall-clock sleep.
  await fill.evaluate((node) => {
    const [transition] = node.getAnimations();
    transition.pause();
    transition.currentTime = 1000;
  });
  await expect.poll(percent).toBe(70);
  await edit("Remove", 3);
  expect(await fill.evaluate(running)).toEqual(["width"]);
  await upload.evaluate((node) => node.dataset.dxuiMotion = "off");
  await expect.poll(percent).toBe(60);
  await edit("Add", 4);
  expect(await fill.evaluate(running)).toEqual([]);
  expect(await percent()).toBe(80);
  await upload.evaluate((node) => delete node.dataset.dxuiMotion);
  await edit("Remove", 3);
  expect(await fill.evaluate(running)).toEqual(["width"]);
  await page.emulateMedia({ reducedMotion: "reduce" });
  await expect.poll(percent).toBe(60);
  await edit("Add", 4);
  expect(await fill.evaluate(running)).toEqual([]);
  expect(await percent()).toBe(80);
  await page.emulateMedia({ reducedMotion: "no-preference" });
  await edit("Remove", 3);
  expect(await fill.evaluate(running)).toEqual(["width"]);
  return fill.evaluateHandle((node) => node.getAnimations()[0]);
}

async function effects(page) {
  await page.goto(new URL("/effects", page.url()).href);
  const main = page.locator("main");
  const button = page.getByRole("button", { name: "Add a minute" });
  const timer = page.getByRole("timer", { name: "Reading time" });
  const aura = main.locator("[data-aura-tone]");
  const glow = aura.locator(':scope > [aria-hidden="true"]');
  await expect(aura).toHaveCSS("overflow", "visible");
  await expect(glow).toHaveCSS("pointer-events", "none");
  await expect(glow).toHaveCSS("filter", /blur\(/);
  expect(await aura.evaluate((node) => [
    node.scrollWidth - node.clientWidth, node.scrollHeight - node.clientHeight,
  ])).toEqual([0, 0]);
  await button.press("Enter");
  await expect(button).toBeFocused();
  await expect(timer).toHaveText("00:01:00");
  await timer.evaluate((node) => node.parentElement.dir = "rtl");
  expect(await timer.evaluate((node) =>
    node.firstElementChild.getBoundingClientRect().left < node.lastElementChild.getBoundingClientRect().left,
  )).toBe(true);
  await timer.evaluate((node) => node.parentElement.removeAttribute("dir"));
  const box = await button.boundingBox();
  await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2);
  await expect(timer).toHaveText("00:02:00");
  const tilt = main.locator("[data-hover-3d-active]");
  const surface = tilt.locator(":scope > div").first();
  const busy = main.locator("#busy");
  const swap = main.getByRole("button", { name: "Rotate" });
  const slide = main.getByText("Draft");
  const step = (index) => main.getByRole("button", { name: "Step " + index });
  await expect(busy.getByRole("status", { name: "Saving" })).toHaveCount(7);
  await expect.poll(async () => (await busy.evaluate(running)).length).toBe(13);
  const shine = surface.locator(':scope > [aria-hidden="true"]');
  const bounds = await tilt.boundingBox();
  const move = (x, y) => page.mouse.move(
    bounds.x + bounds.width * (x + 1.5) / 3,
    bounds.y + bounds.height * (y + 1.5) / 3,
  );
  for (const y of [-1, 0, 1]) {
    for (const x of [-1, 0, 1]) {
      await move(x, y);
      const active = x !== 0 || y !== 0;
      await expect(tilt).toHaveAttribute("data-hover-3d-active", String(active));
      await expect(surface).toHaveCSS("--dxui-tilt",
        `perspective(900px) rotateX(${-10 * y}deg) rotateY(${10 * x}deg) scale3d(${active ? "1.02, 1.02, 1.02" : "1, 1, 1"})`);
    }
  }
  await expect(surface).not.toHaveCSS("transform", "none");
  await expect(shine).toHaveCSS("opacity", "1");
  await page.mouse.move(0, 0);
  await expect(tilt).toHaveAttribute("data-hover-3d-active", "false");
  await expect(shine).toHaveCSS("opacity", "0");
  await move(-1, -1);
  await expect(tilt).toHaveAttribute("data-hover-3d-active", "true");
  await tilt.dispatchEvent("pointercancel", { pointerType: "pen" });
  await expect(tilt).toHaveAttribute("data-hover-3d-active", "false");
  await swap.press("Space");
  await expect(swap).toHaveAttribute("aria-pressed", "true");
  expect(await swap.evaluate(running)).toContain("rotate");
  await step(1).press("Enter");
  expect(await slide.evaluate(running)).toContain("transform");
  for (const mode of ["local", "system"]) {
    if (mode === "local") await main.evaluate((node) => node.dataset.dxuiMotion = "off");
    else await page.emulateMedia({ reducedMotion: "reduce" });
    await move(1, mode === "local" ? 1 : -1);
    await expect(tilt).toHaveAttribute("data-hover-3d-active", "true");
    await expect(surface).toHaveCSS("transform", "none");
    await expect(shine).toHaveCSS("display", "none");
    expect(await main.evaluate(running)).toEqual([]);
    await expect(busy.getByText("Saving changes")).toBeVisible();
    await expect(busy.getByRole("status", { name: "Saving" })).toHaveCount(7);
    await button.click();
    await expect(timer).toHaveText(mode === "local" ? "00:03:00" : "00:04:00");
    await swap.press("Space");
    await expect(main.locator('[aria-pressed="' + (mode === "system") + '"]')).toHaveCount(3);
    await step(mode === "local" ? 0 : 1).press("Enter");
    await expect(slide).toHaveAttribute("data-selected", String(mode === "local"));
    expect(await main.evaluate(running)).toEqual([]);
    await main.evaluate((node) => delete node.dataset.dxuiMotion);
  }
  await page.emulateMedia({ reducedMotion: "no-preference" });
  const width = await uploadProgress(page);
  const handles = await busy.evaluateHandle((node) => node.getAnimations({ subtree: true }));
  expect(await handles.evaluate((items) => items.length)).toBe(13);
  await main.getByRole("link", { name: "Back to settings" }).click();
  await expect(page.locator("#raised")).toBeVisible();
  await expect.poll(() => width.evaluate((effect) => effect.playState)).toBe("idle");
  await width.dispose();
  console.log("Upload progress passed reversal, focus, preferences and unmount checks");
  await expect.poll(() => handles.evaluate((items) => items.every((item) => item.playState === "idle"))).toBe(true);
  await handles.dispose();
  console.log("Hover3D, Aura, Swap, Carousel, Countdown and 13 decorative animations passed");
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
      await dialogs(page);
      await panels(page);
      await effects(page);
      expect(await csp.violations()).toEqual([]);
      const touch = await browser.newPage({ hasTouch: true, viewport: { width: 320, height: 720 } });
      const mobileCsp = await watchCspViolations(touch);
      await touch.goto(server.url + "/effects");
      await touch.getByRole("button", { name: "Add a minute" }).tap();
      await expect(touch.getByRole("timer")).toHaveText("00:01:00");
      await expect(touch.locator("[data-hover-3d-active]")).toHaveAttribute("data-hover-3d-active", "false");
      expect(await mobileCsp.violations()).toEqual([]);
    } finally {
      await browser.close();
    }
  }
} finally {
  await server.stop();
}
