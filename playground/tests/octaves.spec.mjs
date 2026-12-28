// `8va` and clefs (contract 0.12, D8, D9) in the playground: drawn an octave away, and followed by Spotlight
// as any other note.
import { expect, test } from "@playwright/test";
import { tokens } from "../src/highlight.mjs";

const open = async (page, text) => {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
  await page.locator("#source").fill(text);
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
};
const heights = (page) => page.locator("#score g.note .notehead").evaluateAll((heads) => heads.map((h) => Math.round(h.getBoundingClientRect().y)));

test("a note under an 8va stands where the one an octave lower does", async ({ page }) => {
  await open(page, "melody: D6/4 8va { D7 E } E6");
  const [low, d, e, high] = await heights(page);
  expect([d, e]).toEqual([low, high]);
  await expect(page.locator("#score g.octave")).toHaveCount(1);
});

test("a new clef moves the notes after it", async ({ page }) => {
  await open(page, "melody: E5/4 clef bass G3 clef treble E5 E");
  const [first, , third] = await heights(page);
  expect(third).toBe(first);
  await expect(page.locator("#score g.clef")).toHaveCount(3);
});

test("Spotlight lights the note under an 8va, and its word", async ({ page }) => {
  await open(page, "tempo 60\nmelody: C6/4 8va { D7 E } C6");
  const marks = await page.evaluate(async () => {
    const { player, spotlight, compile } = window.zhiyinPlayground;
    const text = document.getElementById("source").value;
    Object.defineProperty(player, "playing", { value: true, configurable: true });
    Object.defineProperty(player, "position", { value: 1.5, configurable: true });
    spotlight.follow(text, compile(text).timeline);
    spotlight.start();
    const frame = () => new Promise((done) => requestAnimationFrame(done));
    await frame();
    await frame();
    return [document.querySelector("#source-marks mark")?.textContent, document.querySelectorAll("#score g.note.sounding").length];
  });
  expect(marks).toEqual(["D7", 1]);
});

test("`8va`, `8vb` and the two clefs are coloured as words of the language", () => {
  const coloured = (text) => tokens(text).filter((r) => r.cls === "key").map((r) => r.text);
  expect(coloured("melody: C6/4 8va { D7 } 8vb { C2 } clef bass C3")).toEqual(["8va", "8vb", "clef bass"]);
  expect(coloured("let clef = [C4 E4]")).toEqual(["let"]);
});
