// Contract 0.1, section 6, "Playground browser tests": P5-P7 (F15).
import { test, expect } from "@playwright/test";

const SOURCE = 'title "Shared"\ntime 3/4\nmelody: G4/4 A B | C5/2.';

async function open(page, url = "/") {
  await page.goto(url);
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
}

async function typeAndShare(page, context) {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await open(page);
  await page.locator("#source").fill(SOURCE);
  await expect(page.locator("#score svg g.note")).toHaveCount(4);
  await page.locator("#share").click();
  await expect(page.locator("#share-status")).toContainText("copied");
  return page.evaluate(() => navigator.clipboard.readText());
}

test("P5: a copied share link opens the same source in a new page", async ({ page, context }) => {
  const link = await typeAndShare(page, context);
  expect(link).toContain("/v0.1/#");

  const other = await context.newPage();
  await open(other, link);
  await expect(other.locator("#source")).toHaveValue(SOURCE);
  await expect(other.locator("#score svg g.note")).toHaveCount(4);
});

test("P6: Feedback opens an email to Marshall with the share link in the body", async ({ page, context }) => {
  const link = await typeAndShare(page, context);
  // Record the address the press opens; the mail client itself is outside the browser.
  await page.evaluate(() => {
    window.__opened = null;
    document.addEventListener("click", (e) => {
      const a = e.target.closest("a");
      if (a) {
        window.__opened = a.href;
        e.preventDefault();
      }
    });
  });
  await page.locator("#feedback").click();
  const opened = await page.evaluate(() => window.__opened);

  const mail = new URL(opened);
  expect(mail.protocol).toBe("mailto:");
  expect(decodeURIComponent(mail.pathname)).toBe("the author's address");
  expect(mail.searchParams.get("subject")).toBe("Zhiyin playground feedback");
  expect(mail.searchParams.get("body")).toContain(link);
});

// Contract 0.1, section 2: the syntax 0.1 adds.
const TOPICS = [
  "notes", "accidentals", "barline-rule", "octaves", "lengths", "dots", "carrying",
  "bars", "title", "time", "tempo", "part", "blocks",
];

test("P7: What's new lists 0.1's syntax with one example each", async ({ page }) => {
  await open(page);
  await expect(page.locator("#whats-new")).toBeHidden();
  await page.locator("#whats-new-button").click();
  await expect(page.locator("#whats-new")).toBeVisible();
  await expect(page.locator("#whats-new")).toContainText("0.1");

  const items = page.locator("#whats-new li[data-topic]");
  const topics = await items.evaluateAll((els) => els.map((el) => el.dataset.topic));
  for (const topic of TOPICS) expect(topics, `topic ${topic}`).toContain(topic);

  for (const item of await items.all()) {
    await expect(item.locator("code.example")).toHaveCount(1);
    const example = await item.locator("code.example").textContent();
    const out = await page.evaluate((src) => window.zhiyinPlayground.compile(src), example);
    expect(out.diagnostics, `example: ${example}`).toEqual([]);
    expect(out.musicxml).not.toBeNull();
  }

  // Each example can be tried in the editor.
  const first = items.first();
  const example = await first.locator("code.example").textContent();
  await first.locator("button.try").click();
  await expect(page.locator("#source")).toHaveValue(example);
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
});
