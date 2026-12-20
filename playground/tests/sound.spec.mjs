// Contract 0.5, Revision 1, section 6: P27-P29, the sound of the playground (F45).
import { test, expect } from "@playwright/test";

async function open(page) {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
}

const rmsOf = (left, from, to) => {
  const w = left.slice(Math.round(from * 44100), Math.round(to * 44100));
  return Math.sqrt(w.reduce((a, x) => a + x * x, 0) / w.length);
};

test("P27: the rendered sound has loud notes and a quiet rest", async ({ page }) => {
  await open(page);
  const { left } = await page.evaluate(() => window.zhiyinPlayground.renderSound("melody: C4/4 r D E"));
  for (const [a, b] of [[0.05, 0.15], [1.05, 1.15], [1.55, 1.65]]) {
    expect(rmsOf(left, a, b), `loud at ${a}`).toBeGreaterThanOrEqual(0.003);
  }
  expect(rmsOf(left, 0.8, 0.9), "quiet in the rest").toBeLessThan(0.002);
});

test("P28: the first Play shows loading and downloads once; the second does not", async ({ page }) => {
  let downloads = 0;
  await page.route("**/sounds/GeneralUser-GS.sf2", async (route) => {
    downloads++;
    await new Promise((r) => setTimeout(r, 400));
    await route.continue();
  });
  await open(page);
  await page.locator("#source").fill("melody: C4/4 D E F");
  await expect(page.locator("#score svg g.note")).toHaveCount(4);
  await page.evaluate(() => {
    window.__states = [];
    new MutationObserver(() => window.__states.push(document.getElementById("play").dataset.state)).observe(
      document.getElementById("play"),
      { attributes: true, attributeFilter: ["data-state"] },
    );
  });

  await page.locator("#play").click();
  await expect(page.locator("#play")).toHaveAttribute("data-state", "loading");
  await expect(page.locator("#play")).toContainText("32 MB");
  await expect(page.locator("#play")).toHaveAttribute("data-state", "playing", { timeout: 30_000 });
  await page.locator("#play").click();
  await expect(page.locator("#play")).toHaveAttribute("data-state", "idle");

  await page.evaluate(() => (window.__states = []));
  await page.locator("#play").click();
  await expect(page.locator("#play")).toHaveAttribute("data-state", "playing", { timeout: 30_000 });
  expect(await page.evaluate(() => window.__states)).not.toContain("loading");
  await page.locator("#play").click();
  expect(downloads).toBe(1);
});

test("P29: a violin and a piano are both heard, and they sound different", async ({ page }) => {
  await open(page);
  const violin = await page.evaluate(() => window.zhiyinPlayground.renderSound("part vn violin\nvn: C4/1"));
  const piano = await page.evaluate(() => window.zhiyinPlayground.renderSound("part pno piano\npno.rh: C4/1\npno.lh: R"));
  expect(rmsOf(violin.left, 0.05, 0.15)).toBeGreaterThanOrEqual(0.003);
  expect(rmsOf(piano.left, 0.05, 0.15)).toBeGreaterThanOrEqual(0.003);
  expect(violin.left).not.toEqual(piano.left);
});
