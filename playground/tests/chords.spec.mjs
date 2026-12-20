// Contract 0.5, section 6, "Playground browser tests": P22 to P26 (F46).
//
// Verovio draws a note as g.note, a chord as g.chord, a tie as g.tie, a staff as g.staff and the
// brace of a grand staff as g.grpSym.
import { test, expect } from "@playwright/test";

async function open(page) {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
}

async function typeSource(page, text) {
  await page.locator("#source").fill(text);
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
}

// What the playground's own reader makes of the MIDI file compile() writes for `source`.
function midi(page, source) {
  return page.evaluate(async (src) => {
    const { readMidi } = await import(new URL("./midi.mjs", location.href).href);
    const notes = readMidi(window.zhiyinPlayground.compile(src).midi);
    return notes.map((n) => ({ key: n.key, start: n.start, length: n.end - n.start }));
  }, source);
}

const near = (a, b) => Math.abs(a - b) < 1e-6;

test("P22: a piano is a grand staff with ten notes, both hands in one sound", async ({ page }) => {
  await open(page);
  const source = "part pno piano\npno.rh: E5/4 D C D | E E E/2\npno.lh: C3/2 G2 | C3/1";
  await typeSource(page, source);
  // Verovio draws one g.staff per staff in each bar: two bars of a grand staff, four g.staff.
  await expect(page.locator("#score svg g.system")).toHaveCount(1);
  await expect(page.locator("#score svg g.measure")).toHaveCount(2);
  await expect(page.locator("#score svg g.staff")).toHaveCount(4);
  await expect(page.locator("#score svg g.grpSym")).toHaveCount(1);
  await expect(page.locator("#score svg g.note")).toHaveCount(10);
  const notes = await midi(page, source);
  expect(notes).toHaveLength(10);
  const first = notes.filter((n) => near(n.start, 0)).map((n) => n.key).sort((a, b) => a - b);
  expect(first).toEqual([48, 76]);
});

test("P23: a chord is drawn on one stem and sounds together", async ({ page }) => {
  await open(page);
  const source = "melody: [C4 E4 G4]/2 [D4 F4 A4]/2";
  await typeSource(page, source);
  await expect(page.locator("#score svg g.chord")).toHaveCount(2);
  await expect(page.locator("#score svg g.note")).toHaveCount(6);
  const notes = await midi(page, source);
  expect(notes).toHaveLength(6);
  expect(notes.filter((n) => near(n.start, 0))).toHaveLength(3);
  expect(notes.filter((n) => near(n.start, 1.0))).toHaveLength(3);
});

test("P24: q repeats the chord", async ({ page }) => {
  await open(page);
  const source = "melody: [C4 E4 G4]/4 q q q";
  await typeSource(page, source);
  await expect(page.locator("#score svg g.chord")).toHaveCount(4);
  await expect(page.locator("#score svg g.note")).toHaveCount(12);
  const notes = await midi(page, source);
  expect(notes).toHaveLength(12);
  for (const t of [0, 0.5, 1.0, 1.5]) expect(notes.filter((n) => near(n.start, t))).toHaveLength(3);
});

test("P25: a tie on one pitch of a chord holds that pitch", async ({ page }) => {
  await open(page);
  const source = "melody: [C4~ E4]/2 [C4 F4]/2";
  await typeSource(page, source);
  await expect(page.locator("#score svg g.note")).toHaveCount(4);
  await expect(page.locator("#score svg g.tie")).toHaveCount(1);
  const notes = await midi(page, source);
  expect(notes).toHaveLength(3);
  const by = (key) => notes.find((n) => n.key === key);
  expect(near(by(60).start, 0) && near(by(60).length, 2.0)).toBe(true);
  expect(near(by(64).start, 0) && near(by(64).length, 1.0)).toBe(true);
  expect(near(by(65).start, 1.0) && near(by(65).length, 1.0)).toBe(true);
});

test("P26: a repeated pitch in a chord is an error and the last good score stays", async ({ page }) => {
  await open(page);
  await typeSource(page, "melody: C4/1");
  await page.locator("#source").fill("melody: [C4 C4]/1");
  await expect(page.locator("#score")).toHaveAttribute("data-state", "stale");
  const items = page.locator("#diagnostics li");
  await expect(items).toHaveCount(1);
  await expect(items.first()).toHaveAttribute("data-code", "E0504");
  await expect(items.first()).toHaveAttribute("data-severity", "error");
  await expect(page.locator("#score svg g.note")).toHaveCount(1);
});
