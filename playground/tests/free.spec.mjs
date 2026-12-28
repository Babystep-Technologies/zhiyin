// Bars in free time (contract 0.12, D6) in the playground: the bars after one start where they should, in
// the score and in the sound, and a note held to the barline stays lit until then.
import { expect, test } from "@playwright/test";
import { tokens } from "../src/highlight.mjs";

const open = async (page, text) => {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
  await page.locator("#source").fill(text);
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
};
// Bar 1 has six quarters, bar 2 three, bar 3 is a usual one.
const FREE = "tempo 60\npart pno piano\nblock 1..2 free {\n  pno.rh: C5/4 D E F G A | R\n  pno.lh: C3/2 | C3/4 D E\n}\nblock 3 {\n  pno.rh: C5/1\n  pno.lh: C3/1\n}";

test("the score's bars start where the music's do", async ({ page }) => {
  await open(page, FREE);
  const bars = await page.evaluate(() => window.zhiyinPlayground.toolkit.renderToTimemap({ includeMeasures: true }).filter((m) => m.measureOn).map((m) => m.qstamp));
  expect(bars).toEqual([0, 6, 9]);
});

test("`free` is coloured before a block's brace, and is no word elsewhere", () => {
  const coloured = (text) => tokens(text).filter((r) => r.cls === "key").map((r) => r.text);
  expect(coloured("block 32 free {")).toEqual(["block", "free"]);
  expect(coloured("let free = [C4 E4]")).toEqual(["let"]);
});

test("a note that sounds until the barline stays lit, and the next bar starts on time", async ({ page }) => {
  await open(page, FREE);
  const marks = async (at) => {
    await page.evaluate(async (at) => {
      const { player, spotlight, compile } = window.zhiyinPlayground;
      const text = document.getElementById("source").value;
      Object.defineProperty(player, "playing", { value: true, configurable: true });
      Object.defineProperty(player, "position", { value: at, configurable: true });
      spotlight.follow(text, compile(text).timeline);
      spotlight.start();
      const frame = () => new Promise((done) => requestAnimationFrame(done));
      await frame();
      await frame();
    }, at);
    const words = await page.locator("#source-marks mark").allTextContents();
    return [words, await page.locator("#score g.note.sounding").count()];
  };
  expect(await marks(5.5)).toEqual([["A", "C3/2"], 2]); // the half note was written to end at 2
  expect(await marks(7.5)).toEqual([["D"], 1]);
  expect(await marks(9.5)).toEqual([["C5/1", "C3/1"], 2]);
});
