// Line numbers in the source box (playground only; asked for by Marshall on 2026-12-25).
import { test, expect } from "@playwright/test";

async function open(page) {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
}

const rows = (page) => page.locator("#source-lines > div > div");

test("every line has a number, also an empty one, and typing adds more", async ({ page }) => {
  await open(page);
  await page.locator("#source").fill("time 3/4\n\nmelody: C4/4 D E");
  await expect(rows(page)).toHaveCount(3);
  await page.locator("#source").press("End");
  await page.locator("#source").press("Enter");
  await expect(rows(page)).toHaveCount(4);
  const heights = await rows(page).evaluateAll((all) => all.map((r) => Math.round(r.getBoundingClientRect().height)));
  expect(new Set(heights).size).toBe(1);
  expect(heights[0]).toBeGreaterThan(15);
});

test("a tune opened with the arrows is numbered too", async ({ page }) => {
  await open(page);
  await page.locator("#tune-next").click();
  const lines = (await page.locator("#source").inputValue()).split("\n").length;
  await expect(rows(page)).toHaveCount(lines);
});

test("a line that wraps has one number, and the next number stands beside the next line", async ({ page }) => {
  await open(page);
  await page.locator("#source").fill(`melody: ${"C4/4 ".repeat(60)}\ntempo 60`);
  await expect(rows(page)).toHaveCount(2);
  // The coloured text shows where the editor has the word `tempo`.
  const word = await page.locator("#source-highlight .hl-key").last().boundingBox();
  const [first, second] = await Promise.all([rows(page).nth(0).boundingBox(), rows(page).nth(1).boundingBox()]);
  expect(first.height).toBeGreaterThan(3 * second.height);
  expect(Math.abs(second.y - word.y)).toBeLessThan(4);
  expect(Math.abs(second.x - word.x)).toBeLessThan(1);
});

test("the numbers fit left of the text and scroll with it, also from 100 lines", async ({ page }) => {
  await open(page);
  await page.locator("#source").fill(Array.from({ length: 120 }, (_, i) => `// line ${i + 1}`).join("\n"));
  const box = await page.locator("#source").boundingBox();
  const last = await rows(page).last().evaluate((row) => {
    const number = getComputedStyle(row, "::before");
    return { left: row.getBoundingClientRect().left - 0.8 * 16 - parseFloat(number.width), width: parseFloat(number.width) };
  });
  expect(last.width).toBeGreaterThan(20); // three digits
  expect(last.left).toBeGreaterThan(box.x + 1);
  await page.locator("#source").evaluate((e) => (e.scrollTop = 300));
  await expect
    .poll(() => page.locator("#source-lines > div").evaluate((e) => new DOMMatrix(getComputedStyle(e).transform).m42))
    .toBe(-300);
});

test("the numbers are not part of the text and do not catch clicks", async ({ page }) => {
  await open(page);
  await page.locator("#source").fill("time 3/4\nmelody: C4/4 D E");
  await expect(page.locator("#source")).toHaveValue("time 3/4\nmelody: C4/4 D E");
  await expect(page.locator("#source-lines")).toHaveAttribute("aria-hidden", "true");
  const box = await page.locator("#source").boundingBox();
  const hit = await page.evaluate(([x, y]) => document.elementFromPoint(x, y).id, [box.x + 12, box.y + 18]);
  expect(hit).toBe("source");
});
