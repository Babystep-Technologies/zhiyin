// Contract 0.6, section 6, "Playground browser tests": P30 to P34 (F51).
//
// Verovio draws a chord name as g.harm, a chord as g.chord and a note as g.note.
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
    return notes.map((n) => ({ key: n.key, start: n.start, length: n.end - n.start }));
  }, source);
}

test("P30: What's new has a 0.6 section above 0.5 with its three items", async ({ page }) => {
  await open(page);
  await page.locator("#whats-new-button").click();
  await expect(page.locator("#whats-new")).toBeVisible();
  const versions = await page.locator("#whats-new .version").evaluateAll((els) => els.map((el) => el.textContent));
  expect(versions.indexOf("0.6")).toBeGreaterThanOrEqual(0);
  expect(versions.indexOf("0.6")).toBeLessThan(versions.indexOf("0.5"));
  const items = page.locator("#whats-new li[data-topic]");
  const topics = await items.evaluateAll((els) => els.map((el) => el.dataset.topic));
  for (const topic of ["named-chord", "let", "chord-symbols"]) expect(topics).toContain(topic);
  for (const topic of ["named-chord", "let", "chord-symbols"]) {
    // Trying an example closes the panel, so open it again each time.
    if (!(await page.locator("#whats-new").isVisible())) await page.locator("#whats-new-button").click();
    const item = page.locator(`#whats-new li[data-topic="${topic}"]`);
    const example = await item.locator("code.example").textContent();
    const out = await page.evaluate((src) => window.zhiyinPlayground.compile(src), example);
    expect(out.diagnostics.filter((d) => d.severity === "error"), example).toEqual([]);
    await item.locator("button.try").click();
    await expect(page.locator("#source")).toHaveValue(example);
  }
});

test("P31: named chords print no names unless asked", async ({ page }) => {
  await open(page);
  await typeSource(page, "melody: [C4 maj7]/2 [A3 m7]/2");
  await expect(page.locator("#score svg g.note")).toHaveCount(8);
  await expect(page.locator("#score svg g.chord")).toHaveCount(2);
  await expect(page.locator("#score svg g.harm")).toHaveCount(0);
});

test("P32: chord-symbols on prints four names", async ({ page }) => {
  await open(page);
  await typeSource(
    page,
    "chord-symbols on\nmelody: [C4 maj7]/2 [A3 m7]/2 | [C4 maj7 bass E]/2 [G3 7 b9]/2",
  );
  const harm = page.locator("#score svg g.harm");
  await expect(harm).toHaveCount(4);
  const texts = (await harm.allTextContents()).map((t) => t.replace(/\s+/g, ""));
  expect(texts).toEqual(["Cmaj7", "Am7", "Cmaj7/E", "G7b9"]);
});

test("P33: a name inside a key keeps that key's sharps", async ({ page }) => {
  await open(page);
  const source = "key G major {\n  let dom = [D4 F A C5]\n  block 1 {\n    melody: dom/1\n  }\n}";
  await typeSource(page, source);
  const keys = (await midi(page, source)).map((n) => n.key).sort((a, b) => a - b);
  expect(keys).toEqual([62, 66, 69, 72]);
  await expect(page.locator("#diagnostics li")).toHaveCount(0);
});

test("P34: a wrong quality is E0113 with a help that names maj7, and the last good score stays", async ({ page }) => {
  await open(page);
  await typeSource(page, "melody: C4/1");
  await page.locator("#source").fill("melody: [C4 major7]/1");
  await expect(page.locator("#score")).toHaveAttribute("data-state", "stale");
  const items = page.locator("#diagnostics li");
  await expect(items).toHaveCount(1);
  await expect(items.first()).toHaveAttribute("data-code", "E0113");
  await expect(items.first()).toHaveAttribute("data-line", "1");
  await expect(items.first()).toContainText("maj7");
  await expect(page.locator("#score svg g.note")).toHaveCount(1);
});
