// Follow is on unless the person turns it off (asked for by Marshall on 2026-12-27): writing or
// scrolling with no music playing does not touch it, and it is back when the music stops.
import { expect, test } from "@playwright/test";

test("Follow is on by default, and stays on while a text is written", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
  const follow = page.locator("#follow");
  await expect(follow).toHaveAttribute("aria-checked", "true");
  await page.locator("#source").click();
  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.type("tempo 60\nmelody: C4/4 D E F | G/1");
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
  await page.mouse.move(900, 300);
  await page.mouse.wheel(0, 200);
  await page.evaluate(() => new Promise((done) => setTimeout(done, 100)));
  await expect(follow).toHaveAttribute("aria-checked", "true");

  await page.locator("#play").click();
  await page.waitForFunction(() => window.zhiyinPlayground.player.playing, null, { timeout: 30_000 });
  await expect(follow).toHaveAttribute("aria-checked", "true");
  await page.mouse.move(900, 300);
  await page.mouse.wheel(0, -200); // while it plays, this puts it aside
  await expect(follow).toHaveAttribute("aria-checked", "false");
  await page.locator("#play").click();
  await expect(follow).toHaveAttribute("aria-checked", "true");
});
