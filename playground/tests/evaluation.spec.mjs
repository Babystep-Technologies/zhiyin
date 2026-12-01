// Contract 0.1, section 6, "Playground browser tests": P8-P10 (F17, from the
// evaluation's findings E02, E21, E11 and E12; approved in Q10).
import { test, expect } from "@playwright/test";

async function open(page, url = "/") {
  await page.goto(url);
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
}

// Records the address each press of a link would open, without leaving the page.
async function watchLinks(page) {
  await page.evaluate(() => {
    window.__opened = [];
    document.addEventListener("click", (e) => {
      const a = e.target.closest("a");
      if (a && !e.defaultPrevented) {
        window.__opened.push(a.href);
        e.preventDefault();
      }
    });
  });
}

// The source a share link opens, read by opening it in a new page.
async function sourceOf(context, link) {
  const page = await context.newPage();
  await open(page, link);
  const text = await page.locator("#source").inputValue();
  await page.close();
  return text;
}

async function feedbackLink(page) {
  const before = await page.evaluate(() => window.__opened.length);
  await page.locator("#feedback").click();
  await expect.poll(() => page.evaluate(() => window.__opened.length)).toBe(before + 1);
  const mail = new URL(await page.evaluate(() => window.__opened.at(-1)));
  expect(mail.protocol).toBe("mailto:");
  const body = mail.searchParams.get("body") ?? "";
  const link = body.match(/https?:\/\/\S+/)?.[0];
  expect(link, `a share link in the body: ${body}`).toBeTruthy();
  return link;
}

test("P8: Feedback always links the text on screen; after Share the address bar follows edits", async ({ page, context }) => {
  await open(page);
  await watchLinks(page);

  await page.locator("#source").fill("melody: C4/4 D E F");
  await expect(page.locator("#score svg g.note")).toHaveCount(4);
  expect(await sourceOf(context, await feedbackLink(page))).toBe("melody: C4/4 D E F");

  await page.locator("#source").fill("melody: G4/1");
  await expect(page.locator("#score svg g.note")).toHaveCount(1);
  expect(await sourceOf(context, await feedbackLink(page))).toBe("melody: G4/1");

  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await page.locator("#share").click();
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
