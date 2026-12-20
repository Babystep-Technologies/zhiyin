// Contract 0.4, section 6, "Playground browser tests": P17 to P21 (F35).
//
// Verovio draws a note as g.note and a tie as g.tie.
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
    return { end: notes.end, notes: notes.map((n) => ({ key: n.key, start: n.start, length: n.end - n.start })) };
  }, source);
}

test("P17: a tie is drawn, and the sound is one note", async ({ page }) => {
  await open(page);
  const source = "melody: C4/2~ C/2";
  await typeSource(page, source);
  await expect(page.locator("#score svg g.note")).toHaveCount(2);
  await expect(page.locator("#score svg g.tie")).toHaveCount(1);
  const { notes } = await midi(page, source);
  expect(notes).toHaveLength(1);
  expect(notes[0].start).toBeCloseTo(0, 6);
  expect(notes[0].length).toBeCloseTo(2.0, 6);
});

test("P18: a tie across a barline is drawn and sounds as one note", async ({ page }) => {
  await open(page);
  const source = "time 3/4\nmelody: C4/4 D/2~ | D/4 E F";
  await typeSource(page, source);
  await expect(page.locator("#score svg g.note")).toHaveCount(5);
  await expect(page.locator("#score svg g.tie")).toHaveCount(1);
  const { notes } = await midi(page, source);
  expect(notes.map((n) => n.key)).toEqual([60, 62, 64, 65]);
  [0, 0.5, 2.0, 2.5].forEach((t, i) => expect(notes[i].start).toBeCloseTo(t, 6));
  expect(notes[1].length).toBeCloseTo(1.5, 6);
});

test("P19: a tie between different pitches is an error and the last good score stays", async ({ page }) => {
  await open(page);
  await typeSource(page, "melody: C4/1");
  await page.locator("#source").fill("melody: C4/2~ D/2");
  await expect(page.locator("#score")).toHaveAttribute("data-state", "stale");
  const items = page.locator("#diagnostics li");
  await expect(items).toHaveCount(1);
  await expect(items.first()).toHaveAttribute("data-code", "E0503");
  await expect(items.first()).toHaveAttribute("data-severity", "error");
  await expect(page.locator("#score svg g.note")).toHaveCount(1);
});

test("P20: a rest at the end is heard: the file ends with the score", async ({ page }) => {
  await page.addInitScript(() => {
    window.__timeouts = [];
    const set = window.setTimeout;
    window.setTimeout = (fn, ms, ...rest) => {
      window.__timeouts.push(ms);
      return set(fn, ms, ...rest);
    };
  });
  await open(page);
  const source = "melody: C4/4 D E r";
  await typeSource(page, source);
  expect((await midi(page, source)).end).toBeCloseTo(2.0, 6);
  await page.evaluate(() => (window.__timeouts = []));
  await page.locator("#play").click();
  // Play stops itself at the lead-in (0.05 s) plus the file's end (2.0 s), plus a margin of 50 ms.
  await expect.poll(() => page.evaluate(() => window.__timeouts.some((ms) => Math.abs(ms - 2100) < 1))).toBe(true);
  await page.locator("#play").click();
});

test("P21: a note that runs past the barline is split, tied, and said so", async ({ page }) => {
  await open(page);
  const source = "time 3/4\nmelody: C4/4 D/2. | E/2";
  await typeSource(page, source);
  await expect(page.locator("#score svg g.note")).toHaveCount(4);
  await expect(page.locator("#score svg g.tie")).toHaveCount(1);
  const items = page.locator("#diagnostics li");
  await expect(items).toHaveCount(1);
  await expect(items.first()).toHaveAttribute("data-code", "H0401");
  await expect(items.first()).toHaveAttribute("data-severity", "hint");
  const { notes } = await midi(page, source);
  expect(notes.map((n) => n.key)).toEqual([60, 62, 64]);
  [0, 0.5, 2.0].forEach((t, i) => expect(notes[i].start).toBeCloseTo(t, 6));
  expect(notes[1].length).toBeCloseTo(1.5, 6);
});
