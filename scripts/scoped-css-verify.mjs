#!/usr/bin/env node
// Compare real SSR markup under broad and scoped Tailwind scans in the same app.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { copyFileSync, cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { gzipSync } from "node:zlib";
import { transform } from "lightningcss";
import { checkExampleOutline, checkExampleRing, checkRatingStars, hitGrid, launchBrowser } from "./browser-check-support.mjs";
import { compilePreviewCss } from "./preview-tailwind.mjs";

const env = { ...process.env, CARGO_NET_OFFLINE: "true" };
const built = execFileSync("cargo", ["build", "-p", "dioxus-shadcn-cli", "--message-format=json"], { env, encoding: "utf8" });
const cli = built.trim().split("\n").map(JSON.parse).find((item) => item.target?.name === "dxui" && item.executable).executable;
const browser = await launchBrowser("scripts/scoped-css-verify.mjs");
const root = mkdtempSync(join(tmpdir(), "dxui-styles-"));
const input = join(root, "assets/dioxus-shadcn.css");
const run = (command, ...args) => execFileSync(command, args, { cwd: root, env, encoding: "utf8" });
const resolveApp = () => execFileSync("cargo", ["metadata", "--format-version=1"], {
  cwd: root, env, stdio: ["ignore", "ignore", "inherit"],
});
const size = (css) => gzipSync(transform({ filename: "app.css", code: Buffer.from(css), minify: true }).code, { level: 9 }).length;

async function styles(css, html) {
  const page = await browser.newPage();
  try {
    await page.setContent(`<!doctype html><style>${css}</style>${html}`);
    // Snapshot both spinners at the same frame, keeping the animation name.
    await page.evaluate(() => {
      for (const animation of document.getAnimations()) {
        animation.pause();
        animation.currentTime = 0;
      }
    });
    return await page.locator("body *").evaluateAll((nodes) => nodes.map((node) => {
      const style = getComputedStyle(node);
      return Object.fromEntries(["display", "position", "width", "height", "minHeight", "padding",
        "color", "backgroundColor", "borderColor", "borderRadius", "boxShadow", "transform", "rotate",
        "opacity", "perspective", "fontSize", "animationName", "gap", "gridTemplateColumns"]
        .map((name) => [name, style[name]]));
    }));
  } finally {
    await page.close();
  }
}

const button = 'DensityProvider { density: UiDensity::Touch, Button { loading: true, class: "bg-red-500 px-[23px]", "Saving" } }';
const fields = `for density in [UiDensity::Compact, UiDensity::Comfortable, UiDensity::Touch] {
  DensityProvider { density,
    section {
      Input {}
      NativeSelect { NativeSelectOption { value: "en", "English" } }
      Select { SelectTrigger { "Channel" } }
      Combobox { ComboboxTrigger { "Owner" } }
      Combobox { ComboboxInput { placeholder: "Filter" } }
      Textarea {}
      Textarea { invalid: true }
      NativeSelect { disabled: true, class: "rounded-none py-0 h-12",
        NativeSelectOption { value: "none", "Disabled" }
      }
    }
  }
}
NativeSelect { invalid: true, NativeSelectOption { value: "en", "English" } }
Select { SelectTrigger { invalid: true, "Channel" } }
Combobox { ComboboxTrigger { invalid: true, "Owner" } }`;

async function checkFields(css, html) {
  const page = await browser.newPage({ viewport: { width: 320, height: 800 } });
  try {
    await page.setContent(`<!doctype html><style>${css}</style><main dir="rtl">${html}</main>`);
    const main = page.locator("main");
    const rows = main.locator("section");
    const sizes = () => rows.evaluateAll((nodes) => nodes.map((row) =>
      Array.from(row.querySelectorAll("input, select, button"), (field) => field.offsetHeight)));
    // Five single-line fields followed by an explicit h-12 override.
    const row = (height) => [...Array(5).fill(height), 48];
    assert.deepEqual(await sizes(), [row(40), row(40), row(44)]);
    await main.evaluate((node) => {
      node.dataset.dxuiMotion = "off";
      node.dataset.dxuiSurface = "raised";
    });
    assert.deepEqual(await sizes(), [row(32), row(40), row(44)]);
    const compact = rows.first();
    const summary = await compact.locator("input, select, button, textarea").evaluateAll((nodes) =>
      nodes.map((field) => {
        const style = getComputedStyle(field);
        return [style.borderRadius, style.borderColor, style.transitionProperty];
      }));
    assert.deepEqual(summary.map(([radius]) => radius), [...Array(7).fill("10px"), "0px"]);
    // ComboboxInput (4) is borderless. The invalid Textarea (6) has its own edge.
    for (const index of [1, 2, 3, 5]) assert.deepEqual(summary[index], summary[0]);
    assert.notEqual(summary[6][1], summary[0][1]);
    assert.equal(summary[0][2], "none");
    assert.deepEqual(await rows.evaluateAll((nodes) =>
      nodes.map((row) => row.querySelector("textarea").offsetHeight)), [96, 96, 96]);
    assert.equal(await compact.locator("select:disabled").evaluate((node) => getComputedStyle(node).paddingTop), "0px");
    assert.equal(await main.evaluate((node) => node.scrollWidth), 320);
    const rings = [];
    for (let i = 0; i < 7; i++) {
      await page.keyboard.press("Tab");
      rings.push(await page.evaluate(() => {
        const style = getComputedStyle(document.activeElement);
        return { shadow: style.boxShadow, outline: style.outlineStyle, width: style.outlineWidth, color: style.outlineColor };
      }));
    }
    const normal = rings[0].shadow;
    assert.notEqual(normal, "none");
    // Native Select uses an outline in the same color as the other fields' rings.
    assert.equal(rings[1].outline, "solid");
    assert.equal(rings[1].width, "2px");
    assert.notEqual(rings[1].color, "rgba(0, 0, 0, 0)");
    assert.ok(normal.includes(rings[1].color));
    for (const index of [2, 3, 4, 5]) assert.equal(rings[index].shadow, normal);
    assert.ok(rings[6].shadow.includes(summary[6][1]));
    await page.emulateMedia({ reducedMotion: "reduce" });
    await main.evaluate((node) => node.removeAttribute("data-dxui-motion"));
    assert.ok(await compact.locator("select, button, textarea").evaluateAll((nodes) =>
      nodes.every((node) => getComputedStyle(node).transitionProperty === "none")));
    // The raised surface supplies its own focus token. Check the plain fields independently.
    await main.evaluate((node) => node.removeAttribute("data-dxui-surface"));
    await page.emulateMedia({ reducedMotion: "no-preference" });
    const plain = await compact.locator("input, button, textarea[aria-invalid=false]").all();
    assert.equal(plain.length, 5);
    for (const field of plain) {
      await field.press("Shift");
      await checkExampleRing(field);
    }
    const picker = compact.locator("select:enabled");
    await picker.press("Shift");
    await checkExampleOutline(picker);
    await main.evaluate((el) => el.style.setProperty("--dxui-focus", "navy"));
    const invalid = await main.locator(":is(select, button)[aria-invalid=true]").all();
    assert.equal(invalid.length, 3);
    for (const field of invalid) {
      await field.press("Shift");
      const [border, focus] = await field.evaluate((el) => {
        const style = getComputedStyle(el);
        return [style.borderColor, el.matches("select") ? style.outlineColor : style.boxShadow];
      });
      assert.equal(border, summary[6][1]);
      assert.ok(focus.includes(border));
    }
  } finally {
    await page.close();
  }
}

const panels = `Dropdown { default_open: true, DropdownContent { class: "panel", "File" } }
  ContextMenu { default_open: true, ContextMenuContent { class: "panel", "Share" } }
  Menubar { default_value: "edit", MenubarMenu { value: "edit", MenubarContent { class: "panel", "Copy" } } }
  Select { default_open: true, SelectContent { class: "panel", "Size" } }
  Combobox { default_open: true, ComboboxContent { class: "panel", "Owner" } }
  DatePicker { default_open: true, DatePickerContent { class: "panel", "Date" } }
  DateTimePicker { default_open: true, DateTimePickerContent { class: "panel", "Time" } }
  HoverCard { default_open: true, HoverCardContent { class: "panel", "Profile" } }
  Popover { default_open: true, PopoverContent { class: "panel", "Settings" } }
  AlertDialog { default_open: true, AlertDialogContent { class: "panel", "Delete" } }
  Drawer { default_open: true, DrawerContent { class: "panel", "Goal" } }
  Sheet { default_open: true, SheetContent { class: "panel", "Filter" } }
  Popover { default_open: true, PopoverContent { class: "panel rounded-none shadow-none border-transparent", "Flat" } }
  AlertDialog { AlertDialogOverlay {} AlertDialogContent { "Closed" } }
  Drawer { DrawerOverlay {} DrawerContent { "Closed" } }
  Sheet { SheetOverlay {} SheetContent { "Closed" } }`;

async function checkPanels(css, html) {
  const page = await browser.newPage();
  try {
    await page.setContent(`<!doctype html><style>${css}</style><main>${html}</main>`);
    const main = page.locator("main");
    assert.equal(await main.locator("[hidden][inert]").count(), 6);
    assert.equal(await main.locator('[aria-modal=true][aria-hidden=true][inert]').count(), 3);
    assert.equal(await main.locator('[data-state=open][inert]').count(), 0);
    const read = () => main.locator(".panel").evaluateAll((nodes) => nodes.map((node) => {
      const s = getComputedStyle(node);
      return [s.borderRadius, s.borderColor, s.boxShadow];
    }));
    const plain = await read();
    const radii = (small, large) => [...Array(7).fill(small), large, large, large, large + " " + large + " 0px 0px", "0px", "0px"];
    assert.deepEqual(plain.map(([radius]) => radius), radii("6px", "6px"));
    await main.evaluate((node) => node.dataset.dxuiSurface = "raised");
    const raised = await read();
    assert.deepEqual(raised.map(([radius]) => radius), radii("10px", "20px"));
    for (const [i, [, edge, shadow]] of raised.slice(0, -1).entries()) {
      assert.notEqual(edge, plain[i][1]);
      assert.notEqual(shadow, plain[i][2]);
    }
    assert.deepEqual(raised.at(-1), plain.at(-1));
    await main.evaluate((node) => node.style.cssText = "--dxui-radius-control:14px;--dxui-radius-surface:28px");
    assert.deepEqual((await read()).map(([radius]) => radius), radii("14px", "28px"));
  } finally {
    await page.close();
  }
}

const interactive = `Dialog { default_open: true, DialogOverlay {} DialogContent { DialogTitle { "Edit" } } }
  DensityProvider { density: UiDensity::Touch,
    Swap { active: true, effect: SwapEffect::Rotate, on: rsx! { "On" }, off: rsx! { "Off" } }
  }
  DatePicker { default_open: true, DatePickerTrigger { "Due" }
    DatePickerContent { Calendar { CalendarHeader { CalendarCaption { "March" } } } }
  }`;

async function compare(name, features, body) {
  const mixed = name === "mixed";
  writeFileSync(join(root, "Cargo.toml"), `[package]
name = "dxui-style-check"
version = "0.1.0"
edition = "2024"

[dependencies]
dioxus = "0.7"
dioxus-ssr = "0.7"
dioxus-shadcn = { path = "vendor/crates/dioxus-shadcn", features = ${JSON.stringify(features)} }
${mixed ? 'serde = "1"' : ''}
`);
  writeFileSync(join(root, "src/main.rs"), `use dioxus::prelude::*;
use dioxus_shadcn::*;
${mixed ? "pub mod components { pub mod ui; } mod blocks; use blocks::login::LoginBlock;" : ""}
fn app() -> Element { rsx! { ${body} } }
fn main() {
  let mut dom = VirtualDom::new(app);
  dom.rebuild_in_place();
  dom.rebuild_in_place();
  print!("{}", dioxus_ssr::render(&dom));
}
`);
  if (mixed) {
    resolveApp();
    run(cli, "add", "login");
  }
  const html = run("cargo", "run", "--quiet");
  run(cli, "init", "--crate");
  const broad = await compilePreviewCss(input, root);
  run(cli, "init", "--crate", "--scoped");
  const scoped = await compilePreviewCss(input, root);
  const expected = await styles(broad, html);
  const actual = await styles(scoped, html);
  assert.ok(actual.length > 0);
  assert.deepEqual(actual, expected, name);
  const raised = `<main data-dxui-surface="raised">${html}</main>`;
  const selected = await styles(scoped, raised);
  assert.deepEqual(selected, await styles(broad, raised), name);
  const current = readFileSync(input, "utf8");
  const legacy = current.replace(/\/\* Optional raised surfaces[^]*?\n\}\n/, "");
  assert.notEqual(legacy, current);
  writeFileSync(input, legacy);
  const fallback = await styles(await compilePreviewCss(input, root), raised);
  writeFileSync(input, current);
  assert.deepEqual(fallback.slice(1), actual, "an older stylesheet keeps the default appearance");
  if (name === "button") {
    assert.ok(size(scoped) < size(broad));
    assert.ok(broad.includes(".rotate-90 {") && !scoped.includes(".rotate-90 {"));
    assert.equal(actual[0].minHeight, "48px");
    assert.ok(actual[0].padding.includes("23px"));
    assert.equal(actual[1].animationName, "spin");
    assert.equal(selected[1].borderRadius, "10px");
    assert.equal(actual[0].borderRadius, "6px");
    assert.ok(broad.includes("var(--shadow-lg)") && !scoped.includes("var(--shadow-lg)"));
  } else if (name === "fields") {
    await checkFields(scoped, html);
  } else if (name === "file-and-tag-inputs") {
    const page = await browser.newPage();
    try {
      await page.setContent(`<style>${scoped}</style><main style="--dxui-focus: navy">${html}</main>`);
      for (const type of ["file", "text"]) {
        const [normal, invalid] = await page.locator(`input[type=${type}]`).all();
        const ring = (field) => type === "file" ? field : field.locator("..");
        await normal.press("Shift");
        await checkExampleRing(normal, ring(normal));
        await invalid.press("Shift");
        assert.ok(await ring(invalid).evaluate((el) => {
          const style = getComputedStyle(el);
          return style.boxShadow.includes(style.borderColor + " 0px 0px 0px 2px");
        }));
      }
    } finally {
      await page.close();
    }
  } else if (name === "input-otp") {
    const page = await browser.newPage();
    try {
      await page.setContent(`<style>${scoped}</style>${html}`);
      const [normal, disabled, invalid] = await page.getByRole("group").all();
      const slot = invalid.locator("[data-index]");
      const border = await slot.evaluate((el) => getComputedStyle(el).borderColor);
      assert.notEqual(border, await normal.locator("[data-index]").evaluate((el) => getComputedStyle(el).borderColor));
      for (const group of [normal, invalid]) {
        await page.keyboard.press("Tab");
        await checkExampleOutline(group.locator("input"), "4px", group);
      }
      assert.equal(await slot.evaluate((el) => getComputedStyle(el).borderColor), border);
      // The scoped fixture is static SSR. Apply the attribute the input sets.
      const colors = () => slot.evaluate((el) => {
        const style = getComputedStyle(el);
        return [style.color, style.backgroundColor];
      });
      const plain = await colors();
      await slot.evaluate((el) => el.setAttribute("data-otp-selected", "true"));
      assert.deepEqual(await colors(), plain.reverse());
      assert.equal(await slot.evaluate((el) => getComputedStyle(el).borderColor), border);
      assert.ok(await disabled.locator("input").isDisabled());
      assert.equal(await normal.evaluate((el) => getComputedStyle(el).outlineStyle), "none");
      await page.emulateMedia({ forcedColors: "active" });
      assert.equal(await invalid.evaluate((el) => getComputedStyle(el).outlineStyle), "solid");
      const system = await slot.evaluate((el) => {
        el.style.color = "HighlightText";
        el.style.backgroundColor = "Highlight";
        el.style.forcedColorAdjust = "none";
        const style = getComputedStyle(el);
        const result = [style.color, style.backgroundColor];
        el.removeAttribute("style");
        return result;
      });
      assert.deepEqual(await colors(), system);
      await slot.evaluate((el) => el.removeAttribute("data-otp-selected"));
      for (const forcedColors of ["active", "none"]) {
        await page.emulateMedia({ forcedColors });
        for (const [side, offset] of [["start", -1], ["end", 1], ["empty", 0]]) {
          const line = await slot.evaluate((el, side) => {
            el.dataset.otpCaret = side;
            const style = getComputedStyle(el, "::after");
            const offset = parseFloat(style.insetInlineStart) - parseFloat(style.insetInlineEnd);
            return [style.position, style.width, style.borderInlineStartColor,
              style.borderInlineEndColor, parseFloat(style.height) > 0, Math.sign(offset)];
          }, side);
          const [ink] = await colors();
          assert.deepEqual(line, ["absolute", "2px", ink, ink, true, offset]);
        }
      }
      assert.equal(await slot.evaluate((el) => getComputedStyle(el).borderColor), border);
    } finally {
      await page.close();
    }
  } else if (name === "command") {
    const page = await browser.newPage();
    try {
      await page.setContent(`<style>${scoped}</style>${html}`);
      const field = page.getByRole("combobox");
      await field.press("Shift");
      await checkExampleOutline(field, "-2px");
    } finally {
      await page.close();
    }
  } else if (name === "input-group") {
    // An auto-height row has no definite height for percentage-sized parts.
    assert.deepEqual(actual.map((part) => part.height), ["46px", "44px", "44px", "44px", "44px"]);
    const page = await browser.newPage({ reducedMotion: "reduce" });
    try {
      await page.setContent(`<style>${scoped}</style><main style="--foreground: navy; --ring: white">${html}</main>`);
      await page.locator("input").press("Tab");
      for (const [token, color] of [["", "rgb(0, 0, 128)"], ["green", "rgb(0, 128, 0)"]]) {
        await page.locator("main").evaluate((el, value) => el.style.setProperty("--dxui-focus", value), token);
        const [outline, shadow] = await page.locator("button:focus").evaluate((button) =>
          [getComputedStyle(button).outlineColor, getComputedStyle(button.parentElement).boxShadow]);
        assert.equal(outline, color);
        assert.ok(shadow.includes(color));
      }
    } finally {
      await page.close();
    }
  } else if (name === "breadcrumb") {
    const page = await browser.newPage();
    try {
      await page.setContent(`<!doctype html><style>${scoped}</style><main style="--foreground: navy; --ring: white">${html}</main>`);
      const main = page.locator("main");
      const links = main.locator("a");
      const motion = () => links.evaluateAll((nodes) => nodes.map((el) =>
        getComputedStyle(el).transitionProperty !== "none"));
      assert.deepEqual(await motion(), [true, true]);
      await main.evaluate((el) => el.dataset.dxuiMotion = "off");
      assert.deepEqual(await motion(), [false, false]);
      await main.evaluate((el) => el.removeAttribute("data-dxui-motion"));
      await page.emulateMedia({ reducedMotion: "reduce" });
      assert.deepEqual(await motion(), [false, false]);
      await page.emulateMedia({ reducedMotion: "no-preference" });
      for (const link of await links.all()) {
        await page.keyboard.press("Tab");
        assert.ok(await link.evaluate((el) => el.matches(":focus-visible")));
        for (const [token, color] of [["", "rgb(0, 0, 128)"], ["green", "rgb(0, 128, 0)"]]) {
          await main.evaluate((el, value) => el.style.setProperty("--dxui-focus", value), token);
          assert.deepEqual(await link.evaluate((el) => {
            const s = getComputedStyle(el);
            return [s.outlineStyle, s.outlineWidth, s.outlineColor, s.transitionProperty];
          }), ["solid", "2px", color, "none"]);
        }
      }
    } finally {
      await page.close();
    }
  } else if (name === "hover-card") {
    const page = await browser.newPage();
    try {
      await page.setContent(`<!doctype html><style>${scoped}</style><main style="--foreground: navy; --ring: white; --popover-foreground: maroon">${html}</main>`);
      const panel = page.locator("[data-dxui-hover-content]");
      await panel.evaluate((el) => { el.style.maxHeight = "40px"; });
      await page.keyboard.press("Tab");
      assert.ok(await panel.evaluate((el) => el.matches(":focus-visible")));
      for (const [token, color] of [["", "rgb(0, 0, 128)"], ["green", "rgb(0, 128, 0)"]]) {
        await panel.evaluate((el, value) => el.style.setProperty("--dxui-focus", value), token);
        assert.deepEqual(await panel.evaluate((el) => {
          const s = getComputedStyle(el);
          return [s.outlineStyle, s.outlineWidth, s.outlineColor];
        }), ["solid", "2px", color]);
      }
    } finally {
      await page.close();
    }
  } else if (name === "date-pickers") {
    const page = await browser.newPage();
    try {
      await page.setContent(`<!doctype html><style>${scoped}</style><main style="--foreground: navy; --ring: white">${html}</main>`);
      const main = page.locator("main");
      const fields = main.locator("button,input");
      const panels = main.getByRole("dialog");
      await panels.evaluateAll((nodes) => nodes.forEach((el) => el.style.position = "static"));
      assert.equal(await fields.count(), 4);
      assert.equal(await panels.count(), 2);
      for (const button of await main.locator("button").all()) {
        assert.deepEqual((await button.evaluate(hitGrid, false)).misses, []);
      }
      const motion = () => fields.evaluateAll((nodes) =>
        nodes.map((el) => getComputedStyle(el).transitionProperty !== "none"));
      assert.deepEqual(await motion(), Array(4).fill(true));
      await main.evaluate((el) => el.dataset.dxuiMotion = "off");
      assert.deepEqual(await motion(), Array(4).fill(false));
      await main.evaluate((el) => el.removeAttribute("data-dxui-motion"));
      await page.emulateMedia({ reducedMotion: "reduce" });
      assert.deepEqual(await motion(), Array(4).fill(false));
      for (const control of [...await fields.all(), ...await panels.all()]) {
        if (await control.getAttribute("role") === "dialog") await control.focus();
        else await page.keyboard.press("Tab");
        assert.ok(await control.evaluate((el) => el.matches(":focus-visible")));
        for (const [token, color] of [["", "rgb(0, 0, 128)"], ["green", "rgb(0, 128, 0)"]]) {
          await main.evaluate((el, value) => el.style.setProperty("--dxui-focus", value), token);
          assert.deepEqual(await control.evaluate((el) => {
            const s = getComputedStyle(el);
            return [s.outlineStyle, s.outlineWidth, s.outlineColor];
          }), ["solid", "2px", color]);
        }
      }
      await page.emulateMedia({ forcedColors: "active" });
      assert.deepEqual(await fields.evaluateAll((nodes) => nodes.map((el) =>
        getComputedStyle(el).borderStyle)), ["solid", "dashed", "dashed", "solid"]);
    } finally {
      await page.close();
    }
  } else if (name === "calendar") {
    const page = await browser.newPage();
    try {
      await page.setContent(`<!doctype html><style>${scoped}</style><main style="--foreground: navy; --primary-foreground: maroon; --ring: white">${html}</main>`);
      const main = page.locator("main");
      const selected = main.locator("[data-date][aria-selected=true]");
      const controls = main.locator("[data-direction], select, [data-date]:enabled, [role=listbox]");
      assert.equal(await controls.count(), 5);
      for (const control of await controls.all()) {
        assert.deepEqual((await control.evaluate(hitGrid, false)).misses, []);
      }
      const motion = () => main.locator("[data-direction], select, [data-date], [style*=translateY]").evaluateAll((nodes) =>
        nodes.map((el) => getComputedStyle(el).transitionProperty !== "none"));
      assert.deepEqual(await motion(), Array(6).fill(true));
      await main.evaluate((el) => el.dataset.dxuiMotion = "off");
      assert.deepEqual(await motion(), Array(6).fill(false));
      await main.evaluate((el) => el.removeAttribute("data-dxui-motion"));
      await page.emulateMedia({ reducedMotion: "reduce" });
      assert.deepEqual(await motion(), Array(6).fill(false));
      assert.equal(await selected.evaluate((el) => getComputedStyle(el).color), "rgb(128, 0, 0)");
      for (const control of await controls.all()) {
        await page.keyboard.press("Tab");
        assert.ok(await control.evaluate((el) => el.matches(":focus-visible")));
        for (const [token, color] of [["", "rgb(0, 0, 128)"], ["green", "rgb(0, 128, 0)"]]) {
          await main.evaluate((el, value) => el.style.setProperty("--dxui-focus", value), token);
          assert.deepEqual(await control.evaluate((el) => {
            const s = getComputedStyle(el);
            return [s.outlineStyle, s.outlineWidth, s.outlineOffset, s.outlineColor];
          }), ["solid", "2px", "0px", color]);
        }
      }
      await page.emulateMedia({ forcedColors: "active" });
      assert.ok(await selected.evaluate((el) => getComputedStyle(el, "::before").backgroundColor === getComputedStyle(el).color));
    } finally {
      await page.close();
    }
  } else if (name === "sidebar") {
    const page = await browser.newPage();
    try {
      await page.setContent(`<!doctype html><style>${scoped}</style><main style="color: navy; --sidebar-foreground: navy; --sidebar-accent-foreground: maroon; --sidebar-ring: white">${html}</main>`);
      const main = page.locator("main");
      const trigger = main.locator("[aria-expanded]");
      const link = main.locator("a[href]");
      assert.deepEqual((await trigger.evaluate(hitGrid, false)).misses, []);
      const transitions = () => main.locator("aside,button,a[href]").evaluateAll((nodes) =>
        nodes.map((el) => getComputedStyle(el).transitionProperty !== "none"));
      assert.deepEqual(await transitions(), [true, true, true, true]);
      await main.evaluate((el) => el.dataset.dxuiMotion = "off");
      assert.deepEqual(await transitions(), [false, false, false, false]);
      await main.evaluate((el) => el.removeAttribute("data-dxui-motion"));
      await page.emulateMedia({ reducedMotion: "reduce" });
      assert.deepEqual(await transitions(), [false, false, false, false]);
      for (const control of [trigger, link, main.locator("aside button")]) {
        await page.keyboard.press("Tab");
        assert.ok(await control.evaluate((el) => el.matches(":focus-visible")));
        const ink = control === link ? "rgb(128, 0, 0)" : "rgb(0, 0, 128)";
        for (const [token, color] of [["", ink], ["green", "rgb(0, 128, 0)"]]) {
          await main.evaluate((el, value) => el.style.setProperty("--dxui-focus", value), token);
          assert.deepEqual(await control.evaluate((el) => {
            const s = getComputedStyle(el);
            return [s.outlineStyle, s.outlineWidth, s.outlineOffset, s.outlineColor];
          }), ["solid", "2px", "-2px", color]);
        }
      }
      await page.emulateMedia({ forcedColors: "active" });
      assert.ok(await link.evaluate((el) => getComputedStyle(el, "::before").backgroundColor !== getComputedStyle(el).backgroundColor));
    } finally {
      await page.close();
    }
  } else if (name === "menu") {
    const page = await browser.newPage();
    try {
      await page.setContent(`<!doctype html><style>${scoped}</style><main style="--foreground: navy; --accent-foreground: maroon; --ring: white">${html}</main>`);
      const main = page.locator("main");
      const group = main.locator("[aria-expanded]");
      const motion = () => group.evaluate((el) => [getComputedStyle(el), getComputedStyle(el, "::after")]
        .map((style) => style.transitionProperty !== "none"));
      assert.deepEqual(await motion(), [true, true]);
      await main.evaluate((el) => el.dataset.dxuiMotion = "off");
      assert.deepEqual(await motion(), [false, false]);
      await main.evaluate((el) => el.removeAttribute("data-dxui-motion"));
      await page.emulateMedia({ reducedMotion: "reduce" });
      assert.deepEqual(await motion(), [false, false]);
      const link = main.locator("a[href]");
      for (const [dir, side] of [["ltr", "left"], ["rtl", "right"]]) {
        await main.evaluate((el, dir) => el.dir = dir, dir);
        assert.equal(await link.evaluate((el, side) => getComputedStyle(el, "::before")[side], side), "4px");
      }
      const button = main.locator("button").first();
      for (const item of [link, button, group]) {
        const ink = item === link ? "rgb(128, 0, 0)" : "rgb(0, 0, 128)";
        await page.keyboard.press("Tab");
        assert.ok(await item.evaluate((el) => el.matches(":focus-visible")));
        for (const [token, color] of [["", ink], ["green", "rgb(0, 128, 0)"]]) {
          await main.evaluate((el, value) => el.style.setProperty("--dxui-focus", value), token);
          assert.deepEqual(await item.evaluate((el) => {
            const style = getComputedStyle(el);
            return [style.outlineStyle, style.outlineWidth, style.outlineOffset, style.outlineColor];
          }), ["solid", "2px", "-2px", color]);
        }
      }
      // Check the component without the example's compatibility classes.
      await page.emulateMedia({ forcedColors: "active" });
      const ink = await group.evaluate((el) => getComputedStyle(el).color);
      assert.equal(await link.evaluate((el) => getComputedStyle(el, "::before").backgroundColor), ink);
      assert.equal(await group.evaluate((el) => getComputedStyle(el, "::after").backgroundColor), ink);
    } finally {
      await page.close();
    }
  } else if (name === "rating") {
    const page = await browser.newPage();
    try {
      await page.setContent(`<!doctype html><style>${scoped}</style><main style="--foreground: navy; --ring: white">${html}</main>`);
      const main = page.locator("main");
      await page.keyboard.press("Tab");
      await checkRatingStars(main);
      assert.equal(await main.locator("input:disabled").count(), 2);
      await main.evaluate((el) => el.style.setProperty("--warning", "oklch(0.9 0.1 70)"));
      const fill = () => main.locator("input:checked").first().evaluate((el) => getComputedStyle(el).backgroundColor);
      assert.equal(await fill(), "oklch(0.55 0.1 70)");
      await main.evaluate((el) => { el.style.colorScheme = "dark"; });
      assert.equal(await fill(), "oklch(0.9 0.1 70)");
      const color = () => main.locator("label:focus-within").evaluate((el) => getComputedStyle(el).outlineColor);
      assert.equal(await color(), "rgb(0, 0, 128)");
      await main.evaluate((el) => el.style.setProperty("--dxui-focus", "green"));
      assert.equal(await color(), "rgb(0, 128, 0)");
    } finally {
      await page.close();
    }
  } else if (name === "stat") {
    const page = await browser.newPage({ viewport: { width: 320, height: 568 } });
    try {
      await page.setContent(`<!doctype html><style>${scoped}</style><main style="--card-foreground: navy; --ring: white">${html}</main>`);
      const list = page.locator("dl").first();
      await page.keyboard.press("Tab");
      assert.ok(await list.evaluate((el) => el.matches(":focus-visible") && el.scrollWidth > el.clientWidth));
      for (const [token, color] of [["", "rgb(0, 0, 128)"], ["green", "rgb(0, 128, 0)"]]) {
        await list.evaluate((el, value) => el.style.setProperty("--dxui-focus", value), token);
        assert.deepEqual(await list.evaluate((el) => {
          const style = getComputedStyle(el);
          return [style.outlineStyle, style.outlineWidth, style.outlineOffset, style.outlineColor];
        }), ["solid", "2px", "-4px", color]);
      }
      await page.emulateMedia({ forcedColors: "active" });
      assert.ok(await list.evaluate((el) => {
        const style = getComputedStyle(el);
        return style.outlineStyle === "solid" && style.outlineColor !== style.backgroundColor;
      }));
    } finally {
      await page.close();
    }
  } else if (name === "dock") {
    const page = await browser.newPage({ viewport: { width: 320, height: 568 } });
    try {
      // Simulate a home indicator with the real compiled height and padding rules.
      const css = scoped.replaceAll("env(safe-area-inset-bottom)", "34px");
      await page.setContent(`<!doctype html><style>${css}</style><main style="--foreground: navy; --ring: white; --primary: white">${html}</main>`);
      const nav = page.getByRole("navigation");
      const items = nav.locator("button, a");
      assert.equal((await nav.boundingBox()).height, 98);
      const marker = () => nav.getByRole("button").evaluate((el) => getComputedStyle(el, "::after").backgroundColor);
      assert.equal(await marker(), "rgb(0, 0, 128)");
      const motion = () => items.evaluateAll((nodes) => nodes.map((el) => getComputedStyle(el).transitionProperty !== "none"));
      assert.deepEqual(await motion(), [true, true, true, true]);
      await nav.evaluate((el) => el.dataset.dxuiMotion = "off");
      assert.deepEqual(await motion(), [false, false, false, false]);
      await nav.evaluate((el) => el.removeAttribute("data-dxui-motion"));
      await page.emulateMedia({ reducedMotion: "reduce" });
      assert.deepEqual(await motion(), [false, false, false, false]);
      for (const item of [nav.getByRole("button"), nav.getByRole("link", { name: "Search" })]) {
        await page.keyboard.press("Tab");
        assert.ok(await item.evaluate((el) => el.matches(":focus-visible")));
        const box = await item.boundingBox();
        assert.equal(box.y + box.height, 568 - 34);
        assert.equal((await item.locator("svg").boundingBox()).height, 20);
        assert.deepEqual((await item.evaluate(hitGrid, false)).misses, []);
        for (const [token, color] of [["", "rgb(0, 0, 128)"], ["green", "rgb(0, 128, 0)"]]) {
          await nav.evaluate((el, value) => el.style.setProperty("--dxui-focus", value), token);
          assert.deepEqual(await item.evaluate((el) => {
            const style = getComputedStyle(el);
            return [style.outlineStyle, style.outlineWidth, style.outlineColor];
          }), ["solid", "2px", color]);
        }
      }
      // Keep the measured 75 px label width independent of the host font.
      await nav.evaluate((el) => {
        document.documentElement.style.fontSize = "200%";
        el.querySelector("a:focus span").style.width = "75px";
      });
      assert.ok(await nav.locator("a:focus").evaluate((link) => {
        const box = link.getBoundingClientRect();
        const text = link.querySelector("span").getBoundingClientRect();
        const inset = -parseFloat(getComputedStyle(link).outlineOffset);
        return text.left >= box.left + inset && text.right <= box.right - inset;
      }), "The inset outline must leave Search readable at double text size");
      await page.emulateMedia({ forcedColors: "active" });
      assert.notEqual(await marker(), await nav.evaluate((el) => getComputedStyle(el).backgroundColor));
      assert.equal(await nav.locator("a:focus").evaluate((el) => getComputedStyle(el).outlineStyle), "solid");
    } finally {
      await page.close();
    }
  } else if (["toast", "sonner", "attachment"].includes(name)) {
    // Exercise the native controls without the examples' compatibility styles.
    const page = await browser.newPage({ viewport: { width: 320, height: 568 } });
    try {
      const foreground = name === "attachment" ? "--foreground" : "--popover-foreground";
      await page.setContent(`<!doctype html><style>${scoped}</style><main style="padding:44px; --radius:1rem; ${foreground}: navy; --ring: white">${html}</main>`);
      const main = page.locator("main");
      if (name !== "attachment") {
        const region = main.getByRole("region");
        assert.equal((await region.boundingBox()).x, 0);
        assert.ok(await region.evaluate((el) => {
          const { x, y } = el.getBoundingClientRect();
          return !el.contains(document.elementFromPoint(x + 2, y + 2));
        }));
        // Integer edges expose the last border pixel lost by an inset-0 hit area.
        await main.getByRole("status").evaluate((el) => el.style.padding = "16px");
      }
      const controls = main.locator(name === "attachment" ? "[data-state], button" : '[role="status"], button');
      const transitions = () => controls.evaluateAll((nodes) =>
        nodes.map((el) => getComputedStyle(el).transitionProperty !== "none"));
      assert.deepEqual(await transitions(), [true, true, true]);
      for (const button of await main.getByRole("button").all()) {
        await page.keyboard.press("Tab");
        assert.ok(await button.evaluate((el) => el.matches(":focus-visible")));
        assert.deepEqual((await button.evaluate(hitGrid, false)).misses, []);
        for (const [token, color] of [["", "rgb(0, 0, 128)"], ["green", "rgb(0, 128, 0)"]]) {
          await main.evaluate((el, value) => el.style.setProperty("--dxui-focus", value), token);
          const shadow = await button.evaluate((el) => getComputedStyle(el).boxShadow);
          assert.ok(shadow.includes(color), shadow);
        }
        await page.emulateMedia({ forcedColors: "active" });
        assert.deepEqual(await button.evaluate((el) => {
          const style = getComputedStyle(el);
          return [style.outlineStyle, style.outlineWidth];
        }), ["solid", "2px"]);
        await page.emulateMedia({ forcedColors: "none" });
      }
      await main.evaluate((el) => el.dataset.dxuiMotion = "off");
      assert.deepEqual(await transitions(), [false, false, false]);
      await main.evaluate((el) => el.removeAttribute("data-dxui-motion"));
      await page.emulateMedia({ reducedMotion: "reduce" });
      assert.deepEqual(await transitions(), [false, false, false]);
    } finally {
      await page.close();
    }
  } else if (["alert-dialog", "dialog", "drawer", "sheet"].includes(name)) {
    const page = await browser.newPage({ reducedMotion: "reduce" });
    try {
      await page.setContent(`<!doctype html><style>${scoped}</style><main style="--radius: 1rem; --foreground: navy; --ring: white">${html}</main>`);
      const panel = page.getByRole(name === "alert-dialog" ? "alertdialog" : "dialog");
      if (name !== "alert-dialog") {
        await page.setViewportSize({ width: 320, height: 568 });
        await page.locator("html").evaluate((el) => el.style.fontSize = "200%");
        const heading = await panel.getByRole("heading").boundingBox();
        const close = await panel.getByRole("button").boundingBox();
        assert.ok(heading.x + heading.width < close.x, "Close must leave the title readable");
        assert.ok(close.x - heading.x - heading.width <= 16, "Leave room for the title at double text size");
        assert.ok((await panel.locator("p").boundingBox()).width > heading.width);
        if (name === "sheet" || name === "drawer") {
          // WebKit's overlay scrollbar can intercept the last 17 px.
          assert.ok(320 - close.x - close.width >= 20);
        }
        if (name === "sheet") {
          // Sheet sets grid via :where only when Close is present.
          await panel.evaluate((el) => el.classList.add("flex"));
          assert.equal(await panel.evaluate((el) => getComputedStyle(el).display), "flex");
          await panel.evaluate((el) => el.classList.remove("flex"));
        }
        // A caller can put Close inside its own single-column grid.
        assert.equal(await panel.evaluate((el) => {
          const header = document.createElement("header");
          header.style.display = "grid";
          header.append(el.querySelector("h2"), el.querySelector("button"));
          el.prepend(header);
          return header.lastElementChild.getBoundingClientRect().top >=
            header.firstElementChild.getBoundingClientRect().bottom;
        }), true);
        await page.locator("html").evaluate((el) => el.style.fontSize = "");
      }
      await panel.press("Shift");
      assert.deepEqual(await panel.evaluate((el) => {
        const style = getComputedStyle(el);
        return [style.outlineWidth, style.outlineOffset, style.outlineColor];
      }), ["2px", "-4px", "rgb(0, 0, 128)"]);
      for (const button of await page.locator("button").all()) {
        assert.deepEqual((await button.evaluate(hitGrid, false)).misses, []);
        await button.press("Shift");
        for (const [token, color] of [["", "rgb(0, 0, 128)"], ["green", "rgb(0, 128, 0)"]]) {
          await page.locator("main").evaluate((el, value) => el.style.setProperty("--dxui-focus", value), token);
          const shadow = await button.evaluate((el) => getComputedStyle(el).boxShadow);
          assert.ok(shadow.includes(color), shadow);
        }
        if (name === "drawer") {
          // The site also supplies an outline for users of the published version.
          await page.emulateMedia({ forcedColors: "active" });
          assert.deepEqual(await button.evaluate((el) => {
            const style = getComputedStyle(el);
            return [style.outlineStyle, style.outlineWidth];
          }), ["solid", "2px"]);
        }
      }
    } finally {
      await page.close();
    }
  } else if (name === "color-picker") {
    const page = await browser.newPage({ reducedMotion: "reduce" });
    try {
      await page.setContent(`<!doctype html><style>${scoped}</style><main style="--radius: 1rem; --foreground: navy; --ring: white">${html}</main>`);
      const swatch = page.locator("button").first();
      const fields = page.locator("input[type=text]");
      for (const button of await page.locator("button").all()) {
        assert.deepEqual((await button.evaluate(hitGrid)).misses, []);
      }
      for (const [token, color] of [["", "rgb(0, 0, 128)"], ["green", "rgb(0, 128, 0)"]]) {
        await page.locator("main").evaluate((el, value) => el.style.setProperty("--dxui-focus", value), token);
        for (const control of [swatch, fields.first()]) {
          await control.press("Shift");
          const shadow = await control.evaluate((el) => getComputedStyle(el.closest("button, div")).boxShadow);
          assert.ok(shadow.includes(color), shadow);
        }
      }
      await fields.last().focus();
      assert.ok(await fields.last().evaluate((el) => {
        const row = getComputedStyle(el.parentElement);
        return row.boxShadow.includes(row.borderColor);
      }));
      await page.emulateMedia({ forcedColors: "active", colorScheme: "dark" });
      const dots = page.locator("button span");
      const colors = await dots.evaluateAll((nodes) => nodes.map((dot) =>
        [getComputedStyle(dot).backgroundColor, getComputedStyle(dot).outlineStyle]));
      assert.deepEqual(colors, [["rgb(255, 255, 255)", "solid"], ["rgb(0, 0, 0)", "none"]]);
    } finally {
      await page.close();
    }
  } else if (name === "number-input") {
    const page = await browser.newPage({ reducedMotion: "reduce" });
    try {
      await page.setContent(`<style>${scoped}</style><main style="--foreground: navy; --ring: white">${html}</main>`);
      const rows = page.locator("main > div");
      const shadow = (row) => row.evaluate((el) => getComputedStyle(el).boxShadow);
      await page.keyboard.press("Tab");
      assert.ok((await shadow(rows.first())).includes("rgb(0, 0, 128)"));
      await page.locator("main").evaluate((el) => el.style.setProperty("--dxui-focus", "green"));
      assert.ok((await shadow(rows.first())).includes("rgb(0, 128, 0)"));
      await page.keyboard.press("Tab");
      const invalid = await rows.last().evaluate((el) => getComputedStyle(el).borderColor);
      assert.ok((await shadow(rows.last())).includes(invalid));
      await page.emulateMedia({ forcedColors: "active" });
      assert.equal(await rows.last().evaluate((el) => getComputedStyle(el).outlineStyle), "solid");
    } finally {
      await page.close();
    }
  } else if (name === "panels") {
    await checkPanels(scoped, html);
  } else if (mixed) {
    assert.ok(html.includes("Sign in"));
    assert.ok(actual.some((style) => style.display === "grid"));
  } else {
    assert.ok(selected.some((node) => node.position === "fixed" && node.borderRadius === "20px"));
    assert.equal(html.match(/role="dialog"/g)?.length, 2);
    assert.ok(html.includes("March") && html.includes('aria-pressed="true"'));
    assert.ok(actual.some((style) => style.position === "fixed"));
    const swap = actual.findIndex((style) => style.perspective === "600px");
    assert.equal(actual[swap].minHeight, "44px");
    // Calendar also supplies min-h-11. Give this temporary helper a
    // unique utility so another selected component cannot mask its loss.
    const helper = join(vendor, "crates/dioxus-shadcn/src/density.rs");
    const source = readFileSync(helper, "utf8");
    const probe = async () => (await styles(await compilePreviewCss(input, root),
      '<button class="min-h-[47px]"></button>'))[0].minHeight;
    writeFileSync(helper, source + "\n// min-h-[47px]\n");
    assert.equal(await probe(), "47px", "scoped scan missed the density helper");
    writeFileSync(input, current.replace(/^@source .*\/density\.rs";\n/m, ""));
    assert.notEqual(await probe(), "47px", "automatic scan masked a missing helper");
    writeFileSync(input, current);
    writeFileSync(helper, source);
    assert.ok(scoped.includes(".rotate-90 {"));
  }
  console.log(name, actual.length, "elements, CSS gzip", size(broad), "broad,", size(scoped), "scoped");
}

const vendor = join(root, "vendor");
try {
  mkdirSync(join(root, "src"));
  copyFileSync("Cargo.lock", join(root, "Cargo.lock"));
  symlinkSync(resolve("node_modules"), join(root, "node_modules"), "junction");
  // Exercise auto-discovery of an actual in-tree path dependency.
  for (const name of ["dioxus-shadcn", "dioxus-shadcn-core", "dioxus-shadcn-primitives"]) {
    cpSync(join("crates", name), join(vendor, "crates", name), { recursive: true });
  }
  const manifest = readFileSync("Cargo.toml", "utf8").replace(/members = \[[^\]]+\]/, 'members = ["crates/*"]');
  writeFileSync(join(vendor, "Cargo.toml"), manifest);
  await compare("button", ["button"], button);
  // A newly enabled Dialog builds with stale CSS until the scoped
  // directives include dialog.rs. Test a write without calling init.
  const app = join(root, "Cargo.toml");
  const original = readFileSync(input, "utf8");
  const buttonOnly = readFileSync(app, "utf8");
  const hasDialog = async () => (await compilePreviewCss(input, root)).includes(".overscroll-contain {");
  writeFileSync(app, buttonOnly.replace('["button"]', '["button", "dialog"]'));
  resolveApp();
  assert.equal(await hasDialog(), false);
  run(cli, "theme", "add", "nord");
  assert.equal(await hasDialog(), true, "theme add left the Dialog scan stale");
  writeFileSync(app, buttonOnly);
  resolveApp();
  run(cli, "theme", "add", "nord");
  assert.equal(await hasDialog(), false, "removed Dialog still scanned");
  writeFileSync(input, original);
  await compare("date-pickers", ["date-picker", "date-time-picker"], `
    DensityProvider { density: UiDensity::Touch,
      DatePicker { default_open: true,
        DatePickerTrigger { class: "w-11 px-0", "Day" }
        DatePickerInput { invalid: true }
        DatePickerContent { "Calendar" }
      }
      DateTimePicker { default_open: true,
        DateTimePickerTrigger { invalid: true, class: "w-11 px-0", "Time" }
        DateTimePickerInput {}
        DateTimePickerContent { "Meeting" }
      }
    }
  `);
  await compare("calendar", ["calendar"], `
    DensityProvider { density: UiDensity::Touch,
      Calendar {
        CalendarHeader {
          CalendarNavButton { "‹" }
          CalendarSelect { option { "2026" } }
        }
        CalendarGrid {
          CalendarRow {
            CalendarDay { date: CalendarDate::unchecked(2026, 10, 15), selected: true, outside_month: true, "15" }
            CalendarDay { date: CalendarDate::unchecked(2026, 10, 16), today: true, "16" }
            CalendarDay { date: CalendarDate::unchecked(2026, 10, 17), disabled: true, "17" }
          }
        }
        CalendarWheelColumn { label: "Day", items: vec!["15".into(), "16".into()], selected_index: 0 }
      }
    }
  `);
  await compare("sidebar", ["sidebar"], `
    DensityProvider { density: UiDensity::Touch,
      SidebarProvider {
        SidebarTrigger { "UI" }
        Sidebar {
          SidebarContent {
            SidebarItem { active: true, href: "/docs", "Setup" }
            SidebarItem { disabled: true, href: "/old", "Disabled" }
            SidebarItem { onclick: move |_| {}, "Themes" }
          }
        }
      }
    }
  `);
  await compare("menu", ["menu"], `
    Menu {
      MenuItem { active: true, href: "/docs", "Setup" }
      MenuItem { onclick: move |_| {}, "Themes" }
      MenuItem { disabled: true, href: "/old", "Disabled" }
      MenuGroup { label: rsx! { "UI kit" }, default_open: true, MenuItem { "Button" } }
    }
  `);
  await compare("rating", ["rating"], `
    Rating { "aria-label": "Score", value: 3 }
    Rating { value: 4, read_only: true, size: RatingSize::Sm }
    Rating { "aria-label": "Disabled", value: 1, max: 2, disabled: true }
  `);
  await compare("stat", ["stat"], `
    StatGroup { "aria-label": "Metrics",
      for title in ["Sales", "Subscribers", "Cancellations"] {
        Stat { StatTitle { "{title}" } StatValue { "100" } }
      }
    }
    StatGroup { orientation: StatGroupOrientation::Vertical,
      Stat { StatTitle { "Sales" } StatValue { "100" } }
    }
  `);
  await compare("dock", ["dock"], `
    Dock { "aria-label": "Main",
      DockItem { active: true, svg { "aria-hidden": "true" } DockLabel { "Home" } }
      DockItem { href: "#search", svg { "aria-hidden": "true" } DockLabel { "Search" } }
      DockItem { href: "#inbox", svg { "aria-hidden": "true" } DockLabel { "Inbox" } }
      DockItem { href: "#profile", svg { "aria-hidden": "true" } DockLabel { "Profile" } }
    }
  `);
  await compare("attachment", ["attachment"], `
    DensityProvider { density: UiDensity::Touch,
      AttachmentGroup {
        Attachment { state: AttachmentState::Error,
          AttachmentContent {
            AttachmentTitle { "report.pdf" }
            AttachmentDescription { "Upload failed" }
          }
          AttachmentActions { AttachmentAction { "×" } }
        }
      }
      AttachmentTrigger { "+" }
    }
  `);
  await compare("toast", ["toast"], `
    DensityProvider { density: UiDensity::Touch,
      ToastViewport {
        ToastRoot { duration_ms: 0,
          ToastTitle { "Message archived" }
          ToastDescription { "Find it in the archive." }
          ToastAction { "Undo" }
          ToastClose { "×" }
        }
      }
    }
  `);
  await compare("sonner", ["sonner"], `
    DensityProvider { density: UiDensity::Touch,
      SonnerViewport { placement: SonnerPlacement::TopCenter,
        SonnerToast { duration_ms: 0,
          SonnerContent {
            SonnerTitle { "Deploy failed" }
            SonnerDescription { "No response." }
          }
          SonnerAction { "X" }
          SonnerClose { "×" }
        }
      }
    }
  `);
  await compare("drawer", ["drawer"], `
    DensityProvider { density: UiDensity::Touch,
      Drawer { default_open: true,
        DrawerContent {
          DrawerTitle { "A long project name" }
          DrawerDescription { "Edit" }
          DrawerClose { "X" }
        }
      }
    }
  `);
  await compare("sheet", ["sheet"], `
    DensityProvider { density: UiDensity::Touch,
      Sheet { default_open: true,
        SheetContent {
          SheetTitle { "A long project name" }
          SheetDescription { "Edit" }
          SheetClose { "X" }
        }
      }
    }
  `);
  await compare("dialog", ["dialog"], `
    DensityProvider { density: UiDensity::Touch,
      Dialog { default_open: true,
        DialogContent {
          DialogTitle { "A long project name" }
          DialogDescription { "Edit" }
          DialogClose { "X" }
        }
      }
    }
  `);
  await compare("alert-dialog", ["alert-dialog"], `
    DensityProvider { density: UiDensity::Touch,
      AlertDialog { default_open: true,
        AlertDialogContent {
          AlertDialogTitle { "Confirm" }
          AlertDialogFooter {
            AlertDialogCancel { "No" }
            AlertDialogAction { "OK" }
          }
        }
      }
    }
  `);
  await compare("input-group", ["input-group"], `InputGroup {
    InputGroupAddon { "@" }
    InputGroupControl { input { class: "h-11 w-full" } }
    InputGroupAction { "Clear" }
  }`);
  await compare("color-picker", ["color-picker"], `
    DensityProvider { density: UiDensity::Touch,
      ColorSwatch { color: "#FFF", selected: true, "aria-label": "White" }
      ColorSwatch { color: "#000", "aria-label": "Black" }
    }
    ColorPicker { value: "#ABC" }
    ColorPicker { value: "#XYZ", size: ColorPickerSize::Sm }
  `);
  await compare("number-input", ["number-input"], `
    NumberInput { value: 1.0 }
    NumberInput { value: 2.0, size: NumberInputSize::Sm, invalid: true }
  `);
  await compare("fields", ["input", "native-select", "textarea", "select", "combobox"], fields);
  await compare("file-and-tag-inputs", ["file-input", "tags-input"], `
    FileInput {}
    FileInput { invalid: true }
    TagsInput { tags: vec![] }
    TagsInput { tags: vec![], invalid: true }
  `);
  await compare("input-otp", ["input-otp"], `
    for (disabled, invalid) in [(false, false), (true, false), (false, true)] {
      InputOtp { length: 1, disabled, invalid,
        InputOtpSlot { index: 0 }
        InputOtpHiddenInput { "aria-label": "Code" }
      }
    }
  `);
  await compare("command", ["command"], `Command { CommandInput {} CommandList {} }`);
  await compare("breadcrumb", ["breadcrumb"], `
    Breadcrumb {
      BreadcrumbList {
        BreadcrumbItem { BreadcrumbLink { href: "/", "Home" } }
        BreadcrumbItem { BreadcrumbLink { href: "/files", current: true, "Files" } }
      }
    }
  `);
  await compare("hover-card", ["hover-card"], `
    HoverCard { default_open: true, HoverCardContent { "Profile" } }
  `);
  await compare("panels", ["dropdown", "context-menu", "menubar", "select", "combobox", "date-picker",
    "date-time-picker", "hover-card", "popover", "alert-dialog", "drawer", "sheet"], panels);
  await compare("interactive", ["dialog", "swap", "date-picker"], interactive);
  await compare("mixed", ["button"], button + " LoginBlock {}");
  // A path upgrade must replace old paths, even with an existing copy.
  const library = join(vendor, "crates/dioxus-shadcn");
  const updated = join(vendor, "crates/ui-next");
  cpSync(library, updated, { recursive: true });
  writeFileSync(join(updated, "Cargo.toml"), readFileSync(join(updated, "Cargo.toml"), "utf8")
    .replace("version.workspace = true", 'version = "0.11.1"'));
  const manifestPath = join(root, "Cargo.toml");
  writeFileSync(manifestPath, readFileSync(manifestPath, "utf8").replace("crates/dioxus-shadcn", "crates/ui-next"));
  resolveApp();
  const report = run(cli, "init", "--crate", "--scoped");
  const upgraded = readFileSync(input, "utf8");
  assert.ok(report.includes("0.11.1") && upgraded.includes("/ui-next/src/button.rs") && !upgraded.includes("/dioxus-shadcn/src"));
} finally {
  await browser.close();
  rmSync(root, { recursive: true, force: true });
}
