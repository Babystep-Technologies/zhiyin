// Spotlight: marks never outlive the tune they belong to.
import { expect, test } from "@playwright/test";

const open = async (page) => {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
};

test("another tune, or an example, takes the marks away at once", async ({ page }) => {
  await open(page);
  const anyMark = "#source-marks mark, #score .sounding, #score .halo";
  // Each step really plays, so that changing the tune stops the player as it does for a person.
  const play = async () => {
    await page.locator("#play").click();
    await expect(page.locator("#source-marks mark")).not.toHaveCount(0, { timeout: 30_000 });
  };
  await play();
  await page.locator("#tune-next").click();
  await expect(page.locator(anyMark)).toHaveCount(0);
  await play();
  await page.locator("#tune-prev").click();
  await expect(page.locator(anyMark)).toHaveCount(0);
  await play();
  await page.locator("#whats-new-button").click();
  await page.locator("#whats-new button.try").first().click();
  await expect(page.locator(anyMark)).toHaveCount(0);
});
