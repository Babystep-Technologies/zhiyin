// The source box uses the height of the window (asked for by Marshall on 2026-12-27), and the first
// problem is still in view above the player.
import { expect, test } from "@playwright/test";

for (const height of [720, 1000]) {
  test(`in a window ${height} high, the source is tall and a problem is in view`, async ({ page }) => {
    await page.setViewportSize({ width: 1280, height });
    await page.goto("/");
    await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
    await page.locator("#source").fill("melody: C4/3");
    const problem = page.locator("#diagnostics li").first();
    await expect(problem).toContainText("E0103");
    const source = await page.locator("#source").boundingBox();
    expect(source.height).toBeGreaterThan(height * 0.45);
    const player = await page.locator("#player").boundingBox();
    const box = await problem.boundingBox();
    expect(box.y).toBeLessThan(player.y - 20);
  });
}
