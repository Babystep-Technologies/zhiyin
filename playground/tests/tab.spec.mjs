// Tab in the source box (playground only; asked for by Marshall on 2026-12-25).
import { expect, test } from "@playwright/test";

const open = async (page, text) => {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
  await page.locator("#source").fill(text);
};
const select = (page, from, to) => page.locator("#source").evaluate((e, [from, to]) => {
  e.focus();
  e.setSelectionRange(from, to);
}, [from, to]);
const state = (page) => page.locator("#source").evaluate((e) => [e.value, e.selectionStart, e.selectionEnd]);

test("Tab writes two spaces at the cursor, stays in the box, and can be undone", async ({ page }) => {
  await open(page, "block 1 {\nmelody: C4/1\n}");
  await select(page, 10, 10);
  await page.keyboard.press("Tab");
  expect(await state(page)).toEqual(["block 1 {\n  melody: C4/1\n}", 12, 12]);
  await expect(page.locator("#source")).toBeFocused();
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
  await expect(page.locator("#score g.note")).toHaveCount(1);
  await page.keyboard.press("ControlOrMeta+z");
  expect((await state(page))[0]).toBe("block 1 {\nmelody: C4/1\n}");
});

test("with several lines selected, Tab indents them all and Shift+Tab takes it back", async ({ page }) => {
  const text = "time 3/4\n\nmelody: C4/4 D E\n// end";
  await open(page, text);
  await select(page, 0, text.indexOf("// end")); // reaches the last line's start only
  await page.keyboard.press("Tab");
  const indented = "  time 3/4\n\n  melody: C4/4 D E\n// end";
  expect(await state(page)).toEqual([indented, 0, indented.indexOf("// end")]);
  await page.keyboard.press("Shift+Tab");
  expect(await state(page)).toEqual([text, 0, text.indexOf("// end")]);
  await page.keyboard.press("Shift+Tab"); // nothing left to take
  expect((await state(page))[0]).toBe(text);
});

test("Shift+Tab takes at most two spaces from the cursor's line and keeps the cursor's place", async ({ page }) => {
  await open(page, "a\n   melody: C4/1");
  await select(page, 8, 8);
  await page.keyboard.press("Shift+Tab");
  expect(await state(page)).toEqual(["a\n melody: C4/1", 6, 6]);
  await select(page, 2, 2);
  await page.keyboard.press("Shift+Tab");
  expect(await state(page)).toEqual(["a\nmelody: C4/1", 2, 2]);
});

test("after Escape, Tab leaves the box", async ({ page }) => {
  await open(page, "melody: C4/1");
  await page.locator("#source").focus();
  await page.keyboard.press("Escape");
  await page.keyboard.press("Tab");
  await expect(page.locator("#source")).not.toBeFocused();
  await expect(page.locator("#source")).toHaveValue("melody: C4/1");
});
