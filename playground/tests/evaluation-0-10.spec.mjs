// What the evaluation of 0.10 found in the playground (loops/0.10/EVALUATION.md, E01, E02, E04 and E08).
import { expect, test } from "@playwright/test";

const open = async (page) => {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
};
const write = async (page, text) => {
  await page.locator("#source").fill(text);
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
};
const marks = (page) => page.locator("#source-links mark").allTextContents();
const head = async (page, n) => {
  const box = await page.locator("#score g.note .notehead").nth(n).boundingBox();
  return { x: box.x + box.width / 2, y: box.y + box.height / 2, left: box.x, width: box.width };
};
const clickNote = async (page, n) => {
  const { x, y, width } = await head(page, n);
  await page.mouse.click(x, y);
  return width;
};
const PIANO = "part pno piano\npno.rh: C4/4 D E F | [G4 B4]/2 A\npno.lh: C3/2 D | E/1";

test("one grace note, on or before the beat: its note keeps its own word (E01)", async ({ page }) => {
  await open(page);
  for (const [text, words] of [
    ["melody: C4/4 acciaccatura { D4 } E4 F4 G4", ["C4/4", "D4", "E4", "F4", "G4"]],
    ["ornaments modern\nmelody: C4/4 acciaccatura { D4 } E4 F4 G4", ["C4/4", "D4", "E4", "F4", "G4"]],
    ["melody: C4/4 appoggiatura { D4 } E4 F4 G4", ["C4/4", "D4", "E4", "F4", "G4"]],
    ["melody: C4/4 acciaccatura { D4 } [E4 G4] r/2 | acciaccatura { F4 } C5/1", ["C4/4", "D4", "[E4 G4]", "[E4 G4]", "F4", "C5/1"]],
    ["melody: C4/2 D/2~ | D/4 acciaccatura { F4 } E4 acciaccatura { G4 } F4 r", ["C4/2", "D/2~", "D/4", "F4", "E4", "G4", "F4"]],
  ]) {
    await write(page, text);
    await expect(page.locator("#score g.note")).toHaveCount(words.length);
    for (const [i, word] of words.entries()) {
      await clickNote(page, i);
      expect(await marks(page), `${text}, note ${i + 1}`).toEqual([word]);
    }
  }
});

test("a new text while a rectangle is drawn ends the rectangle, without an error (E04)", async ({ page }) => {
  const errors = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await open(page);
  await write(page, PIANO);
  const last = await head(page, 3);
  await page.mouse.move(last.left - 20, last.y - 30);
  await page.mouse.down();
  await page.mouse.move(last.left - 10, last.y + 10);
  await expect(page.locator(".pick-frame")).toBeVisible();
  await write(page, "melody: C4/1");
  await page.mouse.move(last.left + 40, last.y + 60, { steps: 4 });
  await expect(page.locator(".pick-frame")).toHaveCount(0);
  await page.mouse.up();
  expect(errors).toEqual([]);
  await clickNote(page, 0); // and a click works again
  expect(await marks(page)).toEqual(["C4/1"]);
});

test("a long text inserted by a program is drawn once, not line by line (E08)", async ({ page }) => {
  await open(page);
  const text = Array.from({ length: 200 }, (_, i) => `block ${i + 1} {\n  melody: C4/4 D E F\n}`).join("\n");
  const seconds = await page.evaluate(async (text) => {
    const source = document.getElementById("source");
    source.focus();
    source.select();
    const from = performance.now();
    document.execCommand("insertText", false, text);
    await new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)));
    return (performance.now() - from) / 1000;
  }, text);
  expect(await page.locator("#source").inputValue()).toBe(text);
  await expect(page.locator("#source-lines > div > div")).toHaveCount(600);
  await expect(page.locator("#source-highlight .hl-bar, #source-highlight .hl-brace")).toHaveCount(400);
  expect(seconds).toBeLessThan(5); // it took 25 seconds
});

test("two dynamics stand apart, also the widest after a short note (E02)", async ({ page }) => {
  await open(page);
  for (const [text, words] of [
    ["melody: p cresc { C5/2 D/4 E/8 F/16 G/32 F } fff | ppp G5/1", ["p", "fff", "ppp"]],
    ["melody: p cresc { C5/2 D/4 E/8 F/16 G/32 F/64 G } fff | mp G5/1", ["p", "fff", "mp"]],
    ["melody: p cresc { C5/2. D/8 E/16 F } fff | ppp G5/1", ["p", "fff", "ppp"]],
    ["melody: p cresc { C5/2. D/8. E/16 } fff | ppp G5/1", ["p", "fff", "ppp"]],
    ["melody: p cresc { C5/2. D/8 E } fff | ppp G5/1", ["p", "fff", "ppp"]],
    ["melody: p cresc { C5/8 D E F C D E F } fff | ppp G5/1", ["p", "fff", "ppp"]],
  ]) {
    await write(page, text);
    const boxes = await page.locator("#score svg g.dynam").evaluateAll((all) => all.map((d) => d.getBoundingClientRect()).map(({ left, right }) => ({ left, right })).sort((a, b) => a.left - b.left));
    expect(boxes, text).toHaveLength(words.length);
    expect(boxes[2].left - boxes[1].right, text).toBeGreaterThan(1);
  }
});
