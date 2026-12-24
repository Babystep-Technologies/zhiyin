// The header: the alpha bar and the logo's link to the homepage.
import { expect, test } from "@playwright/test";

const open = async (page) => {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
};

test("the logo links to the homepage, and the alpha bar shows", async ({ page }) => {
  await open(page);
  await expect(page.locator("h1 a")).toHaveAttribute("href", "https://zhiyin-lang.org/");
  await expect(page.locator(".alpha")).toContainText("Zhiyin is in alpha");
});

test("text you wrote can be brought back after leaving the page", async ({ page }) => {
  await open(page);
  await page.locator("#source").fill("melody: C4/4 C C C");
  await page.reload();
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
  await page.locator("#tune-mine").click();
  await expect(page.locator("#source")).toHaveValue("melody: C4/4 C C C");
});
