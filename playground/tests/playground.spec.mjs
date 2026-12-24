// Contract 0.1, section 6, "Playground browser tests": P1-P3 (F13).
//
// The tests read the page the way a person does (text in, score and error panel
// out) and read note durations from Verovio's own model (MEI), not from the app.
import { test, expect } from "@playwright/test";

const notes = (page) => page.locator("#score svg g.note");
const durations = (page) =>
  page.evaluate(() =>
    [...window.zhiyinPlayground.toolkit.getMEI().matchAll(/<note [^>]*\bdur="(\d+)"/g)].map((m) => m[1]),
  );

test.describe.configure({ mode: "serial" });

let page;
test.beforeAll(async ({ browser }) => {
  page = await browser.newPage();
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
});
test.afterAll(async () => page.close());

test("P1: typing a melody shows four quarter notes within 1 second", async () => {
  await page.locator("#source").fill(""); // the page opens with a tune
  await page.locator("#source").click();
  await page.locator("#source").pressSequentially("melody: C4/4 D E F");
  const typed = Date.now();
  await expect(notes(page)).toHaveCount(4, { timeout: 1_000 });
  expect(Date.now() - typed).toBeLessThanOrEqual(1_000);
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
  expect(await durations(page)).toEqual(["4", "4", "4", "4"]);
  await expect(page.locator("#diagnostics li")).toHaveCount(0);
});

test("P2: an error shows E0402 with its line, and the previous score stays", async () => {
  const before = await page.locator("#score").evaluate((el) => el.innerHTML);
  await page.locator("#source").press("End");
  await page.locator("#source").pressSequentially("/2");
  await expect(page.locator("#source")).toHaveValue("melody: C4/4 D E F/2");
  const item = page.locator('#diagnostics li[data-code="E0402"]');
  await expect(item).toHaveCount(1);
  await expect(item).toHaveAttribute("data-line", "1");
  await expect(item).toContainText("E0402");
  await expect(item).toContainText("line 1");
  await expect(page.locator("#score")).toHaveAttribute("data-state", "stale");
  expect(await page.locator("#score").evaluate((el) => el.innerHTML)).toBe(before);
  await expect(notes(page)).toHaveCount(4);
});

test("P3: fixing it clears the error and updates the score", async () => {
  await page.locator("#source").press("Backspace");
  await page.locator("#source").press("Backspace");
  await expect(page.locator("#source")).toHaveValue("melody: C4/4 D E F");
  await expect(page.locator("#diagnostics li")).toHaveCount(0);
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
  await expect(notes(page)).toHaveCount(4);
  expect(await durations(page)).toEqual(["4", "4", "4", "4"]);
});
