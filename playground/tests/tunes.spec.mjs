// "Try this music": the stepper above the editor.
import { expect, test } from "@playwright/test";
import { TUNES } from "../src/tunes.mjs";

test.beforeEach(async ({ page }) => {
  await page.goto("/");
  await page.waitForSelector('body[data-ready="true"]');
});

test("every tune compiles with no problems", async ({ page }) => {
  for (const tune of TUNES) {
    const out = await page.evaluate((t) => { const o = window.zhiyinPlayground.compile(t); return { diagnostics: o.diagnostics, score: o.musicxml !== null }; }, tune.text);
    expect(out, tune.name).toEqual({ diagnostics: [], score: true });
  }
});

test("the page opens with a tune, and the arrows step and wrap around", async ({ page }) => {
  await expect(page.locator("#tune-name")).toHaveText(TUNES[0].name);
  await expect(page.locator("#source")).toHaveValue(TUNES[0].text);
  await page.locator("#tune-next").click();
  await expect(page.locator("#source")).toHaveValue(TUNES[1].text);
  await page.locator("#tune-prev").click();
  await page.locator("#tune-prev").click();
  await expect(page.locator("#tune-name")).toHaveText(TUNES.at(-1).name);
  await expect(page.locator("#play")).toBeEnabled();
});

test("your own text comes back after stepping to a tune or trying an example", async ({ page }) => {
  await page.locator("#source").fill("melody: C4/4 C C C");
  await expect(page.locator("#tune-name")).toHaveText("Your version");
  await expect(page.locator("#tune-mine")).toBeHidden();
  await page.locator("#tune-next").click();
  await page.locator("#tune-next").click();
  await page.locator("#tune-mine").click();
  await expect(page.locator("#source")).toHaveValue("melody: C4/4 C C C");
  await page.locator("#whats-new-button").click();
  await page.locator("#whats-new .try").first().click();
  await page.locator("#tune-mine").click();
  await expect(page.locator("#source")).toHaveValue("melody: C4/4 C C C");
});
