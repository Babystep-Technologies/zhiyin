// Small notes (contract 0.12, D7) in the playground: drawn small, with their full length.
import { expect, test } from "@playwright/test";
import { tokens } from "../src/highlight.mjs";

const open = async (page, text) => {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
  await page.locator("#source").fill(text);
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
};

test("small notes are drawn smaller and start where usual ones would", async ({ page }) => {
  await open(page, "melody: C5/2 small { D/8 E F G } | A/1");
  const widths = await page.locator("#score g.note .notehead").evaluateAll((heads) => heads.map((h) => h.getBoundingClientRect().width));
  expect(widths).toHaveLength(6);
  for (const width of widths.slice(1, 5)) expect(width).toBeLessThan(0.85 * widths[0]);
  const starts = await page.evaluate(() => window.zhiyinPlayground.toolkit.renderToTimemap().filter((m) => m.on).map((m) => m.qstamp));
  expect(starts).toEqual([0, 2, 2.5, 3, 3.5, 4]);
});

test("`small` is coloured before a brace, and is no word elsewhere", () => {
  const coloured = (text) => tokens(text).filter((r) => r.cls === "key").map((r) => r.text);
  expect(coloured("melody: C5/2 small { D/8 E }")).toEqual(["small"]);
  expect(coloured("let small = [C4 E4]")).toEqual(["let"]);
});
