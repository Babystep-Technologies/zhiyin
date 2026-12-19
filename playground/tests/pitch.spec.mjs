// Contract 0.2, section 6, "Playground browser tests": P11 and P12 (F21).
//
// Verovio draws a key signature as g.keySig holding one g.keyAccid per sign, and a
// printed accidental as g.accid holding glyph <use> elements. A courtesy sign is
// wrapped in SMuFL parenthesis glyphs, E26A (left) and E26B (right), and the sharp
// or natural between them is E262 or E261.
import { test, expect } from "@playwright/test";

async function open(page) {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
}

async function typeSource(page, text) {
  await page.locator("#source").fill(text);
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
}

// The MIDI key of every note compile() makes for `source`, read with the playground's own reader.
function midiKeys(page, source) {
  return page.evaluate(async (src) => {
    const { readMidi } = await import(new URL("./midi.mjs", location.href).href);
    return readMidi(window.zhiyinPlayground.compile(src).midi).map((n) => n.key);
  }, source);
}

test("P11: a key shows its signature and no sign on notes the key already alters; changing it changes the pitches", async ({ page }) => {
  await open(page);
  await typeSource(page, "key G major\nmelody: G4/4 F A B");
  await expect(page.locator("#score svg g.note")).toHaveCount(4);
  await expect(page.locator("#score svg g.keySig g.keyAccid")).toHaveCount(1);
  const printed = await page.evaluate(
    () => [...document.querySelectorAll("#score svg g.note g.accid")].filter((g) => g.querySelector("use")).length,
  );
  expect(printed, "accidentals printed on notes").toBe(0);
  expect(await midiKeys(page, "key G major\nmelody: G4/4 F A B")).toEqual([67, 66, 69, 71]);

  await typeSource(page, "key C major\nmelody: G4/4 F A B");
  await expect(page.locator("#score svg g.note")).toHaveCount(4);
  await expect(page.locator("#score svg g.keySig g.keyAccid")).toHaveCount(0);
  expect(await midiKeys(page, "key C major\nmelody: G4/4 F A B")).toEqual([67, 65, 69, 71]);
});

test("P12: a courtesy sign is drawn in parentheses on bar 2's note only", async ({ page }) => {
  await open(page);
  await typeSource(page, "melody: F#4/1 | F/1");
  await expect(page.locator("#score svg g.note")).toHaveCount(2);
  // The glyph names drawn in each measure's accidentals, in order.
  const perMeasure = await page.evaluate(() =>
    [...document.querySelectorAll("#score svg g.measure")].map((m) =>
      [...m.querySelectorAll("g.accid")]
        .map((g) => [...g.querySelectorAll("use")].map((u) => (u.getAttribute("xlink:href") ?? u.getAttribute("href")).slice(1, 5)))
        .filter((glyphs) => glyphs.length > 0),
    ),
  );
  // Bar 1: one ordinary sharp. Bar 2: one natural between parentheses.
  expect(perMeasure[0], "bar 1").toEqual([["E262"]]);
  expect(perMeasure[1], "bar 2").toEqual([["E26A", "E261", "E26B"]]);
});
