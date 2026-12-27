// What the evaluation of 0.9 found in the browser (loops/0.9/EVALUATION.md, E01 and E02).
import { expect, test } from "@playwright/test";

async function open(page) {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
}

test("a mark with a letter outside ASCII is an error, and the last good score stays", async ({ page }) => {
  await open(page);
  await page.locator("#source").fill("melody: C5/1");
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
  await page.locator("#source").fill("melody: C5/1 !forté");
  await expect(page.locator("#score")).toHaveAttribute("data-state", "stale");
  await expect(page.locator("#diagnostics li")).toHaveCount(1);
  await expect(page.locator("#diagnostics li").first()).toHaveAttribute("data-code", "E0120");
});

test("a dynamic and an sfz on one note stand side by side, before a hairpin too", async ({ page }) => {
  await open(page);
  // Each letter of a sign is drawn on its own: `f sfz` is f, s, f and z.
  // One `sfz` for both hands of a piano prints once, in one piece (contract 0.11, Q14).
  for (const [text, signs] of [
    ["melody: f C5/4!sfz D p E!sfz F", 8],
    ["melody: mf cresc { C5/2!sfz D } | ff C5/1", 6],
    ["melody: C5/2 f acciaccatura { D5 } C5/2!sfz", 4],
    ["part pno piano\npno.rh: C5/1!sfz\npno.lh: f C3/2!sfz D", 2],
    ["part pno piano\npno.rh: p:rh C5/1!sfz\npno.lh: f:lh C3/2!sfz D", 3],
  ]) {
    await page.locator("#source").fill(text);
    await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
    const letters = await page.evaluate(() =>
      [...document.querySelectorAll("#score svg g.dynam use")].map((letter) => {
        const { left, right, top, bottom } = letter.getBoundingClientRect();
        return { left, right, top, bottom };
      }),
    );
    expect(letters.length, text).toBe(signs);
    for (const [i, a] of letters.entries()) {
      for (const b of letters.slice(i + 1).filter((b) => a.top < b.bottom && b.top < a.bottom)) {
        // Italic letters lean into each other, so their middles are what must stand apart.
        const apart = Math.abs(a.left + a.right - b.left - b.right) / 2;
        expect(apart, text).toBeGreaterThan(0.5 * Math.min(a.right - a.left, b.right - b.left));
      }
    }
  }
});

test("a hairpin is two lines, not a filled wedge", async ({ page }) => {
  await open(page);
  await page.locator("#source").fill("melody: p cresc { C5/4 D E F } | f G5/2 dim { F5/4 E } | p D5/1");
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
  await expect(page.locator("#score svg g.hairpin polyline")).toHaveCount(2);
  for (const line of await page.locator("#score svg g.hairpin polyline").all()) await expect(line).toHaveCSS("fill", "none");
});
