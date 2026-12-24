// Contract 0.7, section 6, "Playground browser tests": P35 to P40 (F58).
//
// Verovio draws a grace note as g.note, like any other note. MIDI has 960 ticks per quarter.
import { test, expect } from "@playwright/test";

async function open(page) {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
}

async function typeSource(page, text) {
  await page.locator("#source").fill(text);
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
}

function midi(page, source) {
  return page.evaluate(async (src) => {
    const { readMidi } = await import(new URL("./midi.mjs", location.href).href);
    const notes = readMidi(window.zhiyinPlayground.compile(src).midi);
    // The reader gives seconds; at the default tempo, 120, one second is 1920 ticks.
    const ticks = (seconds) => Math.round(seconds * 1920);
    return notes.map((n) => ({ key: n.key, start: ticks(n.start), length: ticks(n.end) - ticks(n.start) }));
  }, source);
}

// Types `bad` after a good score of one note: one error, and the good score stays.
async function oneError(page, bad, code, column) {
  await typeSource(page, "melody: C4/1");
  await expect(page.locator("#score svg g.note")).toHaveCount(1);
  await page.locator("#source").fill(bad);
  await expect(page.locator("#score")).toHaveAttribute("data-state", "stale");
  const items = page.locator("#diagnostics li");
  await expect(items).toHaveCount(1);
  await expect(items.first()).toHaveAttribute("data-code", code);
  await expect(items.first()).toHaveAttribute("data-line", "1");
  await expect(items.first()).toHaveAttribute("data-column", String(column));
  await expect(page.locator("#score svg g.note")).toHaveCount(1);
  return items.first();
}

test("P35: What's new has a 0.7 section above 0.6 with its three items", async ({ page }) => {
  await open(page);
  await page.locator("#whats-new-button").click();
  await expect(page.locator("#whats-new")).toBeVisible();
  const versions = await page.locator("#whats-new .version").evaluateAll((els) => els.map((el) => el.textContent));
  expect(versions.indexOf("0.7")).toBeGreaterThanOrEqual(0);
  expect(versions.indexOf("0.7")).toBeLessThan(versions.indexOf("0.6"));
  for (const topic of ["acciaccatura", "appoggiatura", "ornaments"]) {
    // Trying an example closes the panel, so open it again each time.
    if (!(await page.locator("#whats-new").isVisible())) await page.locator("#whats-new-button").click();
    const item = page.locator(`#whats-new li[data-topic="${topic}"]`);
    await expect(item).toHaveCount(1);
    const example = await item.locator("code.example").textContent();
    const out = await page.evaluate((src) => window.zhiyinPlayground.compile(src), example);
    expect(out.diagnostics.filter((d) => d.severity === "error"), example).toEqual([]);
    await item.locator("button.try").click();
    await expect(page.locator("#source")).toHaveValue(example);
  }
});

test("P36: a grace note is drawn with the three notes of the bar", async ({ page }) => {
  await open(page);
  await typeSource(page, "melody: C4/4 acciaccatura { D4 } C4/4 E4/2");
  await expect(page.locator("#score svg g.note")).toHaveCount(4);
});

test("P37: an acciaccatura sounds on the beat, and its note after it", async ({ page }) => {
  await open(page);
  const source = "melody: C4/4 acciaccatura { D4 } C4/4 E4/2";
  await typeSource(page, source);
  await expect(page.locator("#diagnostics li")).toHaveCount(0);
  const notes = await midi(page, source);
  expect(notes.filter((n) => n.key === 62)).toEqual([{ key: 62, start: 960, length: 120 }]);
  expect(notes.filter((n) => n.key === 60)[1].start).toBe(1080);
});

test("P38: with ornaments modern it sounds before the beat", async ({ page }) => {
  await open(page);
  const source = "ornaments modern\nmelody: C4/4 acciaccatura { D4 } C4/4 E4/2";
  await typeSource(page, source);
  const notes = await midi(page, source);
  expect(notes.find((n) => n.key === 60).length).toBe(840);
  expect(notes.find((n) => n.key === 62).start).toBe(840);
});

test("P39: empty grace braces are one E0213, and the last good score stays", async ({ page }) => {
  await open(page);
  await oneError(page, "melody: acciaccatura { } C4/1", "E0213", 9);
});

test("P40: a chord cannot be named f, and the last good score stays", async ({ page }) => {
  await open(page);
  const item = await oneError(page, "let f = [C4 E4]\nmelody: f/1", "E0118", 5);
  await expect(item).toContainText("dynamics");
});
