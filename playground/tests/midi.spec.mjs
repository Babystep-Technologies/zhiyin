// The page's MIDI reader: a key struck again while it still sounds (F102, bar 13 of the Nocturne).
import { expect, test } from "@playwright/test";

test("a key that one hand holds and the other strikes is two notes, and the first struck ends first", async ({ page }) => {
  await page.goto("/");
  await page.waitForSelector('body[data-ready="true"]');
  const notes = await page.evaluate(async () => {
    const { readMidi } = await import(new URL("./midi.mjs", location.href).href);
    const text = "tempo 60\npart pno piano\npno.rh: C4/1\npno.lh: r/4 C4 r/2";
    return readMidi(window.zhiyinPlayground.compile(text).midi).map((n) => [n.key, n.start, n.end]);
  });
  expect(notes).toEqual([[60, 0, 2], [60, 1, 4]]);
});
