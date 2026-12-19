// Contract 0.3, section 6, "Playground browser tests": P14 to P16 (F28).
//
// Verovio draws a rest as g.rest and a whole-bar rest as g.mRest; a note is g.note and a
// staff is g.staff.
import { test, expect } from "@playwright/test";

async function open(page) {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
}

async function typeSource(page, text) {
  await page.locator("#source").fill(text);
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
}

// Every note compile() makes for `source`, read with the playground's own reader.
function midiNotes(page, source) {
  return page.evaluate(async (src) => {
    const { readMidi } = await import(new URL("./midi.mjs", location.href).href);
    return readMidi(window.zhiyinPlayground.compile(src).midi).map((n) => ({ key: n.key, start: n.start }));
  }, source);
}

test("P14: a rest is drawn, and the silence is in the sound", async ({ page }) => {
  await open(page);
  const source = "melody: C4/4 r D E";
  await typeSource(page, source);
  await expect(page.locator("#score svg g.note")).toHaveCount(3);
  await expect(page.locator("#score svg g.rest")).toHaveCount(1);
  const notes = await midiNotes(page, source);
  expect(notes.map((n) => n.key)).toEqual([60, 62, 64]);
  [0, 1.0, 1.5].forEach((t, i) => expect(notes[i].start).toBeCloseTo(t, 6));
});

test("P15: a whole-bar rest is drawn in bar 1 and the note starts after it", async ({ page }) => {
  await open(page);
  const source = "time 3/4\nmelody: R | C4/2.";
  await typeSource(page, source);
  await expect(page.locator("#score svg g.mRest")).toHaveCount(1);
  await expect(page.locator("#score svg g.note")).toHaveCount(1);
  // The rest is in the first measure.
  await expect(page.locator("#score svg g.measure").first().locator("g.mRest")).toHaveCount(1);
  const notes = await midiNotes(page, source);
  expect(notes).toHaveLength(1);
  expect(notes[0].start).toBeCloseTo(1.5, 6);
});

test("P16: a staff left out of a block gives a hint and rests", async ({ page }) => {
  await open(page);
  await typeSource(page, "part vn violin\npart vc cello\nblock 1 {\n  vn: C4/1\n}");
  const items = page.locator("#diagnostics li");
  await expect(items).toHaveCount(1);
  await expect(items.first()).toHaveAttribute("data-code", "H0302");
  await expect(items.first()).toHaveAttribute("data-severity", "hint");
  await expect(page.locator("#score svg g.staff")).toHaveCount(2);
  await expect(page.locator("#score svg g.mRest")).toHaveCount(1);
});
