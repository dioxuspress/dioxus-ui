// Shared pieces of the browser checks: serving a Dioxus Web package with
// `dx serve`, launching Chromium, and measuring text contrast.
import { createHash } from "node:crypto";
import { createServer, request } from "node:http";
import { once } from "node:events";
import { spawn, spawnSync } from "node:child_process";
import { existsSync, readFileSync, statSync } from "node:fs";
import { extname, join, normalize } from "node:path";
import { createRequire } from "node:module";
import { gzipSync } from "node:zlib";
import { chromium, expect } from "@playwright/test";

// Check the target of the preceding keyboard action without refocusing it.
export async function checkExampleOutline(control, offset = "0px", indicator = control) {
  await expect(control).toBeFocused();
  await expect(indicator).toHaveCSS("outline-style", "solid");
  await expect(indicator).toHaveCSS("outline-width", "2px");
  await expect(indicator).toHaveCSS("outline-offset", offset);
  await checkExampleFocusColors(indicator, "outlineColor");
}

// The input is transparent. Check the actual slot colors as well as the
// characters the browser replaces, including across the group separator.
export async function checkOtpSelection(field, group, selectLast = "Shift+ArrowLeft") {
  // iOS can suppress the native edit menu on a zero-opacity input.
  // Only the slots should paint the digits and caret.
  await expect(field).toHaveCSS("opacity", "1");
  await expect(field).toHaveCSS("color", "rgba(0, 0, 0, 0)");
  await expect(field).toHaveCSS("caret-color", "rgba(0, 0, 0, 0)");
  const selected = group.locator("[data-otp-selected]");
  const caret = group.locator("[data-otp-caret]");
  const at = async (index, side) => {
    await expect(caret).toHaveAttribute("data-index", String(index));
    await expect(caret).toHaveAttribute("data-otp-caret", side);
    await expect(selected).toHaveCount(0);
  };
  const last = group.locator('[data-index="3"]');
  const colors = () => last.evaluate((el) => {
    const style = getComputedStyle(el);
    return [style.color, style.backgroundColor];
  });
  await field.fill("1234");
  await field.selectText();
  await expect(selected).toHaveText(["1", "2", "3", "4"]);
  await expect(caret).toHaveCount(0);
  const highlight = await colors();
  await field.press("ArrowRight");
  await at(4, "empty");
  expect(await colors()).toEqual([...highlight].reverse());
  await field.press(selectLast);
  await expect(selected).toHaveText(["4"]);
  await expect(caret).toHaveCount(0);
  expect(await colors()).toEqual(highlight);
  await field.press("9");
  await expect(field).toHaveValue("1239");
  await at(4, "empty");
  // WebKit and Chromium move differently within a run of digits in RTL.
  if (selectLast === "Shift+ArrowLeft") await field.press("ArrowLeft");
  else await field.evaluate((el) => el.setSelectionRange(3, 3));
  await at(3, "start");
  await expect(group.locator("[data-active=true]")).toHaveAttribute("data-index", "4");
  await field.press("8");
  await expect(field).toHaveValue("12389");
  await at(4, "start");
  await field.press("Backspace");
  await expect(field).toHaveValue("1239");
  await at(3, "start");
  await field.selectText();
  await expect(selected).toHaveCount(4);
  await field.blur();
  await expect(selected).toHaveCount(0);
  await field.fill("123456");
  await at(5, "end");
  await field.evaluate((el) => el.setSelectionRange(5, 5));
  await at(5, "start");
  await field.evaluate((el) => el.setSelectionRange(0, 0));
  await at(0, "start");
  await field.blur();
  await expect(caret).toHaveCount(0);

  // Filtering a separator must leave the next edit beside the inserted digits.
  await field.fill("1234");
  await field.evaluate((el) => el.setSelectionRange(2, 2));
  await at(2, "start");
  await field.press("-");
  expect(await field.evaluate((el) => el.selectionStart)).toBe(2);
  await field.press("9");
  await expect(field).toHaveValue("12934");
  await field.press("Backspace");
  await expect(field).toHaveValue("1234");
  await field.page().keyboard.insertText("5-");
  await expect(field).toHaveValue("12534");
  await at(3, "start");
  await field.press("9");
  await expect(field).toHaveValue("125934");
  await field.evaluate((el) => el.setSelectionRange(2, 4));
  await field.page().keyboard.insertText("7-89");
  await expect(field).toHaveValue("127893");
  await at(5, "start");
  await field.blur();

  // Hit the visible digit through the transparent native input.
  await field.evaluate((el) => el.scrollIntoView({ block: "center", behavior: "instant" }));
  const rtl = await group.evaluate((el) => getComputedStyle(el).direction === "rtl");
  const click = async (index, fraction) => {
    const box = await group.locator(`[data-index="${index}"]`).boundingBox();
    const x = box.x + box.width * (rtl ? 1 - fraction : fraction);
    const y = box.y + box.height / 2;
    const mouse = field.page().mouse;
    await mouse.move(x, y);
    await mouse.down();
    // A horizontal move can start a real native selection at double text.
    await mouse.move(x, y + 1);
    await mouse.up();
    await expect(field).toBeFocused();
  };
  await click(2, 0.25);
  await at(2, "start");
  await click(2, 0.75);
  await at(3, "start");
  await click(5, 0.25);
  await at(5, "start");
  await click(5, 0.75);
  await at(5, "end");
  await field.fill("1234");
  await click(5, 0.75);
  await at(4, "empty");
  const gap = await group.locator('[role="presentation"][aria-hidden="true"]').boundingBox();
  await field.page().mouse.click(gap.x + gap.width / 2, gap.y + gap.height / 2);
  await at(3, "start");
  await field.press("9");
  await expect(field).toHaveValue("12394");
  await field.blur();
}

export async function checkExampleRing(control, indicator = control) {
  await expect(control).toBeFocused();
  await checkExampleFocusColors(indicator, "boxShadow");
}

// The default theme can give --ring and --foreground similar colors.
async function checkExampleFocusColors(control, property) {
  const [fallback, custom] = await control.evaluate((el, key) => {
    const original = el.style.cssText;
    el.style.setProperty("--foreground", "teal");
    el.style.setProperty("--dxui-focus", "initial");
    const fallback = getComputedStyle(el)[key];
    el.style.setProperty("--dxui-focus", "navy");
    const custom = getComputedStyle(el)[key];
    el.style.cssText = original;
    return [fallback, custom];
  }, property);
  const spread = property === "boxShadow" ? " 0px 0px 0px 2px" : "";
  expect(fallback).toContain("rgb(0, 128, 128)" + spread);
  expect(custom).toContain("rgb(0, 0, 128)" + spread);
}

// Both forms put an input before the action. Move to the action before
// the modal's deferred autofocus runs, then let the keyboard activate it.
export async function focusEarlyDialogAction(trigger) {
  await trigger.evaluate(async (opener) => {
    opener.focus();
    opener.click();
    await new Promise(requestAnimationFrame);
    const panel = document.getElementById(opener.getAttribute("aria-controls"));
    if (!panel || panel.hidden || document.activeElement !== opener) throw new Error("Missed the opening frame");
    const action = panel.querySelector("button");
    action.focus();
    if (document.activeElement !== action) throw new Error("Could not focus the action");
    await new Promise(requestAnimationFrame);
    await new Promise(requestAnimationFrame);
  });
}

// Queue dismissal before the modal's first focus frame, without racing
// separate browser commands. The rename form has a Save button inside.
export async function checkEarlyDialogClose(trigger, outside) {
  await trigger.evaluate(async (opener, target) => {
    opener.focus();
    opener.click();
    await new Promise(requestAnimationFrame);
    const panel = document.getElementById(opener.getAttribute("aria-controls"));
    if (!panel || panel.hidden || document.activeElement !== opener) throw new Error("Missed the opening frame");
    const save = panel.querySelector("button");
    save.focus();
    save.click();
    target?.focus();
    await new Promise(requestAnimationFrame);
  }, outside ? await outside.elementHandle() : null);
  await expect(trigger).toHaveAttribute("aria-expanded", "false");
  await expect(outside ?? trigger).toBeFocused();
  expect(await trigger.evaluate(() => document.documentElement.dataset.dxuiScrollLocks)).toBeUndefined();
}

export async function checkMenuButtonGap(button, menu) {
  const page = button.page();
  await expect(menu).toHaveCSS("--dxui-available-height", /^\d+px$/);
  const trigger = await button.boundingBox();
  const panel = await menu.boundingBox();
  // Allow one pixel for rounding the fixed position.
  expect(Math.max(panel.y - trigger.y - trigger.height, trigger.y - panel.y - panel.height)).toBeGreaterThanOrEqual(11);
  const items = menu.locator('[role^="menuitem"]:visible:not([aria-disabled=true])');
  await expect(items.first()).toBeFocused();
  const scroll = await page.evaluate(() => scrollY);
  for (const [key, item] of [["End", items.last()], ["Home", items.first()]]) {
    await page.keyboard.press(key);
    await expect(item).toBeFocused();
    await expect(item).toBeInViewport({ ratio: 1 });
    expect(await page.evaluate(() => scrollY)).toBe(scroll);
  }
}

// The first and last buttons own the outside corners in either direction.
export async function checkButtonGroupEdges(group) {
  await expect(group).toHaveCSS("gap", "0px");
  for (const dir of ["ltr", "rtl"]) {
    const edges = await group.evaluate((node, dir) => {
      const original = node.dir;
      node.dir = dir;
      const result = [...node.children].map((button) => {
        const style = getComputedStyle(button);
        return [style.borderInlineStartWidth, style.borderInlineEndWidth,
          style.borderStartStartRadius !== "0px", style.borderStartEndRadius !== "0px"];
      });
      if (original) node.dir = original;
      else node.removeAttribute("dir");
      return result;
    }, dir);
    expect(edges, dir).toEqual([
      ["1px", "1px", true, false],
      ["0px", "1px", false, false],
      ["0px", "1px", false, true],
    ]);
  }
}

// A page can fit while a multi-line label crosses the button border.
export function buttonLabelOverflow(root) {
  const problems = [];
  for (const button of root.querySelectorAll("button")) {
    if (!button.offsetWidth) continue;
    const box = button.getBoundingClientRect();
    const range = new Range();
    const nodes = document.createTreeWalker(button, NodeFilter.SHOW_TEXT);
    while (nodes.nextNode()) {
      const node = nodes.currentNode;
      if (!node.textContent.trim() || node.parentElement.closest("svg")) continue;
      const parent = node.parentElement;
      if (parent.clientWidth === 1 && getComputedStyle(parent).overflow === "hidden") continue;
      range.selectNodeContents(node);
      if ([...range.getClientRects()].some((line) =>
        line.left < box.left - 1 || line.right > box.right + 1 ||
        line.top < box.top - 1 || line.bottom > box.bottom + 1)) problems.push(node.textContent);
    }
  }
  return problems;
}

// Both examples start expanded on desktop. Keep that state separate from
// mobile visibility when switching breakpoints with a collapsed sidebar.
export async function checkSidebar(root, module, lang) {
  const page = root.page();
  const left = module === "sidebar_collapsible";
  const zh = lang === "zh";
  const panel = root.locator("aside");
  const trigger = root.locator("button[aria-expanded]");
  const name = left ? (zh ? "草稿" : "Drafts") : (zh ? "布局" : "Layout");
  const item = panel.getByRole("button", { name, exact: true });
  const engine = page.context().browser().browserType().name();
  const tab = process.platform === "darwin" && engine === "webkit" ? "Alt+Tab" : "Tab";
  const checkFocus = async (control) => {
    await expect(control).toBeFocused();
    await expect(control).toHaveCSS("outline-style", "solid");
    await expect(control).toHaveCSS("outline-width", "2px");
    await expect(control).toHaveCSS("outline-offset", "-2px");
  };
  const fits = async () => {
    await panel.evaluate((el) => Promise.all(el.getAnimations().map((a) => a.finished)));
    expect(await root.evaluate(buttonLabelOverflow), module).toEqual([]);
    expect(await root.evaluate((el) => [...el.querySelectorAll("aside, div, button")]
      .filter((node) => node.clientWidth && node.scrollWidth > node.clientWidth + 1)
      .map((node) => node.innerText.slice(0, 30))), module).toEqual([]);
  };
  await page.setViewportSize({ width: left ? 768 : 320, height: 640 });
  if (left) await expect(panel).toHaveAttribute("data-mobile", "false");
  await expect(trigger).toHaveAttribute("aria-controls", await panel.getAttribute("id"));
  await expect(trigger).toHaveAttribute("aria-expanded", "true");
  await fits();
  // Ctrl+B preserves the current input modality. Tab to the trigger first.
  await panel.getByRole("button").nth(left ? 2 : 0).press(left ? tab : "Shift+" + tab);
  await checkFocus(trigger);
  await trigger.press(left ? "Control+b" : "Enter");
  await expect(panel).toHaveAttribute("data-collapsed", "true");
  await checkFocus(trigger);
  await fits();
  await expect(item.locator("svg")).toBeVisible();
  await item.press("Enter");
  await expect(item).toHaveAttribute("aria-current", "page");
  await expect(root.getByRole("status")).toContainText(name);
  try {
    for (const scheme of engine === "chromium" ? ["light", "dark"] : [null]) {
      await page.emulateMedia({ reducedMotion: "reduce", forcedColors: scheme ? "active" : null, colorScheme: scheme });
      await item.press(tab);
      await checkFocus(panel.getByRole("button").nth(2));
      await expect(panel).toHaveCSS("transition-property", "none");
      await expect(trigger).toHaveCSS("transition-property", "none");
      if (!left) await expect(panel.locator("[aria-hidden][data-collapsed]")).toHaveCSS("transition-property", "none");
      expect(await item.evaluate((el) => {
        const marker = getComputedStyle(el, "::before");
        return parseFloat(marker.width) > 0 && marker.backgroundColor === getComputedStyle(el).color;
      })).toBe(true);
      // Mail ends at the trigger. Inspector starts there.
      if (left) await page.keyboard.press(tab);
      else await panel.getByRole("button").first().press("Shift+" + tab);
      await checkFocus(trigger);
    }
  } finally {
    await page.emulateMedia({ forcedColors: null, colorScheme: null, reducedMotion: null });
  }
  if (left) {
    await page.setViewportSize({ width: 320, height: 640 });
    await expect(panel).toBeHidden();
    await trigger.press("Enter");
    const dialog = root.getByRole("dialog", { name: zh ? "邮件" : "Mail" });
    await expect(dialog).toBeInViewport({ ratio: 0.99 });
    await expect(dialog.getByRole("button").first()).toBeFocused();
    await expect(dialog.getByRole("button", { name: zh ? "归档" : "Archive" })).toBeDisabled();
    await expect(item.locator("span")).not.toHaveCSS("width", "1px");
    await fits();
    await item.press("Enter");
    await expect(trigger).toBeFocused();
    await trigger.press("Control+b");
    await expect(dialog.getByRole("button").first()).toBeFocused();
    await page.keyboard.press("Escape");
    await checkFocus(trigger);
    await trigger.press("Enter");
    await expect(dialog.getByRole("button").first()).toBeFocused();
    await root.locator('.fixed[aria-hidden="true"]').click({ position: { x: 308, y: 250 } });
    await expect(dialog).toBeHidden();
    await expect(trigger).toBeFocused();
    await page.setViewportSize({ width: 768, height: 640 });
    await expect(panel).toHaveAttribute("data-mobile", "false");
  } else {
    const rail = root.locator('div[data-collapsed="true"][aria-hidden="true"]');
    const edge = await rail.boundingBox();
    const box = await panel.boundingBox();
    expect(Math.abs(edge.y - box.y) + Math.abs(edge.height - box.height)).toBeLessThan(3);
    expect(Math.abs(edge.x - box.x)).toBeLessThanOrEqual(edge.width);
  }
  await trigger.press("Enter");
  await expect(trigger).toHaveAttribute("aria-expanded", "true");
  await fits();
  await expect(item).toHaveAttribute("aria-current", "page");
}

// An early arrow must survive placement, or clear if Escape arrives first.
export async function checkEarlyListboxClose(trigger, highlighted) {
  const exercise = async (el, closeEarly) => {
    el.focus();
    el.click();
    await new Promise(requestAnimationFrame);
    const list = document.getElementById(el.getAttribute("aria-controls"));
    const panel = list?.closest("[data-dxui-listbox]");
    if (!panel || panel.hidden || panel.style.position === "fixed") throw new Error("Missed the opening frame");
    const press = (key) => el.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true }));
    press("ArrowDown");
    const value = list.querySelector("[data-highlighted]")?.dataset.value;
    if (!closeEarly) {
      await new Promise(requestAnimationFrame);
      const active = list.querySelector("[data-highlighted]");
      if (!active || active.dataset.value !== value || active.id !== el.getAttribute("aria-activedescendant")) {
        throw new Error("Placement lost the first keyboard highlight");
      }
    }
    press("Escape");
    await new Promise(requestAnimationFrame);
    return { value, closed: panel.hidden, marked: !!list.querySelector("[data-highlighted]"),
      active: el.getAttribute("aria-activedescendant") };
  };
  for (const closeEarly of [true, false]) {
    const result = await trigger.evaluate(exercise, closeEarly);
    expect(result).toEqual({ value: highlighted, closed: true, marked: false, active: null });
    await expect(trigger).toBeFocused();
  }
}

export async function checkForcedCommand(field, first, next) {
  const page = field.page();
  if (page.context().browser().browserType().name() !== "chromium") return;
  const list = page.locator("#" + await field.getAttribute("aria-controls"));
  const active = list.locator("[data-highlighted]");
  await page.emulateMedia({ forcedColors: "active" });
  try {
    await expect(field).toHaveAttribute("aria-activedescendant", first);
    await field.press("ArrowDown");
    await expect(field).toBeFocused();
    await expect(field).toHaveAttribute("aria-activedescendant", next);
    await expect(active).toHaveAttribute("id", next);
    await expect(list.getByRole("option").first()).toHaveCSS("outline-style", "none");
    for (const target of [field, active]) {
      await expect(target).toHaveCSS("outline-style", "solid");
      await expect(target).toHaveCSS("outline-width", "2px");
      await expect(target).toHaveCSS("outline-offset", "-2px");
    }
    await field.press("Home");
    await expect(active).toHaveAttribute("id", first);
    await expect(active).toHaveCSS("outline-style", "solid");
  } finally {
    await page.emulateMedia({ forcedColors: "none" });
  }
}

export async function checkForcedListbox(trigger, selected, highlighted) {
  const page = trigger.page();
  if (page.context().browser().browserType().name() !== "chromium") return;
  const panel = page.locator("[data-dxui-listbox]:visible");
  const active = panel.locator("[data-highlighted]");
  const value = (el) => el instanceof HTMLInputElement ? el.value : el.innerText;
  const before = await trigger.evaluate(value);
  await page.emulateMedia({ forcedColors: "active" });
  await checkEarlyListboxClose(trigger, highlighted);
  await trigger.press("ArrowDown");
  await expect(panel).toHaveAttribute("data-side", /.+/);
  // Select initially highlights its selection. Combobox opens without a highlight.
  if (await panel.getAttribute("role") === "listbox") {
    await expect(active).toHaveAttribute("data-value", selected);
    await expect(active).toHaveCSS("outline-style", "solid");
  }
  await page.keyboard.press("ArrowDown");
  await expect(active).toHaveAttribute("data-value", highlighted);
  await expect(trigger).toBeFocused();
  await expect(trigger).toHaveAttribute("aria-activedescendant", await active.getAttribute("id"));
  await expect(trigger).toHaveCSS("outline-style", "solid");
  await expect(trigger).toHaveCSS("outline-width", "2px");
  await expect(active).toHaveCSS("outline-style", "solid");
  await expect(active).toHaveCSS("outline-width", "2px");
  await expect(active).toHaveCSS("outline-offset", "-2px");
  const chosen = panel.getByRole("option", { selected: true });
  await expect(chosen).toHaveCount(selected ? 1 : 0);
  if (selected) {
    await expect(chosen).toHaveAttribute("data-value", selected);
    const mark = await chosen.evaluate((el) => {
      const tick = getComputedStyle(el, "::after");
      const surface = getComputedStyle(el.closest("[data-dxui-listbox]"));
      return tick.opacity === "1" && tick.maskImage !== "none" && tick.backgroundColor === getComputedStyle(el).color &&
        tick.backgroundColor !== surface.backgroundColor;
    });
    expect(mark).toBe(true);
    await expect(chosen).toHaveCSS("outline-style", "none");
  }
  expect(await active.evaluate((el) => getComputedStyle(el, "::after").opacity)).toBe("0");
  await page.keyboard.press("Escape");
  await expect(panel).toBeHidden();
  await expect(trigger).not.toHaveAttribute("aria-activedescendant", /./);
  expect(await trigger.evaluate(value)).toBe(before);
  await page.emulateMedia({ forcedColors: "none" });
  await checkExampleRing(trigger);
}

// WebKit can scroll just the caret into view. Check all four edges
// without letting a programmatic scroll hide a broken Tab path.
async function expectModalFocus(control) {
  await expect(control).toBeFocused();
  await expect.poll(() => control.evaluate((el) => {
    const box = el.getBoundingClientRect();
    const bounds = el.closest("[aria-modal=true]").getBoundingClientRect();
    return bounds.top >= 0 && bounds.bottom <= innerHeight &&
      box.top >= bounds.top + 4 && box.bottom <= bounds.bottom - 4 &&
      box.left >= bounds.left + 4 && box.right <= bounds.right - 4;
  })).toBe(true);
}

// Run before keyboard activation. WebKit can focus a surrounding tab panel
// instead of the button when a touch opens the modal.
async function checkModalPointerReturn(trigger, first, close) {
  const touch = await trigger.page().evaluate(() => navigator.maxTouchPoints > 0);
  const press = (button) => touch ? button.tap() : button.click();
  await press(trigger);
  await expect(first).toBeFocused();
  await press(close);
  await expect(close).toBeHidden();
  await expect(trigger).toBeFocused();
}

// Close comes last, either beside the title or in the Drawer footer.
export async function checkDialogCloseFocus(root, module) {
  const page = root.page();
  const engine = page.context().browser().browserType().name();
  const tab = process.platform === "darwin" && engine === "webkit" ? "Alt+Tab" : "Tab";
  const sides = module === "sheet_side";
  const drawer = module.startsWith("drawer_");
  const triggers = sides ? root.getByRole("button") : root.locator("button[aria-expanded]");
  const panel = root.getByRole("dialog");
  const buttons = panel.getByRole("button");
  const first = drawer ? buttons.first() :
    sides ? panel.getByRole("button", { name: /^(Done|完成)$/ }) : panel.getByRole("textbox");
  const close = panel.getByRole("button", { name: drawer ? /^(Cancel|取消)$/ : /^(Close|关闭)$/ });
  await expect(triggers).toHaveCount(sides ? 4 : 1);
  for (const trigger of await triggers.all()) await checkModalPointerReturn(trigger, first, close);
  if (module === "drawer_basic") {
    // Double text makes the step buttons large enough to mask missed corners.
    await triggers.press("Enter");
    await expect(buttons).toHaveCount(4);
    for (const button of await buttons.all()) {
      await expectModalFocus(button);
      expect((await button.evaluate(hitGrid, false)).misses).toEqual([]);
      await page.keyboard.press(tab);
    }
    await page.keyboard.press("Escape");
    await expect(triggers).toBeFocused();
  }
  if (module === "sheet_filter") {
    // At normal text size the next switch can intercept the bottom edge.
    await triggers.press("Enter");
    await expectModalFocus(first);
    await expect(panel.getByRole("switch")).toHaveCount(3);
    for (const toggle of await panel.getByRole("switch").all()) {
      expect((await toggle.evaluate(hitGrid)).misses).toEqual([]);
    }
    // Chrome can redirect a tap at the lower edge to the adjacent action
    // even when elementFromPoint returns the switch.
    const sale = await panel.getByRole("switch").last().boundingBox();
    const apply = await panel.getByRole("button", { name: /^(Apply filters|应用筛选)$/ }).boundingBox();
    expect(apply.y - sale.y - sale.height).toBeGreaterThanOrEqual(20);
    await page.keyboard.press("Escape");
    await expect(triggers).toBeFocused();
  }
  const size = await page.evaluate(() => document.documentElement.style.fontSize);
  if (engine === "chromium") await page.emulateMedia({ forcedColors: "active" });
  try {
    await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
    for (const trigger of await triggers.all()) {
      await trigger.press("Enter");
      await expectModalFocus(first);
      if (sides || module === "sheet_filter") {
        // At double text size these two short headings fit in two lines.
        expect(await panel.getByRole("heading").evaluate((heading) =>
          heading.clientHeight / parseFloat(getComputedStyle(heading).lineHeight)
        )).toBeLessThan(2.1);
      }
      await page.keyboard.press(tab);
      if (module === "sheet_filter") {
        for (const toggle of await panel.getByRole("switch").all()) {
          await expectModalFocus(toggle);
          await page.keyboard.press(tab);
        }
      }
      const count = { drawer_basic: 4, drawer_actions: 5, sheet_filter: 3 }[module] ?? 2;
      await expect(buttons).toHaveCount(count);
      for (let index = drawer || sides ? 1 : 0; index < count - 1; index++) {
        await expectModalFocus(buttons.nth(index));
        await page.keyboard.press(tab);
      }
      await expectModalFocus(close);
      await expect(close).toHaveCSS("opacity", "1");
      if (engine === "chromium") {
        await expect(close).toHaveCSS("outline-style", "solid");
        await expect(close).toHaveCSS("outline-width", "2px");
      }
      expect((await close.evaluate(hitGrid, false)).misses).toEqual([]);
      expect(await close.evaluate((button, inFooter) => {
        const dialog = button.closest("[role=dialog]");
        const header = dialog.firstElementChild.getBoundingClientRect();
        const box = button.getBoundingClientRect();
        if (dialog.scrollWidth > dialog.clientWidth) return false;
        if (inFooter) return box.top >= header.bottom && getComputedStyle(button).position === "static";
        return getComputedStyle(dialog).direction === "rtl" ? box.right < header.left : header.right < box.left;
      }, drawer)).toBe(true);
      await page.keyboard.press(tab);
      await expectModalFocus(first);
      if (module === "drawer_basic") {
        // On short screens Tab can reach Decrease while the value stays clipped.
        await expect(panel.locator("[aria-live=polite]")).toBeInViewport({ ratio: 0.99 });
      }
      await page.keyboard.press("Shift+" + tab);
      await expectModalFocus(close);
      await page.keyboard.press("Enter");
      await expect(trigger).toBeFocused();
    }
  } finally {
    await page.evaluate((value) => { document.documentElement.style.fontSize = value; }, size);
    if (engine === "chromium") await page.emulateMedia({ forcedColors: "none" });
  }
}

export async function checkAlertDialogFocus(root, transfer) {
  const page = root.page();
  const engine = page.context().browser().browserType().name();
  const tab = process.platform === "darwin" && engine === "webkit" ? "Alt+Tab" : "Tab";
  const trigger = root.locator("button[aria-expanded]");
  const panel = root.getByRole("alertdialog");
  const cancel = panel.getByRole("button", { name: /^(Cancel|取消)$/ });
  const action = panel.getByRole("button").last();
  const field = panel.getByRole("textbox");
  if (transfer) await checkModalPointerReturn(trigger, field, cancel);
  const size = await page.evaluate(() => document.documentElement.style.fontSize);
  if (engine === "chromium") await page.emulateMedia({ forcedColors: "active" });
  try {
    if (transfer) await page.evaluate(() => { document.documentElement.style.fontSize = "200%"; });
    await trigger.press("Enter");
    if (transfer) {
      await expectModalFocus(field);
      await expect(action).toBeDisabled();
      await page.keyboard.press("Shift+" + tab);
      await expectModalFocus(cancel);
      await page.keyboard.press(tab);
      await expectModalFocus(field);
      await field.fill(" acme-prod ");
      await expect(action).toBeEnabled();
      await page.keyboard.press(tab);
    }
    for (const button of [cancel, action]) {
      await expectModalFocus(button);
      if (engine === "chromium") {
        await expect(button).toHaveCSS("outline-style", "solid");
        await expect(button).toHaveCSS("outline-width", "2px");
        await expect(button).toHaveCSS("outline-offset", "2px");
        await expect(button).toHaveCSS("border-top-width", "1px");
      }
      expect((await button.evaluate(hitGrid, false)).misses).toEqual([]);
      await page.keyboard.press(button === cancel || transfer ? tab : "Shift+" + tab);
    }
    await expectModalFocus(transfer ? field : cancel);
    if (transfer) await field.fill("");
    await page.keyboard.press("Escape");
    await expect(trigger).toBeFocused();
  } finally {
    if (transfer) await page.evaluate((value) => { document.documentElement.style.fontSize = value; }, size);
    if (engine === "chromium") await page.emulateMedia({ forcedColors: "none" });
  }
}

// Run on one Touch example. Leave the selected date and time unchanged.
export async function checkDatePickerFocus(root, module) {
  const page = root.page();
  const chromium = page.context().browser().browserType().name() === "chromium";
  const tab = process.platform === "darwin" && !chromium ? "Alt+Tab" : "Tab";
  const check = async (control) => {
    await expect(control).toBeFocused();
    await expect(control).toHaveCSS("outline-style", "solid");
    await expect(control).toHaveCSS("outline-width", "2px");
  };
  try {
    for (const scheme of chromium ? [null, "light", "dark"] : [null]) {
      await page.emulateMedia({ forcedColors: scheme ? "active" : null, colorScheme: scheme, reducedMotion: "reduce" });
      if (module !== "date_time_picker_wheel") {
        const trigger = root.locator("[aria-haspopup=dialog]");
        const dialog = root.getByRole("dialog");
        await expect(trigger).toHaveCSS("min-height", "44px");
        expect((await trigger.evaluate(hitGrid)).misses).toEqual([]);
        await trigger.press("Enter");
        await check(dialog.locator('[role=gridcell][tabindex="0"]'));
        const header = dialog.locator("select,button[aria-label]:not([role])");
        await expect(header).toHaveCount(2);
        for (const control of await header.all()) {
          await expect(control).toHaveCSS("height", "44px");
          expect((await control.evaluate(hitGrid)).misses).toEqual([]);
        }
        await header.first().press(tab);
        await check(header.last());
        await page.keyboard.press("Escape");
        await check(trigger);
        await expect(trigger).toHaveCSS("transition-property", "none");
      }
      if (module === "date_picker_input" || module === "date_time_picker_wheel") {
        const input = root.getByRole("textbox");
        const initial = await input.inputValue();
        await expect(input).toHaveCSS("border-style", "solid");
        await input.fill(module === "date_picker_input" ? "02/29/2027" : "2027-02-29 18:07");
        await expect(input).toHaveAttribute("aria-invalid", "true");
        await check(input);
        await expect(input).toHaveCSS("transition-property", "none");
        if (scheme) await expect(input).toHaveCSS("border-style", "dashed");
        await input.fill(initial);
        await expect(input).not.toHaveAttribute("aria-invalid", "true");
        await expect(input).toHaveCSS("border-style", "solid");
        await check(input);
      }
    }
    if (module === "date_picker_input" || module === "date_time_picker_wheel") {
      await checkPickerReselection(root, module === "date_picker_input");
    }
  } finally {
    await page.emulateMedia({ forcedColors: null, colorScheme: null, reducedMotion: null });
  }
}

async function checkPickerReselection(root, calendar) {
  const input = root.getByRole("textbox");
  const initial = await input.inputValue();
  const valid = calendar ? "02/29/2028" : "2028-02-29 18:07";
  const draft = calendar ? "02/29/2027" : "2027-02-29 18:07";
  await input.fill(valid);
  await expect(input).not.toHaveAttribute("aria-invalid", "true");
  // A second edit catches a reset that only works on the first pick.
  for (let attempt = 0; attempt < 2; attempt++) {
    await input.fill(draft);
    await expect(input).toHaveAttribute("aria-invalid", "true");
    if (calendar) {
      const trigger = root.locator("[aria-haspopup=dialog]");
      const day = root.locator('[role=gridcell][tabindex="0"]');
      await trigger.press("Enter");
      await expect(day).toBeFocused();
      await day.press("ArrowRight");
      await expect(day).toHaveAttribute("data-date", "2028-03-01");
      await day.press("Escape");
      await expect(trigger).toBeFocused();
      await expect(input).toHaveValue(draft);
      await trigger.press("Enter");
      await expect(day).toBeFocused();
      await expect(day).toHaveAttribute("data-date", "2028-02-29");
      await day.press("Enter");
      await expect(trigger).toBeFocused();
    } else {
      const day = root.getByRole("listbox", { name: /^(Day|日)$/ }).getByRole("option", { selected: true });
      await expect(day).toHaveText("29");
      await day.click();
    }
    await expect(input).toHaveValue(valid);
    await expect(input).not.toHaveAttribute("aria-invalid", "true");
    await expect(input).toHaveCSS("border-style", "solid");
  }
  await input.fill(initial);
}

// Both Calendar demos start on October 15. Leave selection and focus there.
export async function checkCalendarFocus(root) {
  const page = root.page();
  const engine = page.context().browser().browserType().name();
  const tab = process.platform === "darwin" && engine === "webkit" ? "Alt+Tab" : "Tab";
  const selected = root.locator('[data-date="2026-10-15"]');
  const next = root.locator('[data-date="2026-10-16"]');
  const columns = root.getByRole("listbox");
  const headers = root.locator("button:not([role]),select");
  const check = async (control) => {
    await expect(control).toBeFocused();
    await expect(control).toHaveCSS("outline-style", "solid");
    await expect(control).toHaveCSS("outline-width", "2px");
    await expect(control).toHaveCSS("outline-offset", "0px");
  };
  try {
    for (const scheme of engine === "chromium" ? [null, "light", "dark"] : [null]) {
      await page.emulateMedia({ forcedColors: scheme ? "active" : null, colorScheme: scheme, reducedMotion: "reduce" });
      await headers.first().press(tab);
      await check(headers.nth(1));
      await selected.press("ArrowRight");
      await check(next);
      await expect(selected).toHaveAttribute("aria-selected", "true");
      await expect(selected).toHaveCSS("transition-property", "none");
      expect(await selected.evaluate((el) => {
        const bar = getComputedStyle(el, "::before");
        return parseFloat(bar.width) > 0 && parseFloat(bar.height) >= 2 &&
          bar.backgroundColor === getComputedStyle(el).color;
      })).toBe(true);
      await next.press("ArrowLeft");
      await check(selected);
      if (!scheme) await expect(selected).toHaveCSS("box-shadow", /inset/);
      if (await columns.count()) {
        await columns.first().press(tab);
        await check(columns.nth(1));
      }
    }
  } finally {
    await page.emulateMedia({ forcedColors: null, colorScheme: null, reducedMotion: null });
  }
}

export async function checkMenuIndicators(nav) {
  const page = nav.page();
  const engine = page.context().browser().browserType().name();
  const tab = process.platform === "darwin" && engine === "webkit" ? "Alt+Tab" : "Tab";
  const current = nav.locator('[aria-current="page"]');
  const next = nav.getByRole("button").nth(1);
  const group = nav.locator("button[aria-expanded]");
  const arrow = () => group.evaluate((el) => {
    const style = getComputedStyle(el, "::after");
    return [style.rotate, style.transitionProperty, style.maskImage !== "none"];
  });
  try {
    for (const scheme of engine === "chromium" ? [null, "light", "dark"] : [null]) {
      await page.emulateMedia({ reducedMotion: "reduce", forcedColors: scheme ? "active" : null, colorScheme: scheme });
      await current.press(tab);
      for (const target of [next, group]) {
        if (target === group) await page.keyboard.press(tab);
        await expect(target).toBeFocused();
        await expect(target).toHaveCSS("outline-style", "solid");
        await expect(target).toHaveCSS("outline-width", "2px");
        await expect(target).toHaveCSS("outline-offset", "-2px");
      }
      for (const [item, pseudo] of [[current, "::before"], [group, "::after"]]) {
        expect(await item.evaluate((el, pseudo) => {
          const shape = getComputedStyle(el, pseudo);
          return parseFloat(shape.width) > 0 && shape.backgroundColor === getComputedStyle(el).color;
        }, pseudo)).toBe(true);
      }
      expect(await arrow()).toEqual(["180deg", "none", true]);
      await group.press("Space");
      await expect(group).toHaveAttribute("aria-expanded", "false");
      expect(await arrow()).toEqual(["none", "none", true]);
      await group.press("Enter");
      await expect(group).toHaveAttribute("aria-expanded", "true");
    }
  } finally {
    await page.emulateMedia({ forcedColors: null, colorScheme: null, reducedMotion: null });
  }
}

// The star mask clips input outlines. Its label must carry focus, even
// when the browser drops shadows and maps both star colors to Canvas.
export async function checkRatingStars(root) {
  const page = root.page();
  const focused = root.locator("label:focus-within");
  await expect(focused).toHaveCSS("outline-style", "solid");
  await expect(focused).toHaveCSS("outline-width", "2px");
  const stars = root.locator("[data-filled]");
  const masks = await stars.evaluateAll((nodes) => nodes.map((node) =>
    [node.dataset.filled, getComputedStyle(node).maskImage]));
  const shapes = new Map(masks);
  expect(shapes.size).toBe(2);
  expect(shapes.get("true")).not.toBe("none");
  expect(shapes.get("false")).toContain("stroke-width");
  expect(shapes.get("true")).not.toEqual(shapes.get("false"));
  for (const [state, mask] of masks) expect(mask).toBe(shapes.get(state));
  if (page.context().browser().browserType().name() !== "chromium") return;
  try {
    for (const colorScheme of ["light", "dark"]) {
      await page.emulateMedia({ forcedColors: "active", colorScheme });
      await expect(focused).toHaveCSS("outline-style", "solid");
      const ink = await focused.evaluate((label) => getComputedStyle(label).color);
      expect(await stars.evaluateAll((nodes, ink) =>
        nodes.every((star) => getComputedStyle(star).backgroundColor === ink), ink)).toBe(true);
    }
  } finally {
    await page.emulateMedia({ forcedColors: null, colorScheme: null });
  }
}

export async function checkInputGroupFocus(root) {
  const page = root.page();
  const engine = page.context().browser().browserType().name();
  const search = root.getByLabel(/Search components|搜索组件/);
  const clear = root.getByRole("button", { name: /Clear|清空/ });
  // WebKit on macOS skips buttons unless Option is held.
  const tab = process.platform === "darwin" && engine === "webkit" ? "Alt+Tab" : "Tab";
  for (const forced of engine === "chromium" ? [false, true] : [false]) {
    if (forced) await page.emulateMedia({ forcedColors: "active" });
    try {
      if (forced) {
        const groups = root.locator("[data-invalid]");
        await expect(groups).toHaveCount(4);
        for (const group of await groups.all()) {
          await group.getByRole("textbox").press("Shift");
          await expect(group).toHaveCSS("outline-style", "solid");
          await expect(group).toHaveCSS("outline-width", "2px");
          await expect(group).toHaveCSS("outline-offset", "2px");
        }
      }
      await search.press(tab);
      await expect(clear).toBeFocused();
      await expect(clear).toHaveCSS("outline-style", "solid");
      await expect(clear).toHaveCSS("outline-width", "2px");
      await expect(clear).toHaveCSS("outline-offset", "-2px");
      await page.keyboard.press("Enter");
      await expect(clear).toBeDisabled();
      await expect(search).toBeFocused();
      await expect(search).toHaveValue("");
      await expect(clear).toHaveCSS("outline-style", "none");
      await page.keyboard.type("dialog");
      await expect(clear).toBeEnabled();
    } finally {
      if (forced) await page.emulateMedia({ forcedColors: "none" });
    }
  }
}

export async function checkColorPickerFocus(root) {
  const page = root.page();
  const engine = page.context().browser().browserType().name();
  const tab = process.platform === "darwin" && engine === "webkit" ? "Alt+Tab" : "Tab";
  const presets = root.getByRole("group").getByRole("button");
  const blue = presets.first();
  const green = presets.nth(1);
  const field = root.locator("input[type=text]");
  const samples = root.getByRole("status").locator("[aria-hidden=true]");
  const dot = (button) => button.locator("[aria-hidden=true]");
  if (engine === "chromium") await page.emulateMedia({ forcedColors: "active" });
  try {
    await blue.press(tab);
    await expect(green).toBeFocused();
    await expect(blue).toHaveAttribute("aria-pressed", "true");
    await expect(dot(blue)).toHaveCSS("outline-style", "solid");
    await expect(dot(blue)).toHaveCSS("outline-width", "2px");
    await expect(dot(green)).toHaveCSS("outline-style", "none");
    await expect(dot(blue)).toHaveCSS("background-color", "rgb(37, 99, 235)");
    await expect(dot(green)).toHaveCSS("background-color", "rgb(5, 150, 105)");
    if (engine === "chromium") {
      await expect(green).toHaveCSS("outline-width", "2px");
      await expect(green).toHaveCSS("outline-style", "solid");
      await expect(blue).toHaveCSS("outline-style", "none");
    }
    await page.keyboard.press("Space");
    await expect(green).toBeFocused();
    await expect(green).toHaveAttribute("aria-pressed", "true");
    await expect(dot(green)).toHaveCSS("outline-width", "2px");
    await expect(dot(blue)).toHaveCSS("outline-style", "none");
    // WebKit can skip the native color input in keyboard navigation.
    await presets.last().press(tab);
    if (await root.locator("input[type=color]:focus").count()) await page.keyboard.press(tab);
    await expect(field).toBeFocused();
    await field.fill("#ab");
    await expect(field).toHaveAttribute("aria-invalid", "true");
    if (engine === "chromium") await expect(field.locator("..")).toHaveCSS("outline-width", "2px");
    await field.press("c");
    await expect(samples.first()).toHaveCSS("background-color", "rgb(170, 187, 204)");
    await expect(samples.last()).toHaveCSS("background-color", "rgb(5, 150, 105)");
    await field.press("Enter");
    await expect(samples.last()).toHaveCSS("background-color", "rgb(170, 187, 204)");
    await blue.press("Space");
    await expect(field).toHaveValue("#2563EB");
  } finally {
    if (engine === "chromium") await page.emulateMedia({ forcedColors: "none" });
  }
}

export async function checkNumberInputFocus(root) {
  const page = root.page();
  const fields = root.getByRole("spinbutton");
  const quantity = fields.first();
  const weight = fields.last();
  const row = quantity.locator("..");
  const buttons = row.getByRole("button");
  const chromium = page.context().browser().browserType().name() === "chromium";
  if (chromium) await page.emulateMedia({ forcedColors: "active" });
  try {
    await quantity.press("Tab");
    await expect(weight).toBeFocused();
    await page.keyboard.press("ArrowLeft");
    if (chromium) {
      await expect(weight.locator("..")).toHaveCSS("outline-style", "solid");
      await expect(weight.locator("..")).toHaveCSS("outline-width", "2px");
      await expect(row).toHaveCSS("outline-style", "none");
    }
    await page.keyboard.press("Shift+Tab");
    await expect(quantity).toBeFocused();
    for (const [button, start, bound, key] of [
      [buttons.last(), "9", "10", "ArrowDown"],
      [buttons.first(), "2", "1", "ArrowUp"],
    ]) {
      await quantity.fill(start);
      await button.click();
      await expect(button).toBeDisabled();
      await expect(quantity).toHaveValue(bound);
      await expect(quantity).toBeFocused();
      if (chromium) await expect(row).toHaveCSS("outline-offset", "2px");
      await page.keyboard.press(key);
      await expect(quantity).toHaveValue(start);
    }
    // A click still steps from the clamped draft, as after a real blur.
    await quantity.fill("12");
    await buttons.first().click();
    await expect(quantity).toHaveValue("9");
    await quantity.press("Home");
    await weight.fill("-");
    await buttons.last().click();
    await expect(weight).toHaveValue("2.5");
    await expect(quantity).not.toBeFocused();
    await expect(quantity).toHaveValue("2");
  } finally {
    if (chromium) await page.emulateMedia({ forcedColors: "none" });
  }
}

export async function checkFieldFocus(root, count) {
  const page = root.page();
  const fields = root.locator(":is(input, textarea, select):enabled");
  await expect(fields).toHaveCount(count);
  // WebKit can suppress box shadows on a native picker.
  for (const picker of await root.locator("select:enabled").all()) {
    await picker.press("Shift");
    await checkExampleOutline(picker);
  }
  for (const field of await root.locator(":is(input, textarea):enabled").all()) {
    await field.press("ArrowLeft");
    if (await field.getAttribute("aria-invalid") === "true") {
      await expect.poll(() => field.evaluate((el) => {
        const style = getComputedStyle(el);
        return style.boxShadow.includes(style.borderColor + " 0px 0px 0px 2px");
      })).toBe(true);
    } else {
      await checkExampleRing(field);
    }
  }
  if (page.context().browser().browserType().name() !== "chromium") return;
  await page.emulateMedia({ forcedColors: "active" });
  for (const field of await fields.all()) {
    await field.press("Shift+Tab");
    await page.keyboard.press("Tab");
    await expect(field).toBeFocused();
    await expect(field).toHaveCSS("outline-style", "solid");
    await expect(field).toHaveCSS("outline-width", "2px");
    await expect(field).toHaveCSS("outline-offset", "2px");
  }
  await page.emulateMedia({ forcedColors: "none" });
}

export async function checkDocumentPicker(root, lang) {
  const input = root.locator('input[type="file"]');
  const rows = root.getByRole("listitem");
  const file = (name) => ({ name, mimeType: "text/plain", buffer: Buffer.from("sample") });
  const long = "x".repeat(72) + ".txt";
  await input.setInputFiles(file("a.txt"));
  await expect(rows).toHaveText(["a.txt"]);
  expect(await root.evaluate(previewTextOverflow)).toEqual([]);
  await input.setInputFiles([file(long), file("notes.md"), file("notes.md")]);
  await expect(rows).toHaveText([long, "notes.md", "notes.md"]);
  expect(await root.evaluate(previewTextOverflow)).toEqual([]);
  await expect(input).toHaveAccessibleName(lang === "zh" ? "文档" : "Documents");
  await expect(input).toHaveAccessibleDescription(/PDF.*Markdown/);
  await expect(input).toHaveAttribute("accept", ".pdf,.md,.txt");
  expect((await input.evaluate(hitGrid)).misses).toEqual([]);
  await input.setInputFiles([]);
  await expect(rows).toHaveCount(0);
  await expect(root.getByRole("status")).toHaveText(lang === "zh" ? "尚未选择文件" : "No files selected");
}

export async function checkDropzone(root, lang) {
  const zh = lang === "zh";
  const input = root.locator('input[type="file"]');
  const area = root.locator("[data-dragging]");
  const toggle = root.locator("button");
  const accepted = root.getByRole("list", { name: zh ? "已选择的文件" : "Selected files" }).locator("li");
  const skipped = root.getByRole("list", { name: zh ? "已跳过的文件" : "Skipped files" }).locator("li");
  const long = "x".repeat(72) + ".PDF";
  // Construct the boundary files in the browser to avoid sending 20 MB over the wire.
  const send = (target, files) => target.evaluate((el, files) => {
    const data = new DataTransfer();
    for (const [name, size] of files) data.items.add(new File([new Uint8Array(size)], name));
    if (el instanceof HTMLInputElement) {
      el.files = data.files;
      el.dispatchEvent(new Event("change", { bubbles: true }));
    } else {
      for (const type of ["dragover", "drop"]) {
        el.dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, dataTransfer: data }));
      }
    }
  }, files);
  const names = [];
  for (const path of [input, area]) {
    await send(path, [[long, 10_000_000], ["extra.png", 10_000_001], ["x.pdf.txt", 1], ["a.JsOn", 0]]);
    names.push(long, "a.JsOn");
    await expect(accepted).toHaveText(names);
    await expect(skipped).toHaveText(zh
      ? [/extra\.png.*超过 10 MB/, /x\.pdf\.txt.*不支持的格式/]
      : [/extra\.png.*Over 10 MB/, /x\.pdf\.txt.*Unsupported format/]);
    expect(await root.evaluate(previewTextOverflow)).toEqual([]);
  }
  await expect(input).toHaveAccessibleName(zh ? "选择文件" : "Choose files");
  await expect(area).toHaveAccessibleName(zh ? "拖放文件" : "Drop files here");
  await expect(input).toHaveAccessibleDescription(/PDF.*PNG.*JSON.*10 MB/);
  await expect(input).toHaveAttribute("accept", ".pdf,.png,.json");
  await expect(toggle).toHaveAttribute("type", "button");
  for (const control of [input, toggle]) expect((await control.evaluate(hitGrid)).misses).toEqual([]);
  const label = root.locator("label");
  await input.focus();
  await checkExampleOutline(input, "2px", label);
  await toggle.press("Enter");
  await expect(input).toBeDisabled();
  await expect(label).toHaveCSS("outline-style", "none");
  await expect(toggle).toHaveText(zh ? "启用拖放区" : "Enable dropzone");
  await send(area, [["blocked.png", 1]]);
  await expect(accepted).toHaveText(names);
  await expect(skipped).toHaveCount(2);
  await toggle.press("Space");
  await expect(input).toBeEnabled();
  await input.focus();
  await checkExampleOutline(input, "2px", label);
  const [picker] = await Promise.all([
    root.page().waitForEvent("filechooser", { timeout: 5000 }),
    input.press("Enter"),
  ]);
  await picker.setFiles({ name: "ok.png", mimeType: "image/png", buffer: Buffer.from("ok") });
  await expect(accepted).toHaveText([...names, "ok.png"]);
  await expect(skipped).toHaveCount(0);
  expect(await root.evaluate(buttonLabelOverflow)).toEqual([]);
}

export async function checkAlertMessages(root, module, lang) {
  const zh = lang === "zh";
  const messages = module === "alert_status"
    ? (zh ? ["款项已收到", "存储空间即将用尽", "计划维护"] : ["Payment received", "Storage almost full", "Service update"])
    : (zh ? ["提示", "登录已过期", "迁移预览", "版本已发布"] : ["Heads up!", "Session expired", "Migration preview", "Release published"]);
  const alerts = root.getByRole("alert");
  await expect(alerts).toHaveCount(messages.length);
  await expect(alerts.locator("..").first()).toHaveAttribute("lang", lang);
  await expect(alerts).toContainText(messages);
  await expect(alerts.last()).toContainText(module === "alert_status" ? "02:00" : "0.7.0");
  expect(await root.evaluate(previewTextOverflow), module).toEqual([]);
}

export async function checkAlertActions(root, lang, attempts = 0) {
  const zh = lang === "zh";
  const button = (name) => root.getByRole("button", { name, exact: true });
  const dismiss = button(zh ? "关闭" : "Dismiss");
  const show = button(zh ? "显示更新通知" : "Show update notice");
  const retry = button(zh ? "重试" : "Retry");
  const alerts = root.getByRole("alert");
  const queued = (n) => zh ? `第 ${n} 次重试已排队。` : `Retry attempt #${n} queued.`;
  await expect(alerts).toContainText(zh ? ["CLI 有新版本", "同步已暂停"] : ["CLI update available", "Sync paused"]);
  const offline = zh ? "无法连接远程缓存。" : "Could not reach the remote cache.";
  await expect(alerts.last()).toContainText(attempts ? queued(attempts) : offline);
  if (!attempts) await expect(dismiss).not.toBeFocused();
  for (const action of [dismiss, retry]) {
    await expect(action).toHaveAttribute("type", "button");
    expect((await action.evaluate(hitGrid)).misses).toEqual([]);
  }
  expect(await root.evaluate(previewTextOverflow)).toEqual([]);
  for (const key of ["Enter", "Space"]) {
    await retry.press(key);
    attempts++;
    await expect(alerts.last()).toContainText(queued(attempts));
    await expect(retry).toBeFocused();
  }
  for (const [current, next, key] of [[dismiss, show, "Enter"], [show, dismiss, "Space"]]) {
    await current.press(key);
    await expect(current).toHaveCount(0);
    await expect(next).toBeFocused();
    await expect(next).toHaveAttribute("type", "button");
    await expect.poll(async () => (await next.evaluate(hitGrid, false)).misses).toEqual([]);
    await expect(alerts.last()).toContainText(queued(attempts));
    expect(await root.evaluate(buttonLabelOverflow)).toEqual([]);
    expect(await root.evaluate(previewTextOverflow)).toEqual([]);
  }
}

export async function checkStatusExample(root, module, lang) {
  const zh = lang === "zh";
  if (module === "status_presence") {
    await expect(root.getByRole("listitem")).toHaveText(zh
      ? ["所有系统运行正常", "性能下降", "严重故障", "计划维护", "未监控"]
      : ["All systems operational", "Degraded performance", "Major outage", "Scheduled maintenance", "Not monitored"]);
    await expect(root.locator('li [aria-hidden="true"]')).toHaveCount(5);
    await expect(root.getByRole("img")).toHaveCount(0);
  } else if (module === "status_sizes") {
    const dotLabels = zh ? ["API 正常", "任务积压", "副本同步中"] : ["API healthy", "Queue backlog", "Syncing replica"];
    await checkCaptions(root.getByRole("img"), dotLabels);
    const sizes = root.locator('span[aria-hidden="true"]:empty');
    await expect(sizes.locator("..")).toHaveText(zh ? ["小号", "中号", "大号"] : ["Small", "Medium", "Large"]);
    expect(await sizes.evaluateAll((nodes) => nodes.map((node) =>
      node.offsetWidth / parseFloat(getComputedStyle(document.documentElement).fontSize)))).toEqual([0.375, 0.5, 0.75]);
    await checkExampleMotion(root, ["pulse"]);
  } else if (module === "spinner_sizes") {
    const spinners = root.getByRole("status");
    await checkCaptions(spinners, zh ? ["加载中", "保存中", "上传中"] : ["Loading", "Saving", "Uploading"]);
    expect(await spinners.evaluateAll((nodes) => nodes.map((node) =>
      node.offsetWidth / parseFloat(getComputedStyle(document.documentElement).fontSize)))).toEqual([1, 1.25, 1.5]);
    await checkExampleMotion(root, ["spin", "spin", "spin"]);
  } else {
    const variants = ["Spinner", "Dots", "Ring", "Ball", "Bars", "Infinity"];
    const loaders = root.getByRole("status");
    await checkCaptions(loaders, zh ? ["旋转", "圆点", "圆环", "弹球", "竖条", "无限"] : variants, zh ? "正在加载，" : "Loading, ");
    expect(await loaders.evaluateAll((nodes) => nodes.map((node) => node.dataset.variant))).toEqual(variants.map((v) => v.toLowerCase()));
    await checkExampleMotion(root, ["bounce", "bounce", "bounce", "bounce", "pulse", "pulse", "pulse", "pulse", "spin", "spin"]);
  }
  await expect(root.locator(":scope > [lang]")).toHaveAttribute("lang", lang);
  expect(await root.evaluate(previewTextOverflow), module).toEqual([]);

  async function checkCaptions(indicators, labels, prefix = "") {
    await expect(indicators).toHaveCount(labels.length);
    for (const [i, label] of labels.entries()) {
      await expect(indicators.nth(i)).toHaveAccessibleName(prefix + label);
      const caption = root.getByText(label, { exact: true });
      await expect(caption).toBeVisible();
      await expect(caption).toHaveAttribute("aria-hidden", "true");
    }
  }
}

async function checkExampleMotion(root, names) {
  const animations = () => root.evaluate((el) => el.getAnimations({ subtree: true })
    .filter((a) => a instanceof CSSAnimation && a.playState === "running").map((a) => a.animationName).sort());
  const page = root.page();
  const previous = await root.getAttribute("data-dxui-motion");
  const setMotion = (value) => root.evaluate((el, setting) => {
    if (setting === null) el.removeAttribute("data-dxui-motion");
    else el.setAttribute("data-dxui-motion", setting);
  }, value);
  try {
    await page.emulateMedia({ reducedMotion: "no-preference" });
    await expect.poll(animations).toEqual(names);
    const labels = () => Promise.all([root.innerText(), root.ariaSnapshot()]);
    const moving = await labels();
    await setMotion("off");
    await expect.poll(animations).toEqual([]);
    expect(await labels()).toEqual(moving);
    await setMotion(previous);
    await expect.poll(animations).toEqual(names);
    await page.emulateMedia({ reducedMotion: "reduce" });
    await expect.poll(animations).toEqual([]);
    expect(await labels()).toEqual(moving);
    await page.emulateMedia({ reducedMotion: "no-preference" });
    await expect.poll(animations).toEqual(names);
  } finally {
    await setMotion(previous);
    await page.emulateMedia({ reducedMotion: null });
  }
}

export async function checkDiffLimits(slider) {
  const page = slider.page();
  const frame = slider.locator("..");
  const divider = frame.locator("input + div");
  const grip = frame.locator("input + div + div");
  await expect(slider).toHaveAttribute("dir", "ltr");
  for (const [key, position] of [["Home", 0], ["End", 100]]) {
    await slider.press(key);
    await expect(slider).toHaveValue(String(position));
    await expect(frame).toHaveCSS("--diff-position", position + "%");
    await expect(slider).toBeFocused();
    // The divider follows the crop exactly. Only the grip moves inward.
    const track = await slider.boundingBox();
    const line = await divider.boundingBox();
    const knob = await grip.boundingBox();
    expect(Math.abs(line.x + line.width / 2 - track.x - track.width * position / 100)).toBeLessThan(1);
    const inset = position === 0 ? knob.x - track.x : track.x + track.width - knob.x - knob.width;
    expect(inset).toBeCloseTo(2, 1);
    // Pressing the inset grip must not count as a click on the track.
    await slider.evaluate((el) => el.scrollIntoView({ block: "center", behavior: "instant" }));
    const handle = await grip.boundingBox();
    const y = handle.y + handle.height / 2;
    await page.mouse.move(handle.x + handle.width / 2, y);
    await page.mouse.down();
    try {
      expect(await slider.inputValue()).toBe(String(position));
      await page.mouse.move(track.x + track.width / 2, y, { steps: 4 });
    } finally {
      await page.mouse.up();
    }
    await expect(slider).toHaveValue("50");
    await slider.press(key);
    await expect(frame).toHaveCSS("--diff-position", position + "%");
  }
  if (page.context().browser()?.browserType().name() === "chromium") {
    try {
      await page.emulateMedia({ forcedColors: "active" });
      await expect(grip).toHaveCSS("outline-style", "solid");
      await expect(divider).toHaveCSS("background-color", await grip.evaluate((el) => getComputedStyle(el).color));
    } finally {
      await page.emulateMedia({ forcedColors: null });
    }
  }
}

export async function checkAspectRatioExample(root, lang, layout = "stacked") {
  const zh = lang === "zh";
  const images = root.getByRole("img");
  const captions = root.locator("figure > figcaption");
  await expect(images).toHaveCount(2);
  await expect(images.first()).toHaveAccessibleName(zh ? "条纹灯塔旁升起的太阳" : "Sun rising beside a striped lighthouse");
  await expect(images.last()).toHaveAccessibleName(zh ? "岩石岬角上的条纹灯塔" : "Striped lighthouse on a rocky cape");
  await expect(captions).toHaveText(zh ? ["16:9 全景", "1:1 居中裁切"] : ["16:9 Full view", "1:1 Center crop"]);
  const [wide, square] = await images.evaluateAll((nodes) => Promise.all(nodes.map(async (img) => {
    await img.decode();
    const style = getComputedStyle(img);
    const box = img.getBoundingClientRect();
    const caption = img.closest("figure").querySelector("figcaption");
    return {
      src: img.currentSrc, ratio: img.naturalWidth / img.naturalHeight,
      fit: style.objectFit, position: style.objectPosition, width: box.width, height: box.height,
      captionBelow: caption.getBoundingClientRect().top >= box.bottom && caption.scrollWidth <= caption.clientWidth,
    };
  })));
  expect(wide.src).toBe(square.src);
  expect(wide.ratio).toBeCloseTo(16 / 9);
  for (const [image, ratio] of [[wide, 16 / 9], [square, 1]]) {
    expect(image.fit).toBe("cover");
    expect(image.position).toBe("50% 50%");
    expect(image.captionBelow).toBe(true);
    expect(image.width).toBeGreaterThan(0);
    expect(Math.abs(image.height - image.width / ratio)).toBeLessThan(1);
  }
  if (layout === "stacked") {
    const width = await root.evaluate((el) => el.clientWidth);
    expect(wide.width).toBe(width);
    expect(square.width).toBe(width);
  } else {
    expect(Math.abs(wide.height - square.height)).toBeLessThan(1);
  }
}

export async function checkDirectionExample(root, lang) {
  const zh = lang === "zh";
  const buttons = root.getByRole("button");
  const list = root.getByRole("tablist");
  const tabs = list.getByRole("tab");
  const panel = root.getByRole("tabpanel");
  const stops = zh ? ["港口", "集市", "灯塔"] : ["Harbor", "Market", "Beacon"];
  await expect(list).toHaveAccessibleName(zh ? "行程站点" : "Itinerary stops");
  await expect(buttons).toHaveText(zh ? ["从左到右", "从右到左"] : ["Left to right", "Right to left"]);
  await expect(tabs).toHaveText(["1", "2", "3"]);
  for (const item of await root.locator("button").all()) {
    expect((await item.evaluate(hitGrid)).misses).toEqual([]);
  }
  for (const rtl of [true, false, true]) {
    const button = buttons.nth(rtl ? 1 : 0);
    const selected = list.getByRole("tab", { selected: true });
    const current = await selected.innerText();
    await button.press(rtl ? "Enter" : "Space");
    await expect(button).toHaveAttribute("aria-pressed", "true");
    await expect(root.getByRole("button", { pressed: true })).toHaveCount(1);
    await expect(selected).toHaveText(current);
    await expect(list).toHaveCSS("direction", rtl ? "rtl" : "ltr");
    await expect(root.locator("kbd")).toHaveText(rtl ? "←" : "→");
    const [first, middle, last] = await tabs.evaluateAll((items) => items.map((item) => item.getBoundingClientRect().x));
    expect(rtl ? first > middle && middle > last : first < middle && middle < last).toBe(true);
    await selected.focus();
    const next = rtl ? "ArrowLeft" : "ArrowRight";
    const prev = rtl ? "ArrowRight" : "ArrowLeft";
    for (const [key, i] of [["Home", 0], [next, 1], [prev, 0], [prev, 2], [next, 0], ["End", 2], [prev, 1]]) {
      await root.page().keyboard.press(key);
      await expect(tabs.nth(i)).toBeFocused();
      await expect(selected).toHaveText(String(i + 1));
      await expect(panel).toContainText(stops[i]);
      await expect(panel).toHaveAttribute("id", await selected.getAttribute("aria-controls"));
    }
  }
  const page = root.page();
  if (page.context().browser()?.browserType().name() === "chromium") {
    try {
      await page.emulateMedia({ forcedColors: "active" });
      await expect(tabs.nth(1)).toHaveCSS("outline-style", "solid");
      await page.keyboard.press("Tab");
      await expect(panel).toBeFocused();
      await expect(panel).toHaveCSS("outline-style", "solid");
      await expect(tabs.nth(1)).toHaveCSS("text-decoration-line", "underline");
    } finally {
      await page.emulateMedia({ forcedColors: null });
    }
  }
}

export async function checkStackExample(root, lang) {
  const zh = lang === "zh";
  const buttons = root.getByRole("button");
  const decks = root.locator("figure > .inline-grid");
  await expect(buttons).toHaveText(zh ? ["从左到右", "从右到左"] : ["Left to right", "Right to left"]);
  await expect(root.locator("figcaption")).toHaveText(zh ? ["上方", "下方", "行首", "行尾"] : ["Top", "Bottom", "Start", "End"]);
  await expect(decks).toHaveCount(4);
  await expect(decks.locator(':scope > [aria-hidden="true"]')).toHaveCount(8);
  const step = await root.evaluate(() => parseFloat(getComputedStyle(document.documentElement).fontSize) / 2);
  for (const rtl of [false, true, false]) {
    const button = buttons.nth(rtl ? 1 : 0);
    await button.press(rtl ? "Enter" : "Space");
    await expect(button).toHaveAttribute("aria-pressed", "true");
    await expect(root.getByRole("button", { pressed: true })).toHaveCount(1);
    await expect(decks.first()).toHaveCSS("direction", rtl ? "rtl" : "ltr");
    const edges = rtl ? ["top", "bottom", "right", "left"] : ["top", "bottom", "left", "right"];
    await expect.poll(() => decks.evaluateAll((nodes, edges) => nodes.map((deck, i) => {
      const edge = edges[i];
      const sign = edge === "top" || edge === "left" ? -1 : 1;
      const front = deck.firstElementChild.getBoundingClientRect()[edge];
      return [...deck.children].slice(1).map((layer) => Math.round((layer.getBoundingClientRect()[edge] - front) * sign));
    }), edges)).toEqual(edges.map(() => [step, step * 2]));
  }
}

export async function checkHoverGalleryExample(root, lang) {
  const page = root.page();
  const figure = root.getByRole("figure");
  const caption = figure.locator("figcaption");
  const gallery = figure.locator("[data-active-index]");
  const zones = gallery.getByRole("button");
  const names = lang === "zh"
    ? ["相机正面和镜头", "相机顶部和快门按钮", "相机背面和取景屏"]
    : ["Camera front and lens", "Camera top and shutter button", "Camera back and display"];
  await expect(figure).toHaveAttribute("lang", lang);
  await expect(caption).toContainText(lang === "zh" ? "轻触" : "Tap");
  await expect(zones).toHaveCount(3);
  for (const [i, zone] of (await zones.all()).entries()) {
    await expect(zone).toHaveAccessibleName(`${names[i]} (${i + 1}/3)`);
    expect((await zone.evaluate(hitGrid)).misses).toEqual([]);
  }
  const checkFrame = async (i) => {
    await expect(gallery).toHaveAttribute("data-active-index", String(i));
    await expect(gallery.getByRole("button", { pressed: true })).toHaveCount(1);
    await expect(zones.nth(i)).toHaveAttribute("aria-pressed", "true");
    const image = gallery.getByRole("img");
    await expect(image).toHaveCount(1);
    await expect(image).toHaveAccessibleName(names[i]);
    await expect(image).toHaveCSS("opacity", "1");
    await expect.poll(() => image.evaluate((el) => el.naturalWidth)).toBeGreaterThan(0);
    await expect(gallery.locator('img[aria-hidden="true"]').first()).toHaveCSS("opacity", "0");
  };

  // In a standalone app the first zone can extend to the viewport corner.
  await caption.hover();
  await zones.first().press("Shift");
  await checkFrame(0);
  await page.keyboard.press(page.context().browser().browserType().name() === "webkit" ? "Alt+Tab" : "Tab");
  await expect(zones.nth(1)).toBeFocused();
  await expect(zones.nth(1)).toHaveCSS("outline-style", "solid");
  await checkFrame(1);
  await zones.last().hover();
  await checkFrame(2);
  await caption.hover();
  await expect(zones.nth(1)).toBeFocused();
  await checkFrame(1);
  await zones.last().click();
  await caption.hover();
  await checkFrame(2);
}

export async function checkLinkExample(root, lang) {
  const zh = lang === "zh";
  const nav = root.getByRole("navigation", { name: zh ? "组件指南" : "Component guides" });
  await expect(nav).toHaveAttribute("lang", lang);
  const links = nav.getByRole("link");
  const destinations = [
    ["button", "Button examples", "按钮示例"],
    ["card", "Card layouts", "卡片布局"],
    ["badge", "Badge styles", "徽标样式"],
    ["avatar", "Avatars", "用户头像"],
    ["field", "Form fields", "表单字段"],
    ["status", "Status indicators", "状态指示器"],
    ["toast", "Toast messages", "轻提示"],
    ["alert", "Error alerts", "错误警报"],
  ];
  await expect(links).toHaveCount(destinations.length + 1);
  for (const [index, [slug, en, cn]] of destinations.entries()) {
    const link = links.nth(index);
    await expect(link).toHaveAccessibleName(zh ? cn : en);
    await expect(link).toHaveAttribute("href", `https://dxui.dev/components/${slug}?lang=${lang}`);
    expect(await link.getAttribute("target")).toBeNull();
  }
  const external = links.last();
  await expect(external).toHaveAccessibleName(zh ? "DioxusPress（新标签页）" : "DioxusPress (new tab)");
  await expect(external).toHaveAttribute("href", "https://dioxuspress.dev");
  await expect(external).toHaveAttribute("target", "_blank");
  await expect(external).toHaveAttribute("rel", "noopener noreferrer");

  const page = root.page();
  const tab = page.context().browser().browserType().name() === "webkit" ? "Alt+Tab" : "Tab";
  await page.mouse.move(1, 1);
  await expect(links.nth(2)).toHaveCSS("text-decoration-line", "none");
  await links.first().press("Shift");
  for (const [index, link] of (await links.all()).entries()) {
    if (index) await page.keyboard.press(tab);
    await expect(link).toBeFocused();
    await expect(link).toHaveCSS("outline-style", "solid");
    await expect(link).toHaveCSS("text-decoration-line", index === 5 ? "none" : "underline");
    expect((await link.evaluate(hitGrid)).misses).toEqual([]);
  }
  expect(await nav.evaluate((el) => el.scrollWidth - el.clientWidth)).toBeLessThanOrEqual(1);
}

export async function checkMessageScrollerExample(root, lang) {
  const zh = lang === "zh";
  const frame = root.locator("[data-intent]");
  const viewport = frame.getByRole("region", { name: zh ? "聊天记录" : "Chat history" });
  const receive = root.getByRole("button", { name: zh ? "接收消息" : "Receive a message" });
  const jump = frame.getByRole("button", { name: zh ? "跳到最新消息" : "Jump to latest" });
  const marker = frame.getByRole("status");
  const rows = viewport.getByRole("listitem");
  const message = (n) => zh ? `消息 ${n}` : `Message ${n}`;
  const atBottom = async () => {
    await expect(frame).toHaveAttribute("data-following", "true");
    await expect(frame).toHaveAttribute("data-unread", "false");
    await expect(jump).toBeHidden();
    await expect.poll(() => viewport.evaluate((el) =>
      Math.abs(el.scrollHeight - el.clientHeight - el.scrollTop))).toBeLessThanOrEqual(1);
    const box = await viewport.boundingBox();
    const last = await rows.last().boundingBox();
    expect(last.y).toBeGreaterThanOrEqual(box.y - 1);
    expect(last.y + last.height).toBeLessThanOrEqual(box.y + box.height + 1);
  };

  await expect(frame).toHaveAttribute("data-intent", "hold");
  await expect(rows.first()).toHaveText(message(1));
  const count = await rows.count();
  await viewport.evaluate((el) => { el.scrollTop = 48; });
  for (const key of ["Enter", "Space"]) await receive.press(key);
  await expect(rows.last()).toHaveText(message(count + 2));
  await expect(receive).toBeFocused();
  expect(await viewport.evaluate((el) => el.scrollTop)).toBe(48);
  await expect(frame).toHaveAttribute("data-unread", "true");
  await expect(marker).toHaveText(zh ? "2 条未读" : "2 unread");
  const page = root.page();
  const tab = page.context().browser().browserType().name() === "webkit" ? "Alt+Tab" : "Tab";
  await page.keyboard.press(tab);
  await expect(viewport).toBeFocused();
  await page.keyboard.press(tab);
  await expect(jump).toBeFocused();
  await expect(jump).toHaveCSS("outline-style", "solid");
  expect(await root.evaluate(buttonLabelOverflow)).toEqual([]);
  const a = await marker.boundingBox();
  const b = await jump.boundingBox();
  expect(a.y + a.height <= b.y || a.x + a.width <= b.x || b.x + b.width <= a.x).toBe(true);
  await jump.press("Enter");
  await atBottom();
  await expect(rows.last()).toBeInViewport({ ratio: 0.99 });
  await expect(viewport).toBeFocused();
  await expect(viewport).toHaveCSS("outline-style", "solid");

  await receive.press("Enter");
  await expect(rows.last()).toHaveText(message(count + 3));
  await atBottom();
  await expect(receive).toBeFocused();
  await viewport.evaluate((el) => { el.scrollTop = 0; });
  await expect(frame).toHaveAttribute("data-intent", "hold");
  await receive.press("Enter");
  await expect(jump).toBeVisible();
  await viewport.evaluate((el) => { el.scrollTop = el.scrollHeight; });
  await atBottom();
  await expect(receive).toBeFocused();
}

export async function checkCodeTabsExample(root, lang) {
  const zh = lang === "zh";
  const list = root.getByRole("tablist");
  await expect(list).toHaveAccessibleName(zh ? "标记语言语法对比" : "Compare markup syntax");
  expect(await list.evaluate((el) => el.scrollWidth - el.clientWidth)).toBeLessThanOrEqual(1);
  expect(await list.evaluate(buttonLabelOverflow)).toEqual([]);
  const heading = zh ? "发布清单" : "Release checklist";
  const rtl = await list.evaluate((el) => getComputedStyle(el).direction === "rtl");
  for (const [key, name, title] of [
    ["End", "Typst", "= " + heading],
    ["Home", "Markdown", "# " + heading],
    [rtl ? "ArrowLeft" : "ArrowRight", "LaTeX", "\\section{" + heading + "}"],
  ]) {
    const tab = list.getByRole("tab", { name, exact: true });
    await list.getByRole("tab", { selected: true }).press(key);
    await expect(tab).toBeFocused();
    await expect(tab).toHaveAttribute("aria-selected", "true");
    const panel = root.getByRole("tabpanel", { name, exact: true });
    await expect(panel).toHaveAttribute("id", await tab.getAttribute("aria-controls"));
    await expect(panel.locator("pre code")).toContainText(title);
    await expect(panel.locator("pre code")).toContainText(zh ? "检查构建结果" : "Check the build");
    await expect(panel).toHaveCSS("overflow-x", "auto");
    // A left-to-right pre inside a right-to-left scroller can lose the end of each line.
    const clipped = await panel.evaluate((el) => {
      const range = new Range();
      range.selectNodeContents(el.querySelector("code"));
      el.scrollLeft = el.scrollWidth;
      const overflow = range.getBoundingClientRect().right - el.getBoundingClientRect().right;
      el.scrollLeft = 0;
      return overflow;
    });
    expect(clipped).toBeLessThanOrEqual(1);
  }
}

export async function checkDiffExample(root, lang) {
  const zh = lang === "zh";
  const slider = root.getByRole("slider");
  await expect(slider).toHaveAccessibleName(zh ? "对比灯塔线稿和彩稿" : "Compare the lighthouse sketch and color illustration");
  await expect(root.locator("figure")).toHaveAttribute("lang", lang);
  await checkDiffLimits(slider);
  const caption = root.locator("figcaption");
  const labels = (value) => zh ? ["线稿", value, "彩稿"] : ["Sketch", value, "Color"];
  await expect(caption.locator("span")).toHaveText(labels("100%"));
  await expect(caption).toHaveCSS("direction", "ltr");
  const frame = await slider.boundingBox();
  expect((await caption.boundingBox()).y).toBeGreaterThanOrEqual(frame.y + frame.height);
  expect(await caption.evaluate(previewTextOverflow)).toEqual([]);
  // The widest readout needs a visible gap or its own row at double text size.
  const [left, value, right] = await caption.locator("span").evaluateAll((items) => items.map((item) => {
    const range = new Range();
    range.selectNodeContents(item);
    return range.getBoundingClientRect().toJSON();
  }));
  if (value.top < left.bottom) {
    expect(Math.min(value.left - left.right, right.left - value.right)).toBeGreaterThanOrEqual(4);
  }
  await slider.press("ArrowLeft");
  await expect(slider).toHaveValue("99");
  await expect(caption.locator("span")).toHaveText(labels("99%"));
}

export async function checkResizableExample(root, lang) {
  const zh = lang === "zh";
  const handle = root.getByRole("separator");
  const panels = root.locator("[data-collapsed]");
  await expect(panels).toHaveText(zh ? ["文件", "编辑器"] : ["Files", "Editor"]);
  await expect(handle).toHaveAccessibleName(zh ? "调整文件面板宽度" : "Resize the files panel");
  await expect(handle).toHaveAttribute("aria-controls", await panels.first().getAttribute("id"));
  for (const [key, value] of [["Home", "20"], ["End", "80"], ["ArrowLeft", "70"]]) {
    await handle.press(key);
    await expect(handle).toHaveAttribute("aria-valuenow", value);
    await expect(handle).toHaveAttribute("aria-valuetext", value + "%");
    await expect(handle).toBeFocused();
    // The hit strip extends past the line. Measure text inside each panel.
    const clipped = await panels.evaluateAll((panels) => panels.filter((panel) => {
      const box = panel.getBoundingClientRect();
      const range = new Range();
      range.selectNodeContents(panel.firstElementChild);
      const text = range.getBoundingClientRect();
      return text.left < box.left - 1 || text.right > box.right + 1 ||
        text.top < box.top - 1 || text.bottom > box.bottom + 1;
    }).map((panel) => panel.textContent));
    expect(clipped, key).toEqual([]);
  }
  await expect(root.locator(":scope > [lang]")).toHaveAttribute("lang", lang);
  expect(await handle.evaluate((el) => getComputedStyle(el, "::after").width)).toBe("44px");
  const page = root.page();
  if (page.context().browser()?.browserType().name() === "chromium") {
    try {
      await page.emulateMedia({ forcedColors: "active" });
      await expect(handle).toHaveCSS("outline-style", "solid");
    } finally {
      await page.emulateMedia({ forcedColors: null });
    }
  }
}

export async function checkFilterExample(root, lang) {
  const zh = lang === "zh";
  const group = root.getByRole("radiogroup");
  const clear = group.getByRole("button");
  const radio = (name) => group.getByRole("radio", { name, exact: true });
  const status = root.getByRole("status");
  const selected = async (name) => {
    await expect(group.getByRole("radio", { checked: true })).toHaveText(name);
    await expect(radio(name)).toBeFocused();
    await expect(status).toHaveText(zh ? `已选 ${name}` : `Selected ${name}`);
  };
  expect(await root.evaluate(previewTextOverflow)).toEqual([]);
  expect(await root.evaluate(buttonLabelOverflow)).toEqual([]);
  await expect(root.locator(":scope > [lang]")).toHaveAttribute("lang", lang);
  await expect(group).toHaveAccessibleName(zh ? "按主题筛选" : "Filter by topic");
  await expect(clear).toHaveAccessibleName(zh ? "清空筛选" : "Clear filter");
  const shortTargets = await group.locator("button").evaluateAll((buttons) => buttons
    .filter((b) => b.offsetWidth < 44 || b.offsetHeight < 44).map((b) => b.textContent));
  expect(shortTargets).toEqual([]);
  await clear.press("Enter");
  await expect(clear).toHaveCount(0);
  await expect(radio("Rust")).toBeFocused();
  await expect(group.getByRole("radio", { checked: true })).toHaveCount(0);
  await expect(status).toHaveText(zh ? "全部主题" : "All topics");
  expect(await root.evaluate(previewTextOverflow)).toEqual([]);
  await root.page().keyboard.press("Space");
  await selected("Rust");
  for (const [key, name] of [["End", "Tailwind"], ["ArrowDown", "Rust"], ["ArrowRight", "WASM"], ["ArrowDown", "SSR"]]) {
    await root.page().keyboard.press(key);
    await selected(name);
  }
  const page = root.page();
  if (page.context().browser()?.browserType().name() === "chromium") {
    try {
      await page.emulateMedia({ forcedColors: "active" });
      await clear.focus();
      await expect(clear).toHaveCSS("outline-style", "solid");
      await expect(radio("SSR")).toHaveCSS("text-decoration-line", "underline");
      await expect(radio("WASM")).toHaveCSS("text-decoration-line", "none");
    } finally {
      await page.emulateMedia({ forcedColors: null });
    }
  }
}

export async function checkFabExample(root, lang) {
  const zh = lang === "zh";
  const trigger = root.getByRole("button", { name: zh ? "新建" : "Create", exact: true });
  const actions = root.getByRole("group").getByRole("button");
  const status = root.getByRole("status");
  const labels = zh ? ["照片", "笔记", "日程"] : ["Photo", "Note", "Event"];
  const results = zh ? ["已创建照片", "已创建笔记", "已创建日程"] : ["Photo created", "Note created", "Event created"];
  const page = root.page();
  const webkit = page.context().browser()?.browserType().name() === "webkit";
  const tab = webkit && process.platform === "darwin" ? "Alt+Tab" : "Tab";
  await trigger.press("Enter");
  await expect(actions).toHaveText(labels);
  expect(await root.evaluate(previewTextOverflow)).toEqual([]);
  expect(await root.evaluate(buttonLabelOverflow)).toEqual([]);
  await expect(root.locator(":scope > [lang]")).toHaveAttribute("lang", lang);
  await expect(trigger.locator("svg")).toHaveAttribute("aria-hidden", "true");
  const previous = await status.innerText();
  for (const [i, label] of labels.entries()) {
    await page.keyboard.press(tab);
    await expect(actions.nth(i)).toBeFocused();
    await expect(actions.nth(i)).toHaveAccessibleName(label);
  }
  await page.keyboard.press("Escape");
  await expect(trigger).toBeFocused();
  await expect(status).toHaveText(previous);
  for (const [i, result] of results.entries()) {
    await trigger.press("Space");
    await actions.nth(i).press(i === 1 ? "Space" : "Enter");
    await expect(trigger).toHaveAttribute("aria-expanded", "false");
    await expect(actions).toHaveCount(0);
    await expect(trigger).toBeFocused();
    await expect(status).toHaveText(result);
    expect(await root.evaluate(previewTextOverflow)).toEqual([]);
  }
}

export async function checkSliderExample(root, module, lang) {
  const zh = lang === "zh";
  const sliders = root.getByRole("slider");
  const value = (slider, n) => expect(slider).toHaveAttribute("aria-valuenow", String(n));
  // The thumb straddles the track endpoint. Check the containing example.
  const fits = async () => {
    const frame = root.locator(":scope > [lang]");
    await expect(frame).toHaveAttribute("lang", lang);
    expect(await frame.evaluate((el) => {
      const original = el.getAttribute("dir");
      const widths = ["ltr", "rtl"].map((dir) => {
        el.dir = dir;
        return el.scrollWidth - el.clientWidth;
      });
      if (original === null) el.removeAttribute("dir");
      else el.dir = original;
      return widths;
    })).toEqual([0, 0]);
  };
  if (module === "slider_basic") {
    const [volume, locked, balance] = await sliders.all();
    await expect(volume).toHaveAccessibleName(zh ? "音量" : "Volume");
    await expect(locked).toHaveAccessibleName(zh ? "已锁定" : "Locked");
    await expect(locked).toBeDisabled();
    await expect(locked).toHaveCSS("opacity", "0.5");
    await expect(balance).toHaveAccessibleName(zh ? "平衡" : "Balance");
    await expect(balance).toHaveAttribute("aria-orientation", "vertical");
    await locked.press("End");
    await value(locked, 30);
    for (const [slider, key, step] of [[volume, "ArrowRight", 5], [balance, "ArrowUp", 10]]) {
      await slider.press("Home");
      await value(slider, 0);
      await fits();
      await slider.press(key);
      await value(slider, step);
      await expect(slider).toHaveAttribute("aria-valuetext", step + "%");
      await expect(root.getByText(step + "%", { exact: true })).toBeVisible();
      await slider.press("End");
      await value(slider, 100);
      await fits();
    }
    await expect(volume).toHaveAccessibleName(zh ? "音量" : "Volume");
    return;
  }

  const track = root.getByRole("group");
  const [low, high] = await sliders.all();
  await expect(track).toHaveAccessibleName(zh ? "价格" : "Price");
  await expect(low).toHaveAccessibleName(zh ? "最低价（美元）" : "Minimum price (USD)");
  await expect(high).toHaveAccessibleName(zh ? "最高价（美元）" : "Maximum price (USD)");
  const prices = async (min, max) => {
    await value(low, min);
    await value(high, max);
    await expect(low).toHaveAttribute("aria-valuemax", String(max - 10));
    await expect(high).toHaveAttribute("aria-valuemin", String(min + 10));
    await expect(root).toContainText("$" + min + " – $" + max);
    await fits();
  };
  await low.press("Home");
  await high.press("Home");
  await prices(0, 10);
  await high.press("End");
  await low.press("End");
  await prices(190, 200);
  // The enlarged targets overlap. Drag from the lower thumb's center.
  await low.hover();
  const box = await track.boundingBox();
  const mouse = root.page().mouse;
  await mouse.down();
  await mouse.move(box.x + box.width * 0.2, box.y + box.height / 2, { steps: 4 });
  await mouse.up();
  await expect(low).toBeFocused();
  await prices(40, 200);
}

async function checkFocusedAction(action) {
  const page = action.page();
  await expect(action).toBeFocused();
  await expect(action).not.toHaveCSS("box-shadow", "none");
  if (page.context().browser().browserType().name() === "chromium") {
    await page.emulateMedia({ forcedColors: "active" });
    try {
      await expect(action).toHaveCSS("outline-style", "solid");
      await expect(action).toHaveCSS("outline-width", "2px");
    } finally {
      await page.emulateMedia({ forcedColors: "none" });
    }
  }
  await expect.poll(async () => (await action.evaluate(hitGrid, false)).misses).toEqual([]);
}

export async function checkToastExample(root, module, lang) {
  const page = root.page();
  const engine = page.context().browser().browserType().name();
  const tab = process.platform === "darwin" && engine === "webkit" ? "Alt+Tab" : "Tab";
  const zh = lang === "zh";
  const undo = module === "toast_undo";
  const button = (name) => root.getByRole("button", { name, exact: true });
  const region = root.getByRole("region");
  const toast = region.getByRole("status");
  const close = button(zh ? "关闭通知" : "Close notification");
  const labels = zh ? ["成功", "提示", "警告", "错误"] : ["Success", "Info", "Warning", "Error"];
  const titles = zh ? ["构建成功", "有新版本", "配额即将用尽", "同步失败"]
    : ["Build passed", "Update ready", "Quota low", "Sync failed"];
  await expect(region).toHaveAccessibleName(undo
    ? (zh ? "归档通知" : "Archive notifications")
    : (zh ? "系统通知" : "System notifications"));
  for (const trigger of await root.getByRole("button").all()) {
    await expect(trigger).toHaveAttribute("type", "button");
    expect((await trigger.evaluate(hitGrid)).misses).toEqual([]);
  }
  if (!undo) {
    const placements = root.locator("button[aria-pressed]");
    await expect(placements).toHaveText(zh ? ["右下角", "右上角", "顶部居中"] : ["Bottom right", "Top right", "Top center"]);
    for (const [i, position] of ["bottom-right", "top-right", "top-center"].entries()) {
      await placements.nth(i).press("Space");
      await expect(placements.nth(i)).toHaveAttribute("aria-pressed", "true");
      await expect(root.locator('[aria-pressed="true"]')).toHaveCount(1);
      await expect(region).toHaveAttribute("data-placement", position);
    }
  }
  const archive = button(zh ? "归档消息" : "Archive message");
  for (let i = 0; i < (undo ? 2 : labels.length); i++) {
    const trigger = undo ? archive : button(labels[i]);
    await trigger.press("Enter");
    await expect(toast).toHaveAttribute("data-variant", undo ? "default" : ["success", "info", "warning", "error"][i]);
    await expect(toast).toHaveAttribute("aria-live", i < 2 ? "polite" : "assertive");
    await expect(toast).toContainText(undo ? (zh ? "消息已归档" : "Message archived") : titles[i]);
    await expect(trigger).toBeFocused();
    await expect(toast).toBeInViewport({ ratio: 0.99 });
    expect(await toast.evaluate(previewTextOverflow)).toEqual([]);
    expect(await root.evaluate(buttonLabelOverflow)).toEqual([]);
    const action = undo && i === 0 ? button(zh ? "撤销" : "Undo") : close;
    // Reach the action from its opener, including the intervening placement controls.
    const steps = undo ? i + 1 : labels.length - i + 3;
    for (let step = 0; step < steps; step++) await page.keyboard.press(tab);
    await checkFocusedAction(action);
    await page.keyboard.press("Space");
    await expect(toast).toBeHidden();
    await expect(trigger).toBeFocused();
    if (undo) await expect(root.locator("p")).toContainText((zh ? ["已撤销归档", "手动关闭"] : ["Archive undone", "Closed manually"])[i]);
  }
}

export async function checkBadgeLabels(root, module, lang) {
  const zh = lang === "zh";
  const labels = module === "badge_status"
    ? (zh ? ["已付款", "待处理", "新增"] : ["Paid", "Pending", "New"])
    : [
      ...(zh ? ["默认", "次要", "危险", "描边", "主色浅底", "成功浅底", "警告描边", "提示虚线"]
        : ["Default", "Secondary", "Destructive", "Outline", "Soft primary", "Soft success", "Outline warning", "Dash info"]),
      "XS", "SM", "MD", "LG",
    ];
  await expect(root.locator("span")).toHaveText(labels);
  expect(await root.evaluate(previewTextOverflow), module).toEqual([]);
}

export async function checkBadgeComposition(root, lang) {
  const zh = lang === "zh";
  const inbox = root.getByRole("button", { name: zh ? /^收件箱/ : /^Inbox/ });
  const count = inbox.getByText("9+", { exact: true });
  const reset = root.getByRole("button", { name: zh ? "重置标签" : "Reset tags" });
  const tags = ["Rust", "Dioxus 0.7", "Tailwind v4"].map((name) =>
    root.getByRole("button", { name: (zh ? "移除 " : "Remove ") + name, exact: true }));
  const focused = async (target) => {
    await expect(target).toBeFocused();
    // Measure before Playwright has a chance to reveal a hidden focus target.
    await expect.poll(async () => (await target.evaluate(hitGrid, false)).misses).toEqual([]);
  };
  for (const button of [...tags, inbox]) {
    expect((await button.evaluate(hitGrid)).misses).toEqual([]);
    await expect(button).toHaveAttribute("type", "button");
  }
  for (const label of zh ? ["运行正常", "性能下降"] : ["Operational", "Degraded"]) {
    await expect(root.getByText(label, { exact: true })).toBeVisible();
  }
  expect(await root.evaluate(previewTextOverflow), "Badge composition").toEqual([]);
  expect(await root.evaluate(buttonLabelOverflow)).toEqual([]);
  await expect(count).toBeVisible();
  await inbox.press("Enter");
  await expect(count).toHaveCount(0);
  await expect(inbox).toHaveAccessibleName(zh ? /^收件箱，全部已读/ : /^Inbox, all read/);
  await expect(inbox).toBeFocused();
  await inbox.press("Space");
  await expect(count).toBeVisible();
  await expect(inbox).toHaveAccessibleName(zh ? /9 条未读/ : /9 or more unread/);

  for (const [i, next] of [[1, tags[2]], [2, tags[0]], [0, reset]]) {
    await tags[i].press("Enter");
    await expect(tags[i]).toHaveCount(0);
    await focused(next);
    await expect(reset).toBeEnabled();
    expect(await root.evaluate(previewTextOverflow)).toEqual([]);
  }
  await expect(reset).toHaveAttribute("type", "button");
  await reset.press("Space");
  await focused(tags[0]);
  await expect(reset).toHaveCount(0);
  for (const tag of tags) await expect(tag).toBeVisible();
}

export async function checkIndicator(root, lang) {
  const zh = lang === "zh";
  const inbox = root.getByRole("button");
  const count = root.getByText("3", { exact: true });
  await expect(inbox).toHaveText(zh ? "收件箱" : "Inbox");
  await expect(inbox).toHaveAttribute("type", "button");
  await expect(count).toBeVisible();
  await expect(root.getByRole("img", { name: zh ? "在线" : "Online" })).toBeVisible();
  await expect(root.getByText(zh ? "上新" : "New", { exact: true })).toBeVisible();
  expect(await root.evaluate(previewTextOverflow), "Indicator labels").toEqual([]);
  expect((await inbox.evaluate(hitGrid)).misses).toEqual([]);
  const issues = await root.evaluate((frame) => {
    const row = frame.querySelector("button").parentElement.parentElement;
    const [mail, avatar, content] = row.children;
    const bounds = frame.getBoundingClientRect();
    const issues = [];
    const original = row.getAttribute("dir");
    for (const dir of ["ltr", "rtl"]) {
      row.dir = dir;
      if (row.scrollWidth > row.clientWidth) issues.push([dir, "row scrolls"]);
      for (const wrapper of [mail, avatar, content]) {
        const anchor = wrapper.firstElementChild;
        const box = anchor.getBoundingClientRect();
        const item = wrapper.lastElementChild.firstElementChild.getBoundingClientRect();
        const right = (wrapper !== content) === (dir === "ltr");
        const x = right ? box.right : box.left;
        const y = wrapper === avatar ? box.bottom : box.top;
        if (Math.abs(item.x + item.width / 2 - x) > 1 || Math.abs(item.y + item.height / 2 - y) > 1 ||
            item.left < bounds.left - 1 || item.right > bounds.right + 1 ||
            item.top < bounds.top - 1 || item.bottom > bounds.bottom + 1) issues.push([dir, anchor.innerText]);
        if (wrapper === mail && !anchor.contains(document.elementFromPoint(x + (right ? -4 : 4), y + 4))) {
          issues.push([dir, "count blocks Inbox"]);
        }
      }
    }
    if (original === null) row.removeAttribute("dir");
    else row.dir = original;
    return issues;
  });
  expect(issues, "Indicator corners").toEqual([]);
  await expect(count.locator("..")).toHaveAttribute("aria-hidden", "true");
  await inbox.press("Enter");
  await expect(count).toHaveCount(0);
  await expect(inbox).toHaveAccessibleName(zh ? /^收件箱，全部已读/ : /^Inbox, all read/);
  await expect(inbox).toBeFocused();
  await inbox.press("Space");
  await expect(count).toBeVisible();
  await expect(inbox).toHaveAccessibleName(zh ? /^收件箱，3 条未读/ : /^Inbox, 3 unread/);
}

export async function checkMarker(root, lang) {
  const rows = root.locator("[data-variant]");
  await expect(rows).toHaveText(lang === "zh"
    ? ["Ada 加入了会话", "Grace 已置顶", "今天"]
    : ["Ada joined the conversation", "Pinned by Grace", "Today"]);
  await expect(rows.locator('[aria-hidden="true"] svg')).toHaveCount(2);
  expect(await root.evaluate(previewTextOverflow), "Marker messages").toEqual([]);
  const separator = root.locator('[data-variant="separator"]');
  const rules = await separator.evaluate((row) => ["::before", "::after"].map((side) => {
    const style = getComputedStyle(row, side);
    return style.content !== "none" && parseFloat(style.width) > 0 && parseFloat(style.height) > 0;
  }));
  expect(rules).toEqual([true, true]);
}

export async function checkAttachmentGallery(root, lang) {
  const rows = root.locator("[data-orientation]");
  await expect(rows).toHaveCount(4);
  expect(await root.evaluate(previewTextOverflow), "Attachment gallery").toEqual([]);
  const names = ["CHANGELOG.md", "components.rs", "hero-preview.png", "theme-tokens.svg"];
  for (const [i, name] of names.entries()) {
    await expect(rows.nth(i).getByText(name, { exact: true })).toHaveCount(1);
  }
  await expect(rows.nth(1)).toContainText(lang === "zh" ? "已完成" : "Complete");
  for (const size of ["18 KB", "42 KB"]) {
    const value = root.getByText(size, { exact: true });
    expect(await value.evaluate((node) => {
      const range = new Range();
      range.selectNodeContents(node);
      return range.getClientRects().length;
    }), size).toBe(1);
  }
  await expect(rows.last()).toContainText(lang === "zh" ? "已验证" : "Verified");
}

export async function checkAttachmentStates(root, lang) {
  const zh = lang === "zh";
  const names = ["report.pdf", "photo.png", "notes.txt", "archive.zip"];
  const remove = names.map((file) => root.getByRole("button", {
    name: (zh ? "移除 " : "Remove ") + file, exact: true,
  }));
  const restore = root.getByRole("button", { name: zh ? "恢复文件" : "Restore files" });
  const rows = root.locator("[data-state]");
  const page = root.page();
  const webkit = page.context().browser().browserType().name() === "webkit";
  const tab = process.platform === "darwin" && webkit ? "Alt+Tab" : "Tab";
  expect(await root.evaluate(previewTextOverflow), "Attachment states").toEqual([]);
  expect(await root.evaluate(buttonLabelOverflow)).toEqual([]);
  await expect(rows).toContainText(names);
  await expect(rows).toContainText(zh
    ? ["已上传", "上传中", "扫描中", "上传失败"]
    : ["Uploaded", "Uploading", "Scanning", "Upload failed"]);
  await expect(rows.nth(1)).toContainText("60%");
  await expect(restore).toBeDisabled();
  for (const action of remove) {
    await expect(action).toHaveText(zh ? "移除" : "Remove");
    expect((await action.evaluate(hitGrid)).misses).toEqual([]);
  }
  for (const [i, next] of [[1, remove[2]], [3, remove[2]], [0, remove[2]], [2, restore]]) {
    await remove[i].press("Enter");
    await expect(remove[i]).toHaveCount(0);
    // Check the new focus before scrolling could reveal an obscured button.
    await checkFocusedAction(next);
    if (i === 1) {
      await page.keyboard.press(tab);
      await checkFocusedAction(remove[3]);
      await page.keyboard.press(tab);
      await checkFocusedAction(restore);
      await page.keyboard.press(`Shift+${tab}`);
      await checkFocusedAction(remove[3]);
    }
  }
  await expect(rows).toHaveCount(0);
  // With double text the header can cover the top edge while all nine points still pass.
  await expect.poll(() => restore.evaluate((el) => {
    const box = el.getBoundingClientRect();
    return el.contains(document.elementFromPoint(box.x + box.width / 2, box.top + 1));
  })).toBe(true);
  await restore.press("Space");
  await checkFocusedAction(remove[0]);
  await expect(rows).toContainText(names);
  await expect(restore).toBeDisabled();
}

export async function checkHero(root, module, lang) {
  const zh = lang === "zh";
  expect(await root.evaluate(navigationOverflow), module).toEqual([]);
  expect(await root.evaluate(previewTextOverflow), module).toEqual([]);
  for (const control of await root.locator("a, input, button").all()) {
    expect((await control.evaluate(hitGrid)).misses, module).toEqual([]);
  }
  if (module !== "hero_auth") {
    const showcase = module === "hero_showcase";
    const names = showcase
      ? (zh ? ["快速开始", "浏览组件"] : ["Get started", "Browse components"])
      : (zh ? ["开始构建", "主题指南"] : ["Start building", "Theme guide"]);
    const paths = [`/docs/getting-started?lang=${lang}`,
      showcase ? `/?lang=${lang}#catalog` : `/docs/theming?lang=${lang}`];
    for (const [i, name] of names.entries()) {
      const link = root.getByRole("link", { name, exact: true });
      await expect(link).toHaveAttribute("href", `https://dxui.dev${paths[i]}`);
    }
    return;
  }
  const email = root.getByLabel(zh ? "邮箱" : "Email", { exact: true });
  const password = root.getByLabel(zh ? "密码" : "Password", { exact: true });
  const submit = root.getByRole("button", { name: zh ? "继续" : "Continue" });
  const status = root.getByRole("status");
  await expect(password).toHaveAttribute("type", "password");
  await email.fill("invalid");
  await password.fill("example-only");
  await submit.press("Enter");
  await expect(status).toBeEmpty();
  await expect(email).toBeFocused();
  const address = "test.account.with.a.long.name@example.org";
  await email.fill(address);
  await password.clear();
  await submit.press("Enter");
  await expect(status).toBeEmpty();
  await expect(password).toBeFocused();
  await password.fill("example-only");
  await password.press("Enter");
  await expect(status).toContainText(address);
  await expect(status).not.toContainText("example-only");
  expect(await root.evaluate(previewTextOverflow), module).toEqual([]);
  await email.fill("second@example.org");
  await expect(status).toBeEmpty();
  await submit.click();
  await expect(status).toContainText("second@example.org");
}

export async function checkPhoneDock(root, lang) {
  const page = root.page();
  const items = root.getByRole("button");
  const labels = lang === "zh" ? ["首页", "搜索", "收件箱", "我的"] : ["Home", "Search", "Inbox", "Profile"];
  // Measure before focus or hit testing can scroll a clipped item into view.
  expect(await root.evaluate(navigationOverflow)).toEqual([]);
  expect(await root.evaluate(previewTextOverflow)).toEqual([]);
  await expect(root.getByRole("navigation")).toHaveAccessibleName(lang === "zh" ? "主导航" : "Main");
  await expect(items).toHaveText(labels);
  const webkit = page.context().browser()?.browserType().name() === "webkit";
  const tab = webkit && process.platform === "darwin" ? "Alt+Tab" : "Tab";
  const current = root.locator('[aria-current="page"]');
  // Match the phone frame so it cannot clip the outline at the bottom corners.
  const radius = await root.getByRole("navigation").evaluate((nav) => getComputedStyle(nav.parentElement).borderBottomRightRadius);
  // After a pointer language switch, WebKit needs a keyboard move for :focus-visible.
  await items.nth(1).focus();
  await page.keyboard.press("Shift+" + tab);
  for (const [i, item] of (await items.all()).entries()) {
    if (i) {
      await page.keyboard.press(tab);
      await expect(current).toHaveText(labels[i - 1]);
    }
    await expect(item).toBeFocused();
    await expect(item).toHaveAccessibleName(labels[i]);
    await expect(item).toHaveCSS("outline-style", "solid");
    await expect(item).toHaveCSS("outline-width", "2px");
    await expect(item).toHaveCSS("border-bottom-right-radius", radius);
    await expect.poll(async () => (await item.evaluate(hitGrid, false)).misses).toEqual([]);
    await page.keyboard.press(i === 2 ? "Space" : "Enter");
    await expect(current).toHaveText(labels[i]);
    await expect(root.getByRole("status")).toContainText(labels[i]);
    const bars = await items.evaluateAll((nodes) => nodes.map((el) => {
      const bar = getComputedStyle(el, "::after");
      return bar.opacity === "1" && parseFloat(bar.height) > 0 &&
        bar.backgroundColor !== "rgba(0, 0, 0, 0)" && bar.backgroundColor !== getComputedStyle(el.parentElement).backgroundColor;
    }));
    expect(bars).toEqual(labels.map((_, index) => index === i));
    expect(await item.evaluate((el) => {
      const style = getComputedStyle(el);
      const inset = -parseFloat(style.outlineOffset);
      return inset >= parseFloat(style.outlineWidth) && inset < parseFloat(getComputedStyle(el, "::after").top);
    }), "Leave a gap between the focus outline and the current page bar").toBe(true);
  }
  await page.keyboard.press("Shift+" + tab);
  await expect(items.nth(2)).toBeFocused();
  await expect(current).toHaveText(labels[3]);
}

export async function checkNarrowAction(root, module, lang) {
  const zh = lang === "zh";
  const button = (en, cn) => root.getByRole("button", { name: zh ? cn : en, exact: true });
  expect(await root.evaluate(buttonLabelOverflow), module).toEqual([]);
  if (module === "textarea_form") {
    await button("Preset 1", "示例 1").press("Enter");
    await button("Submit feedback", "提交反馈").press("Enter");
    await expect(root.getByRole("status")).toContainText(zh ? "已提交" : "Sent");
  } else if (module === "dialog_scrollable" || module === "drawer_actions") {
    const trigger = root.getByRole("button").first();
    await trigger.press("Enter");
    const panel = root.getByRole("dialog");
    await expect(panel).toBeInViewport({ ratio: 0.99 });
    expect(await panel.evaluate((el) => el.scrollWidth <= el.clientWidth + 1)).toBe(true);
    expect(await panel.evaluate(buttonLabelOverflow)).toEqual([]);
    // WebKit on macOS skips buttons on plain Tab, even in a native form.
    const page = root.page();
    const webkit = page.context().browser()?.browserType().name() === "webkit";
    const tab = webkit && process.platform === "darwin" ? "Alt+Tab" : "Tab";
    const stops = panel.locator('button, [tabindex="0"]');
    for (const [index, stop] of (await stops.all()).entries()) {
      if (index) await page.keyboard.press(tab);
      await expect(stop).toBeFocused();
      await expect(stop).toBeInViewport({ ratio: 0.99 });
    }
    await page.keyboard.press("Escape");
    await expect(trigger).toBeFocused();
  } else {
    const page = root.page();
    const webkit = page.context().browser().browserType().name() === "webkit";
    const tab = process.platform === "darwin" && webkit ? "Alt+Tab" : "Tab";
    const region = root.getByRole("region");
    const toast = region.getByRole("status");
    const dismiss = button("Dismiss", "关闭通知");
    const check = async (variant, target) => {
      await expect(toast).toHaveAttribute("data-variant", variant);
      await expect(toast).toHaveAttribute("aria-live", ["error", "warning"].includes(variant) ? "assertive" : "polite");
      await expect(target).toBeFocused();
      expect(await toast.evaluate((el) => el.scrollWidth <= el.clientWidth + 1)).toBe(true);
      expect(await toast.evaluate(buttonLabelOverflow)).toEqual([]);
    };
    const close = async (opener) => {
      await checkFocusedAction(dismiss);
      await page.keyboard.press("Space");
      await expect(toast).toHaveCount(0);
      await expect(opener).toBeFocused();
    };
    for (const trigger of await root.getByRole("button").all()) {
      await expect(trigger).toHaveAttribute("type", "button");
    }
    if (module === "sonner_async") {
      const start = button("Start deploy", "开始部署");
      const success = button("Mark succeeded", "标记成功");
      await start.press("Enter");
      await check("loading", success);
      await page.keyboard.press(tab);
      await expect(button("Simulate failure", "模拟失败")).toBeFocused();
      await page.keyboard.press("Enter");
      await check("error", start);
      await page.keyboard.press(tab);
      await checkFocusedAction(button("Retry", "重试"));
      await page.keyboard.press("Enter");
      await check("loading", success);
      await page.keyboard.press("Enter");
      await check("success", start);
      await page.keyboard.press(tab);
      await close(start);
    } else {
      await expect(region).toHaveCSS("pointer-events", "none");
      for (const [i, variant] of ["success", "info", "warning", "error"].entries()) {
        const trigger = button(["Success", "Info", "Warning", "Error"][i], ["成功", "提示", "警告", "错误"][i]);
        await trigger.press("Enter");
        await check(variant, trigger);
        // A fixed toast can cover the remaining Tab stops at double text size.
        for (let step = i; step < 4; step++) {
          const stop = root.getByRole("button").nth(step);
          await expect(stop).toBeFocused();
          await expect.poll(async () => (await stop.evaluate(hitGrid, false)).misses).toEqual([]);
          await page.keyboard.press(tab);
        }
        await close(trigger);
      }
    }
  }
}

// A fixed-height action can lose several lines while the page still fits.
export function emptyOverflow(root) {
  const problems = [];
  if (root.scrollWidth > root.clientWidth) problems.push("preview width");
  const frame = root.getBoundingClientRect();
  for (const node of root.querySelectorAll("h3, p, button, span")) {
    if (node.tagName === "SPAN" && getComputedStyle(node).display === "inline") continue;
    const box = node.getBoundingClientRect();
    const text = new Range();
    text.selectNodeContents(node);
    const lines = [...text.getClientRects()];
    if (!lines.length || lines.some((r) =>
      r.left < Math.max(frame.left, box.left) - 1 || r.right > Math.min(frame.right, box.right) + 1 ||
      r.top < box.top - 1 || r.bottom > box.bottom + 1)) problems.push(node.innerText);
  }
  return problems;
}

// An overflow-hidden wrapper can report a perfect fit while whole links
// are missing. Measure before focus has a chance to scroll the wrapper.
export function navigationOverflow(root) {
  const frame = root.getBoundingClientRect();
  const problems = [];
  for (const node of root.querySelectorAll("header, footer, a, input, button, label, p, span")) {
    const box = node.getBoundingClientRect();
    const name = node.innerText || node.placeholder || node.tagName;
    if (box.left < frame.left - 1 || box.right > frame.right + 1) problems.push(name);
    if (!node.matches("button, a, label, p, span") || node.childElementCount) continue;
    const range = new Range();
    range.selectNodeContents(node);
    if ([...range.getClientRects()].some((r) =>
      r.left < box.left - 1 || r.right > box.right + 1 ||
      r.top < box.top - 1 || r.bottom > box.bottom + 1)) problems.push(name);
  }
  return problems;
}

// Text clipped by a mock window or an inline code box can leave the
// preview width unchanged. The terminal has its own horizontal scroll.
export function previewTextOverflow(root) {
  const problems = [];
  const original = root.getAttribute("dir");
  const frame = root.getBoundingClientRect();
  const code = root.querySelector("p code");
  for (const dir of ["ltr", "rtl"]) {
    root.dir = dir;
    if (root.scrollWidth > root.clientWidth + 1) problems.push(dir + " preview");
    for (const box of root.querySelectorAll("div")) {
      if (box.clientWidth && !box.querySelector("pre") &&
        (box.scrollWidth > box.clientWidth + 1 || box.scrollHeight > box.clientHeight + 1)) {
        problems.push(dir + " " + box.innerText.slice(0, 40));
      }
    }
    const check = (node) => {
      const box = node.parentElement.getBoundingClientRect();
      const range = new Range();
      range.selectNodeContents(node);
      if ([...range.getClientRects()].some((line) =>
        line.left < Math.max(frame.left, box.left) - 1 ||
        line.right > Math.min(frame.right, box.right) + 1)) problems.push(dir + " " + node.textContent);
    };
    const nodes = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
    while (nodes.nextNode()) {
      const node = nodes.currentNode;
      if (node.textContent.trim() && !node.parentElement.closest("pre")) check(node);
    }
    if (code) {
      const text = code.firstChild;
      const saved = text.data;
      text.data = "x".repeat(72);
      check(text);
      if (root.scrollWidth > root.clientWidth + 1) problems.push(dir + " long identifier");
      text.data = saved;
    }
    for (const ring of root.querySelectorAll('[role="progressbar"]')) {
      const box = ring.getBoundingClientRect();
      if (!box.width || box.width !== box.height) problems.push(dir + " stretched ring");
    }
  }
  if (original === null) root.removeAttribute("dir");
  else root.dir = original;
  return problems;
}

// Check inside the bubble too. A left-aligned word can escape its
// background without widening the page, especially in RTL.
export function messageOverflow(root) {
  const problems = [];
  const original = root.getAttribute("dir");
  const body = "[data-align] > [data-align]:not([data-variant], [data-side])";
  const labels = `[data-variant] > [data-variant], [data-side], ${body} > :not([data-variant])`;
  for (const dir of ["ltr", "rtl"]) {
    root.dir = dir;
    for (const column of root.querySelectorAll(body)) {
      if (!column.previousElementSibling) continue;
      const row = column.parentElement;
      const avatar = column.previousElementSibling.getBoundingClientRect();
      const box = row.getBoundingClientRect();
      const right = (row.dataset.align === "end") !== (dir === "rtl");
      if (Math.abs(right ? box.right - avatar.right : box.left - avatar.left) > 1) {
        problems.push(dir + " " + row.dataset.align + " avatar");
      }
    }
    const frame = root.getBoundingClientRect();
    if (root.scrollWidth > root.clientWidth) problems.push(dir + " preview width");
    for (const el of root.querySelectorAll(labels)) {
      const children = [...el.childNodes];
      const check = () => {
        const range = new Range();
        range.selectNodeContents(el);
        const box = el.getBoundingClientRect();
        if (el.scrollWidth > el.clientWidth || [...range.getClientRects()].some((r) =>
          r.left < Math.max(box.left, frame.left) - 1 || r.right > Math.min(box.right, frame.right) + 1)) {
          problems.push(dir + " " + el.innerText);
        }
      };
      check();
      el.textContent = "x".repeat(72);
      check();
      el.replaceChildren(...children);
      if (el.dataset.side) {
        const surface = el.parentElement.querySelector("[data-variant]").getBoundingClientRect();
        const reactions = el.getBoundingClientRect();
        if (reactions.width <= surface.width) {
          const anchor = (box) => {
            if (el.dataset.align === "center") return (box.left + box.right) / 2;
            return (el.dataset.align === "end") !== (dir === "rtl") ? box.right : box.left;
          };
          if (Math.abs(anchor(surface) - anchor(reactions)) > 1) problems.push(dir + " " + el.innerText);
        }
        if (el.dataset.side === "top" ? reactions.bottom > surface.top : reactions.top < surface.bottom) {
          problems.push(dir + " " + el.dataset.side + " reactions");
        }
      }
    }
  }
  if (original === null) root.removeAttribute("dir");
  else root.dir = original;
  return problems;
}

export async function checkChatComposer(chat) {
  const page = chat.page();
  const viewport = page.viewportSize();
  const fontSize = await page.evaluate(() => document.documentElement.style.fontSize);
  const log = chat.getByRole("log", { name: "Messages" });
  const form = chat.getByRole("form", { name: "Message composer" });
  const input = form.getByRole("textbox", { name: "Message", exact: true });
  const pending = form.getByRole("group", { name: "Files to send" });
  const actions = pending.getByRole("button");
  const drop = (...names) => form.evaluate((node, names) => {
    const data = new DataTransfer();
    for (const name of names) data.items.add(new File(["hello"], name, { type: "text/plain" }));
    for (const event of ["dragover", "drop"]) {
      node.dispatchEvent(new DragEvent(event, { bubbles: true, cancelable: true, dataTransfer: data }));
    }
  }, names);
  const file = "x".repeat(72) + ".txt";
  await input.fill("海报");
  const webkit = page.context().browser()?.browserType().name() === "webkit";
  const tab = webkit && process.platform === "darwin" ? "Alt+Tab" : "Tab";
  const reachable = async (button) => {
    await expect(button).toBeFocused();
    // Test the browser's focus scroll before any locator action can correct it.
    await expect.poll(async () => (await button.evaluate(hitGrid, false)).misses).toEqual([]);
  };
  for (const [width, size] of [[768, "100%"], [320, "200%"]]) {
    await page.setViewportSize({ width, height: 560 });
    await page.evaluate((s) => document.documentElement.style.fontSize = s, size);
    await drop("a.md", file, "c.md");
    await actions.first().focus();
    await reachable(actions.first());
    for (const [key, index] of [[tab, 1], [tab, 2], ["Shift+" + tab, 1]]) {
      await page.keyboard.press(key);
      await reachable(actions.nth(index));
      if (index === 1) {
        await expect.poll(() => pending.getByText(file).evaluate((el) => {
          const box = el.getBoundingClientRect();
          const bottom = box.top + parseFloat(getComputedStyle(el).lineHeight);
          return el.contains(document.elementFromPoint(box.x + box.width / 2, bottom - 1));
        }), { message: "Show the first line of the file being removed" }).toBe(true);
      }
    }
    await page.keyboard.press("Enter");
    await expect(actions).toHaveCount(2);
    await reachable(pending.getByRole("button", { name: /^Remove c\.md/ }));
    await page.keyboard.press("Space");
    await expect(actions).toHaveCount(1);
    await reachable(pending.getByRole("button", { name: "Remove a.md" }));
    await page.keyboard.press("Enter");
    await expect(pending).toHaveCount(0);
    await expect(input).toBeFocused();
    await expect(input).toBeInViewport({ ratio: 0.99 });
    await expect(input).toHaveValue("海报");
  }
  await drop(file);
  await expect(pending).toContainText(file);
  // Some engines only expose the composition events around the keydown.
  for (const flag of [true, false]) {
    const accepted = await input.evaluate((el, isComposing) => {
      if (!isComposing) el.dispatchEvent(new CompositionEvent("compositionstart", { bubbles: true }));
      const accepted = el.dispatchEvent(new KeyboardEvent("keydown", {
        key: "Enter", code: "Enter", bubbles: true, cancelable: true, isComposing,
      }));
      if (!isComposing) el.dispatchEvent(new CompositionEvent("compositionend", { bubbles: true }));
      return accepted;
    }, flag);
    expect(accepted, "Enter must reach the IME").toBe(true);
    await expect(input).toHaveValue("海报");
    await expect(pending).toContainText(file);
    await expect(log).not.toContainText("海报");
  }
  await page.setViewportSize({ width: 320, height: 740 });
  for (const size of ["100%", "200%"]) {
    await page.evaluate((s) => document.documentElement.style.fontSize = s, size);
    for (const box of [log, form, pending.getByText(file), log.getByText("auth-trace.log")]) {
      expect(await box.evaluate((el) => el.clientWidth > 0 && el.scrollWidth <= el.clientWidth)).toBe(true);
    }
    await expect(pending.getByRole("button", { name: "Remove " + file })).toBeVisible();
    // Reversed flex columns scroll from zero toward negative offsets.
    expect(await log.evaluate((el) => {
      const content = el.firstElementChild;
      const bounds = el.getBoundingClientRect();
      el.scrollTop = -el.scrollHeight;
      const first = content.firstElementChild.getBoundingClientRect().top;
      el.scrollTop = 0;
      const last = content.lastElementChild.getBoundingClientRect().bottom;
      return bounds.height > 0 && first >= bounds.top - 1 && last <= bounds.bottom + 1;
    }), "Both ends of the transcript must be reachable with a pending file").toBe(true);
    for (const control of await form.locator("button, label, textarea").all()) {
      expect(await control.evaluate((el) => {
        const box = el.getBoundingClientRect();
        const bounds = el.closest("form").getBoundingClientRect();
        return box.width > 0 && box.left >= bounds.left - 1 && box.right <= bounds.right + 1;
      }), "Reachable composer control").toBe(true);
    }
  }
  await input.press("End");
  await input.press("Shift+Enter");
  await expect(input).toHaveValue("海报\n");
  await input.pressSequentially("OK");
  await input.press("Enter");
  await expect(input).toHaveValue("");
  await expect(pending).toHaveCount(0);
  await expect(log).toContainText(file);
  await expect(log.getByText("海报 OK")).toHaveCSS("white-space", "pre-wrap");
  await input.fill("x".repeat(72));
  await form.getByRole("button", { name: "Send", exact: true }).click();
  await expect(log).toContainText("x".repeat(72));
  expect(await log.evaluate((el) => el.scrollWidth <= el.clientWidth)).toBe(true);
  await form.locator('input[type="file"]').setInputFiles([1, 2, 3].map((size) => ({
    name: "same.md", mimeType: "text/plain", buffer: Buffer.alloc(size),
  })));
  await expect(actions.nth(1)).toHaveAccessibleName("Remove same.md, 2 B, 2 of 3");
  const third = await actions.nth(2).elementHandle();
  await actions.nth(1).press("Enter");
  await expect(actions.nth(1)).toHaveAccessibleName("Remove same.md, 3 B, 2 of 2");
  await expect.poll(() => third.evaluate((el) => el === document.activeElement)).toBe(true);
  await input.press("Enter");
  await expect(pending).toHaveCount(0);
  await expect(log.getByText("same.md", { exact: true })).toHaveCount(2);
  await expect(log.getByText(/^[123] B$/)).toHaveText(["1 B", "3 B"]);
  await page.evaluate((s) => document.documentElement.style.fontSize = s, fontSize);
  await page.setViewportSize({ width: 1366, height: 860 });
  await drop("discard.md");
  await expect(actions).toHaveCount(1);
  await chat.getByRole("button", { name: /Design team/ }).click();
  await expect(pending).toHaveCount(0);
  await drop("fresh.md");
  await actions.first().press("Enter");
  await expect(input).toBeFocused();
  await expect(pending).toHaveCount(0);
  await page.setViewportSize(viewport);
}

// Check the area a user can actually reach, including rounded or clipped edges.
export function hitGrid(control, scroll = true) {
  if (scroll) control.scrollIntoView({ block: "center", inline: "center", behavior: "instant" });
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

export async function tapTargets(page, fields, controls) {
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
}

const repoRoot = new URL("..", import.meta.url).pathname;
const host = "127.0.0.1";
const installHint = "npx playwright install chromium";
const executablePath = process.env.DIOXUS_UI_BROWSER_EXECUTABLE;
const axeSource = readFileSync(createRequire(import.meta.url).resolve("axe-core/axe.min.js"), "utf8");

// Launches headless Chromium, or the browser DIOXUS_UI_BROWSER_EXECUTABLE
// names, with an install hint when Playwright's own build is missing.
export async function launchBrowser(scriptName) {
  if (executablePath && !existsSync(executablePath)) {
    throw new Error(`DIOXUS_UI_BROWSER_EXECUTABLE does not exist: ${executablePath}`);
  }
  try {
    return await chromium.launch(executablePath ? { headless: true, executablePath } : { headless: true });
  } catch (error) {
    if (!executablePath && String(error?.message ?? error).includes("Executable doesn't exist")) {
      throw new Error(`Playwright Chromium is not installed. Run \`${installHint}\` before node ${scriptName}.`);
    }
    throw error;
  }
}

// Before its first build, `dx serve` answers 200 with a placeholder page
// ("dx is not serving a web app"); only the built app loads a bundle from
// /wasm/, so readiness waits for that.
const servesApp = (url) =>
  new Promise((resolve) => {
    // A browser asks for HTML, and dx answers that with its build placeholder
    // until the new build is served; without the header it returns the last
    // build's index.html, which hides a failed build behind a stale one.
    const req = request(url, { method: "GET", timeout: 1000, headers: { accept: "text/html" } }, (res) => {
      let body = "";
      res.setEncoding("utf8");
      res.on("data", (chunk) => {
        body += chunk;
      });
      res.on("end", () => resolve(res.statusCode === 200 && body.includes("/wasm/")));
    });
    req.on("timeout", () => {
      req.destroy();
      resolve(false);
    });
    req.on("error", () => resolve(false));
    req.end();
  });

// Whether anything answers HTTP at `url`.
const answers = (url) =>
  new Promise((resolve) => {
    const req = request(url, { method: "GET", timeout: 1000 }, (res) => {
      res.resume();
      resolve(true);
    });
    req.on("timeout", () => {
      req.destroy();
      resolve(false);
    });
    req.on("error", () => resolve(false));
    req.end();
  });

// dx 0.8 hot-patches unless told `--hot-patch false`, and its fat-binary link
// fails on this workspace; dx 0.7 takes `--hot-patch` as a bare flag that is
// off by default and rejects a value.
function hotPatchOffArgs() {
  const version = spawnSync("dx", ["--version"], { encoding: "utf8" });
  const match = /(\d+)\.(\d+)\./.exec(version.stdout ?? "");
  if (version.status !== 0 || !match) {
    throw new Error(`could not read the dx version: ${version.error?.message ?? version.stderr ?? ""}`);
  }
  const [major, minor] = [Number(match[1]), Number(match[2])];
  return major > 0 || minor >= 8 ? ["--hot-patch", "false"] : [];
}

// Serves one Dioxus Web package without hot reload or watching. `ready()`
// resolves once the server serves the built app; `stop()` shuts it down.
export function serveDioxusWeb({ packageName, bin, port }) {
  const url = `http://${host}:${port}`;
  const args = ["serve", "--web", "--package", packageName];
  if (bin) {
    args.push("--bin", bin);
  }
  args.push(
    "--port", String(port), "--addr", host, "--open", "false",
    "--hot-reload", "false", "--watch", "false", "--interactive", "false",
    // Build steps in the output, which a failed or stuck build prints. On
    // CI, dx 0.7.10 without it twice printed nothing after its tooling
    // installs and never served; with it the same cached state served in 13 s.
    "--verbose",
    ...hotPatchOffArgs(),
  );
  let output = "";
  let server = null;
  const exited = () => server === null || server.exitCode !== null || server.signalCode !== null;

  return {
    url,
    async ready() {
      // A server left on the port, such as a `dx serve` from a run that
      // crashed, would answer for this one with its own, older build.
      if (await answers(url)) {
        throw new Error(`${url} already answers before dx serve started; stop the process listening on port ${port}.`);
      }
      server = spawn("dx", args, { cwd: repoRoot, stdio: ["ignore", "pipe", "pipe"] });
      server.stdout.on("data", (chunk) => {
        output += chunk.toString();
      });
      server.stderr.on("data", (chunk) => {
        output += chunk.toString();
      });
      const startedAt = Date.now();
      // A cold fullstack build (server and wasm) took about 105 s on the CI
      // runner and once passed 120 s; a failed build still ends the wait at once.
      while (Date.now() - startedAt < 300000) {
        if (exited()) {
          throw new Error(`dx serve exited before ${packageName} became ready.\n${output}`);
        }
        // dx keeps serving the placeholder after a failed build.
        if (output.includes("Build failed")) {
          throw new Error(`dx serve could not build ${packageName}.\n${output}`);
        }
        if (await servesApp(url)) {
          return;
        }
        await new Promise((resolve) => setTimeout(resolve, 1000));
      }
      throw new Error(`Timed out waiting for ${url}.\n${output}`);
    },
    async stop() {
      if (exited()) {
        return;
      }
      server.kill("SIGINT");
      const timeout = setTimeout(() => {
        if (!exited()) {
          server.kill("SIGTERM");
        }
      }, 3000);
      try {
        await once(server, "exit");
      } finally {
        clearTimeout(timeout);
      }
    },
  };
}

// Adds or removes the opt-in `dark` class on the root element and waits for
// the components' color transitions to settle. A transition can be cancelled
// and restarted mid-way, so it waits until no transition is running.
export async function setDarkTheme(page, dark) {
  await page.evaluate(async (dark) => {
    const frame = () => new Promise((resolve) => requestAnimationFrame(resolve));
    const running = () =>
      document
        .getAnimations()
        .filter((animation) => animation instanceof CSSTransition && animation.playState === "running");
    document.documentElement.classList.toggle("dark", dark);
    for (let attempt = 0; attempt < 20; attempt += 1) {
      await frame();
      const transitions = running();
      if (transitions.length === 0) {
        return;
      }
      await Promise.all(transitions.map((animation) => animation.finished.catch(() => {})));
    }
  }, dark);
}

// Lists visible text whose color falls below the WCAG AA contrast minimum
// against its composited background: 4.5:1, or 3:1 for large text. Disabled
// and faded elements are exempt. Runs in the page.
export function lowContrastText({ switches } = {}) {
  const canvas = document.createElement("canvas");
  canvas.width = 1;
  canvas.height = 1;
  const context = canvas.getContext("2d", { willReadFrequently: true });
  // The canvas converts oklch and color-mix values to sRGB.
  const rgba = (color) => {
    context.clearRect(0, 0, 1, 1);
    context.fillStyle = color;
    context.fillRect(0, 0, 1, 1);
    const [red, green, blue, alpha] = context.getImageData(0, 0, 1, 1).data;
    return [red, green, blue, alpha / 255];
  };
  const over = (top, bottom) => [0, 1, 2].map((i) => top[i] * top[3] + bottom[i] * (1 - top[3])).concat(1);
  const luminance = (color) => {
    const [red, green, blue] = color.slice(0, 3).map((channel) => {
      const value = channel / 255;
      return value <= 0.03928 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
    });
    return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
  };
  const backgroundOf = (element) => {
    const layers = [];
    for (let node = element; node; node = node.parentElement) {
      const layer = rgba(getComputedStyle(node).backgroundColor);
      if (layer[3] > 0) {
        layers.push(layer);
      }
      if (layer[3] === 1) {
        break;
      }
    }
    return layers.reverse().reduce((below, layer) => over(layer, below), [255, 255, 255, 1]);
  };
  const failures = [];
  if (switches) {
    for (const control of document.querySelectorAll(switches)) {
      const track = luminance(backgroundOf(control));
      const thumb = luminance(backgroundOf(control.firstElementChild));
      const ratio = (Math.max(track, thumb) + 0.05) / (Math.min(track, thumb) + 0.05);
      if (ratio < 3) failures.push(`Switch ${control.dataset.state} thumb ${ratio.toFixed(2)}:1`);
    }
  }
  for (const element of document.querySelectorAll("body *")) {
    const hasText = [...element.childNodes].some((node) => node.nodeType === Node.TEXT_NODE && node.textContent.trim());
    const rect = element.getBoundingClientRect();
    const style = getComputedStyle(element);
    if (!hasText || rect.width <= 1 || rect.height <= 1 || style.visibility === "hidden") {
      continue;
    }
    if (element.closest("[disabled], [aria-disabled='true'], [data-disabled='true']")) {
      continue;
    }
    let faded = false;
    for (let node = element; node; node = node.parentElement) {
      faded ||= Number(getComputedStyle(node).opacity) < 1;
    }
    if (faded) {
      continue;
    }
    const background = backgroundOf(element);
    const [lighter, darker] = [luminance(over(rgba(style.color), background)), luminance(background)].sort(
      (a, b) => b - a,
    );
    const ratio = (lighter + 0.05) / (darker + 0.05);
    const size = Number.parseFloat(style.fontSize);
    const minimum = size >= 24 || (size >= 18.66 && Number(style.fontWeight) >= 700) ? 3 : 4.5;
    if (ratio < minimum) {
      failures.push(`"${element.textContent.trim().slice(0, 40)}" ${ratio.toFixed(2)}:1 (${element.className})`);
    }
  }
  return failures;
}

// Runs axe-core on the page with the WCAG 2.1 A and AA and best-practice
// rules (RFC 0054) and lists each violation with its first element.
export async function accessibilityViolations(page, { disabledRules = [] } = {}) {
  // Evaluated rather than added as an inline script tag, which a page's
  // Content Security Policy refuses (RFC 0080).
  if (!(await page.evaluate(() => "axe" in window))) {
    await page.evaluate(axeSource);
  }
  return page.evaluate(async (disabled) => {
    const result = await window.axe.run(document, {
      runOnly: { type: "tag", values: ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "best-practice"] },
      rules: Object.fromEntries(disabled.map((id) => [id, { enabled: false }])),
    });
    return result.violations.map(
      (violation) => `${violation.id} (${violation.impact}): ${violation.help}: ${violation.nodes[0]?.html.slice(0, 160)}`,
    );
  }, disabledRules);
}

// The policy RFC 0080 holds the components to: scripts from the page's
// origin and WebAssembly, never a string evaluated as code. The page's own
// inline scripts are allowed by hash, as a deployment would allow its own.
function strictPolicy(html) {
  const scriptHashes = [...html.matchAll(/<script(?![^>]*\bsrc=)[^>]*>([\s\S]*?)<\/script>/g)].map(
    ([, source]) => `'sha256-${createHash("sha256").update(source).digest("base64")}'`,
  );
  return [
    "default-src 'self'",
    ["script-src 'self' 'wasm-unsafe-eval'", ...scriptHashes].join(" "),
    "style-src 'self' 'unsafe-inline'",
    "img-src 'self' data:",
    "font-src 'self' data:",
  ].join("; ");
}

const contentTypes = {
  ".css": "text/css",
  ".html": "text/html",
  ".ico": "image/x-icon",
  ".js": "text/javascript",
  ".json": "application/json",
  ".png": "image/png",
  ".svg": "image/svg+xml",
  ".txt": "text/plain; charset=utf-8",
  ".wasm": "application/wasm",
  ".woff2": "font/woff2",
  ".xml": "application/xml; charset=utf-8",
};

// Serve real Pages files without an SPA fallback. Missing routes must
// return the generated 404, including when the site lives in a subdirectory.
export async function serveSitePages(root, base) {
  const cache = new Map();
  const server = createServer((request, response) => {
    const pathname = new URL(request.url, "http://localhost").pathname;
    const path = pathname.startsWith(base + "/") ? pathname.slice(base.length + 1) : null;
    const asset = /^assets\/[\w.-]+$/.test(path);
    const metadata = ["robots.txt", "sitemap.xml", "favicon.ico", "favicon.svg"].includes(path);
    const route = path !== null && /^(?:[\w-]+\/)*[\w-]*$/.test(path);
    const file = asset || metadata ? path : route ? join(path, "index.html") : null;
    const found = file && existsSync(join(root, file));
    const key = found ? file : "404.html";
    if (!cache.has(key)) {
      const body = readFileSync(join(root, key));
      const headers = {
        "content-type": contentTypes[extname(key)] ?? "application/octet-stream",
        "cache-control": key.endsWith(".html") ? "no-store" : "public, max-age=3600",
        "content-encoding": "gzip",
      };
      if (key.endsWith(".html")) headers["content-security-policy"] = strictPolicy(body.toString());
      cache.set(key, { body: gzipSync(body), headers });
    }
    const { body, headers } = cache.get(key);
    response.writeHead(found ? 200 : 404, headers);
    response.end(body);
  });
  server.listen(0, host);
  await once(server, "listening");
  return {
    url: `http://${host}:${server.address().port}${base}`,
    stop: () => new Promise((done) => server.close(done)),
  };
}

// Builds one Dioxus Web package with `dx build` and serves the output from
// a static server that sends every page with the strict policy. Unlike
// `dx serve`, which in the release gate held the page request (RFC 0080
// check, 2026-10-08), the static server answers at once.
export function serveDioxusWebWithStrictCsp({ packageName, bin, port, cwd = repoRoot }) {
  const url = `http://${host}:${port}`;
  let server = null;
  return {
    url,
    async ready() {
      if (await answers(url)) {
        throw new Error(`${url} already answers before the server started; stop the process listening on port ${port}.`);
      }
      const args = ["build", "--web", "--package", packageName, ...(bin ? ["--bin", bin] : [])];
      if (process.argv.includes("--fat-binary")) args.push("--fat-binary");
      const build = spawnSync("dx", args, { cwd, encoding: "utf8", maxBuffer: 64 * 1024 * 1024 });
      const output = `${build.stdout ?? ""}${build.stderr ?? ""}`;
      // dx ends a build with `path="<public dir>"`; its log has color codes.
      const root = [...output.replace(/\x1b\[[0-9;]*m/g, "").matchAll(/path="([^"]+)"/g)].at(-1)?.[1];
      if (build.status !== 0 || !root || !existsSync(join(root, "index.html"))) {
        throw new Error(`dx build could not build ${packageName}.\n${output}`);
      }
      server = createServer((request, response) => {
        const requested = join(root, normalize(decodeURIComponent(request.url.split("?")[0])));
        const file = requested.startsWith(root) && existsSync(requested) && statSync(requested).isFile()
          ? requested
          : join(root, "index.html");
        const body = readFileSync(file);
        const headers = { "content-type": contentTypes[extname(file)] ?? "application/octet-stream" };
        if (file.endsWith(".html")) {
          headers["content-security-policy"] = strictPolicy(body.toString("utf8"));
        }
        response.writeHead(200, headers);
        response.end(body);
      });
      server.listen(port, host);
      await once(server, "listening");
    },
    async stop() {
      if (server) {
        await new Promise((resolve) => server.close(resolve));
      }
    },
  };
}

// Records what the browser refuses under a Content Security Policy, and
// page errors; `violations()` lists both.
export async function watchCspViolations(page) {
  const pageErrors = [];
  page.on("pageerror", (error) => pageErrors.push(error.message.split("\n")[0]));
  await page.addInitScript(() => {
    window.__cspViolations = [];
    document.addEventListener("securitypolicyviolation", (event) => {
      window.__cspViolations.push(`${event.violatedDirective} refused ${event.blockedURI || "inline"} (${event.sourceFile || "page"}:${event.lineNumber})`);
    });
  });
  return {
    async violations() {
      const refused = await page.evaluate(() => window.__cspViolations ?? []).catch(() => []);
      return [...refused, ...pageErrors.map((message) => `page error: ${message}`)];
    },
  };
}
