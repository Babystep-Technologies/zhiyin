// "Try this music" has a complete piece for each solo instrument.
import { expect, test } from "@playwright/test";
import { TUNES } from "../src/tunes.mjs";

test("there is a complete piece for piano, violin, cello and guitar", async ({ page }) => {
  await page.goto("/");
  await page.waitForSelector('body[data-ready="true"]');
  for (const instrument of ["piano", "violin", "cello", "guitar"]) {
    const alone = TUNES.filter((t) => (t.text.match(/^part /gm) ?? []).length === 1 && new RegExp(`^part \\w+ ${instrument}$`, "m").test(t.text));
    const bars = await page.evaluate((texts) => texts.map((t) => window.zhiyinPlayground.compile(t).musicxml.match(/<measure /g).length), alone.map((t) => t.text));
    expect(Math.max(0, ...bars), instrument).toBeGreaterThanOrEqual(20);
  }
});

test("the arrows open every piece, and each one is drawn to its last bar", async ({ page }) => {
  await page.goto("/");
  await page.waitForSelector('body[data-ready="true"]');
  for (const tune of TUNES) {
    await expect(page.locator("#tune-name")).toHaveText(tune.name);
    const bars = await page.evaluate((t) => window.zhiyinPlayground.compile(t).musicxml.split("</part>")[0].match(/<measure /g).length, tune.text);
    await expect(page.locator("#score g.measure")).toHaveCount(bars, { timeout: 15_000 });
    await page.locator("#tune-next").click();
  }
});
