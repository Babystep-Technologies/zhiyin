// Two voices on one staff (contract 0.12, D3 and D4) in the playground: each voice's words belong to its
// own printed notes, for Highlight and for Spotlight, and the labels and hidden rests have their colours.
import { expect, test } from "@playwright/test";

const open = async (page, text) => {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
  await page.locator("#source").fill(text);
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
};
const select = (page, words) =>
  page.locator("#source").evaluate((e, w) => {
    const at = e.value.indexOf(w);
    if (at < 0) throw new Error(`not in the source: ${w}`);
    e.focus();
    e.setSelectionRange(at, at + w.length);
  }, words);
const pitches = (page, kind = "picked") =>
  page.evaluate((k) => [...document.querySelectorAll(`#score g.note.${k}`)].map((n) => window.zhiyinPlayground.toolkit.getMIDIValuesForElement(n.id).pitch), kind);

// The upper voice has a hidden half, the lower one a bar of its own.
const TWO = "tempo 60\nmelody.1: _/2 G5 | _/1 | E5/2 F\nmelody.2: C5/4 D E F | D/2 E | C/1";

test("words of one voice light up that voice's notes only", async ({ page }) => {
  await open(page, TWO);
  await select(page, "_/2 G5");
  await expect.poll(() => pitches(page)).toEqual([79]);
  await select(page, "C5/4 D E F");
  await expect.poll(() => pitches(page)).toEqual([72, 74, 76, 77]);
  await select(page, "D/2 E"); // a bar in which only the lower voice is printed
  await expect.poll(() => pitches(page)).toEqual([74, 76]);
  await select(page, "E5/2 F");
  await expect.poll(() => pitches(page)).toEqual([76, 77]);
});

test("a click on a note finds its word in its own voice", async ({ page }) => {
  await open(page, TWO);
  const places = await page.locator("#score g.note .notehead").evaluateAll((all) => all.map((n) => n.getBoundingClientRect()).map((b) => [b.x + b.width / 2, b.y + b.height / 2]));
  const keys = await page.evaluate(() => [...document.querySelectorAll("#score g.note")].map((n) => window.zhiyinPlayground.toolkit.getMIDIValuesForElement(n.id).pitch));
  const found = {};
  for (const [i, [x, y]] of places.entries()) {
    await page.mouse.click(x, y);
    found[`${keys[i]} ${i}`] = await page.locator("#source-links mark").allTextContents();
  }
  const words = Object.entries(found).map(([key, marks]) => [Number(key.split(" ")[0]), marks]);
  expect(words.sort((a, b) => a[0] - b[0] || a[1][0].localeCompare(b[1][0]))).toEqual([
    [72, ["C/1"]],
    [72, ["C5/4"]],
    [74, ["D"]],
    [74, ["D/2"]],
    [76, ["E"]],
    [76, ["E"]],
    [76, ["E5/2"]],
    [77, ["F"]],
    [77, ["F"]],
    [79, ["G5"]],
  ]);
});

test("both voices are marked while they sound together", async ({ page }) => {
  await open(page, "tempo 60\nmelody.1: G5/1\nmelody.2: C5/2 D");
  await page.locator("#play").click();
  await expect.poll(async () => (await pitches(page, "sounding")).sort()).toEqual([72, 79]);
  expect(await page.locator("#source-marks mark").allTextContents()).toEqual(["G5/1", "C5/2"]);
  await expect.poll(async () => (await pitches(page, "sounding")).sort(), { timeout: 8000 }).toEqual([74, 79]);
});

test("the labels of voices and hidden rests are coloured", async ({ page }) => {
  await open(page, "part pno piano\npno.rh: R\npno.lh.1: _/2 G3\npno.lh.2: C3/4 D E2/2");
  await expect(page.locator("#source-highlight .hl-label")).toHaveText(["pno.rh", "pno.lh.1", "pno.lh.2"]);
  await expect(page.locator("#source-highlight .hl-rest")).toHaveText(["R", "_"]);
});
