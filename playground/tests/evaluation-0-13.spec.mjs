// The evaluation of 0.13 (QUESTIONS.md, Q11): P87 (E03) and P88 (E04).
import { expect, test } from "@playwright/test";
import { tokens } from "../src/highlight.mjs";
import { TUNES } from "../src/tunes.mjs";

const open = async (page) => {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
};

/** The notes written in a text that no note of the timeline stands for, each with its line. */
async function unmarked(page, text) {
  const notes = await page.evaluate((t) => window.zhiyinPlayground.compile(t).timeline.notes, text);
  const missing = [];
  let at = 0;
  for (const token of tokens(text)) {
    const isKey = /\bkey\s+$/.test(text.slice(0, at)); // `key D minor`
    if (token.cls === "note" && !isKey && !notes.some((n) => n.from <= at && at < n.to)) {
      missing.push(`line ${text.slice(0, at).split("\n").length}: ${token.text}`);
    }
    at += token.text.length;
  }
  return missing;
}

test("P87: in every piece in Try this music, each note of a tie is marked when it sounds, as every note is", async ({ page }) => {
  await open(page);
  for (const { name, text } of TUNES) expect(await unmarked(page, text), name).toEqual([]);
  for (const text of ['melody: C5/1~ | C/2 D | "dolce" E/1', 'melody: C5/1~ | "Come prima" C/2 D', 'melody: C5/1~ | tempo 4=90 "Con brio" C/2 D']) {
    expect(await unmarked(page, text), text).toEqual([]);
  }
});

test("P88: a dynamic beside the sfz of the lower voice leaves the two voices as they are", async ({ page }) => {
  await open(page);
  const text = "time 2/4\nmelody.1: C5/2 | p D5/2 | E5/2\nmelody.2: E4/2 | F4/4!sfz G4 | C4/2";
  await page.locator("#source").fill(text);
  await expect(page.locator("#score g.measure")).toHaveCount(3);
  const layers = await page.locator("#score g.measure").evaluateAll((all) => all.map((m) => [...m.querySelectorAll("g.layer")].map((l) => l.querySelectorAll("g.note").length)));
  expect(layers).toEqual([[1, 1], [1, 2], [1, 1]]);
  const upper = page.locator("#score g.measure").nth(1).locator("g.layer").first().locator("g.note");
  const lower = page.locator("#score g.measure").nth(1).locator("g.layer").last().locator("g.note").first();
  expect((await upper.boundingBox()).y).toBeLessThan((await lower.boundingBox()).y);
});
