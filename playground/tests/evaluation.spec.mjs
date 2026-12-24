// Contract 0.1, section 6, "Playground browser tests": P8-P10 (F17, from the
// evaluation's findings E02, E21, E11 and E12; approved in Q10). P8 lost its Feedback
// half in 0.2 (F22, Q2): the playground collects no feedback.
import { test, expect } from "@playwright/test";

async function open(page, url = "/") {
  await page.goto(url);
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
}

// The source a share link opens, read by opening it in a new page.
async function sourceOf(context, link) {
  const page = await context.newPage();
  await open(page, link);
  const text = await page.locator("#source").inputValue();
  await page.close();
  return text;
}

test("P8: after Share the address bar follows later edits", async ({ page, context }) => {
  await open(page);
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await page.locator("#source").fill("melody: G4/1");
  await expect(page.locator("#score svg g.note")).toHaveCount(1);
  await page.locator("#share").dispatchEvent("click"); // Share is hidden for now
  await page.locator("#source").fill("melody: A4/2 B");
  await expect(page.locator("#score svg g.note")).toHaveCount(2);
  await expect.poll(async () => sourceOf(context, page.url())).toBe("melody: A4/2 B");
});

test("P9: clicking a problem after an emoji puts the cursor at the problem", async ({ page }) => {
  await open(page);
  await page.locator("#source").fill("melody: C4/4 D E F 🎵 x");
  const item = page.locator('#diagnostics li[data-code="E0206"]');
  await expect(item).toHaveCount(1);
  await item.click();
  const after = await page.locator("#source").evaluate((t) => t.value.slice(t.selectionStart));
  expect(after.startsWith("x"), `text after the cursor: ${JSON.stringify(after)}`).toBe(true);
});

test("P10: What's new fits a phone screen", async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 740 });
  await open(page);
  await page.locator("#whats-new-button").click();
  const dialog = page.locator("#whats-new");
  await expect(dialog).toBeVisible();
  const sizes = await dialog.evaluate((d) => ({ scroll: d.scrollWidth, client: d.clientWidth }));
  expect(sizes.scroll, "the dialog scrolls sideways").toBeLessThanOrEqual(sizes.client);
  const box = await dialog.boundingBox();
  for (const button of await dialog.locator("button.try").all()) {
    const b = await button.boundingBox();
    expect(b.x, "Try it starts inside the dialog").toBeGreaterThanOrEqual(box.x);
    expect(b.x + b.width, "Try it ends inside the dialog").toBeLessThanOrEqual(box.x + box.width);
  }
});
