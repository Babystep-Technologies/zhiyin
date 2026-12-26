// The Highlight switch: what is selected in the source is highlighted in the score, and the other way round
// (playground only; asked for by Marshall on 2026-12-25).
import { expect, test } from "@playwright/test";

const open = async (page) => {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
};
const write = async (page, text) => {
  await page.locator("#source").fill(text);
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
};
// Selects a piece of the source, as dragging over it does.
const select = (page, words) =>
  page.locator("#source").evaluate((e, w) => {
    const at = e.value.indexOf(w);
    if (at < 0) throw new Error(`not in the source: ${w}`);
    e.focus();
    e.setSelectionRange(at, at + w.length);
  }, words);
const pitches = (page, kind = "picked") =>
  page.evaluate((k) => [...document.querySelectorAll(`#score g.note.${k}`)].map((n) => window.zhiyinPlayground.toolkit.getMIDIValuesForElement(n.id).pitch), kind);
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

test("words selected in the source light up in the score, and go out with the selection", async ({ page }) => {
  await open(page);
  await write(page, PIANO);
  await select(page, "D E");
  await expect.poll(() => pitches(page)).toEqual([62, 64]);
  await expect(page.locator("#score .ring")).toHaveCount(2);
  await select(page, "4 B4]"); // part of a chord is the whole chord
  await expect.poll(() => pitches(page)).toEqual([67, 71]);
  await select(page, "pno.lh: C3/2 D | E/1");
  await expect.poll(() => pitches(page)).toEqual([48, 50, 52]);
  await select(page, "piano"); // no note there
  await expect.poll(() => pitches(page)).toEqual([]);
  await select(page, "D E");
  await expect.poll(() => pitches(page)).toEqual([62, 64]);
  await page.locator("#source").press("ArrowRight");
  await expect.poll(() => pitches(page)).toEqual([]);
  await expect(page.locator("#score .ring")).toHaveCount(0);
});

test("the keyboard and the mouse select too", async ({ page }) => {
  await open(page);
  await write(page, "melody: C4/4 D E F");
  await page.locator("#source").press("End");
  await page.locator("#source").press("Shift+ArrowLeft");
  await expect.poll(() => pitches(page)).toEqual([65]);
  const word = await page.locator("#source-highlight .hl-length").first().boundingBox();
  await page.mouse.dblclick(word.x - 8, word.y + 8);
  await expect.poll(() => pitches(page)).toEqual([60]);
});

test("a click on a note marks its word and puts the cursor there; a click beside clears", async ({ page }) => {
  await open(page);
  await write(page, PIANO);
  await clickNote(page, 2);
  expect(await marks(page)).toEqual(["E"]);
  expect(await pitches(page)).toEqual([64]);
  const at = PIANO.indexOf("E F");
  expect(await page.locator("#source").evaluate((e) => [e.selectionStart, e.selectionEnd])).toEqual([at, at]);
  await page.waitForTimeout(100); // the cursor's own event must not clear it
  expect(await marks(page)).toEqual(["E"]);
  const score = await page.locator("#score").boundingBox();
  await page.mouse.click(score.x + 3, score.y + 3);
  await expect(page.locator("#source-links mark")).toHaveCount(0);
  expect(await pitches(page)).toEqual([]);
  await clickNote(page, 2);
  await page.keyboard.press("Escape");
  await expect(page.locator("#source-links mark")).toHaveCount(0);
});

test("a click on a chord's note is the whole chord", async ({ page }) => {
  await open(page);
  await write(page, "melody: C4/2 [E4 G4]");
  await clickNote(page, 1);
  expect(await marks(page)).toEqual(["[E4 G4]"]);
  expect((await pitches(page)).sort()).toEqual([64, 67]);
});

test("a rectangle over both hands marks the words of both", async ({ page }) => {
  await open(page);
  await write(page, PIANO);
  // From above the first note of the right hand to below the first note of the left.
  const [c4, d4, c3] = [await head(page, 0), await head(page, 1), await head(page, 4)];
  await page.mouse.move(c4.left - 6, c4.y - 24);
  await page.mouse.down();
  await page.mouse.move(d4.left + d4.width + 3, c3.y + 10, { steps: 6 });
  await expect(page.locator(".pick-frame")).toBeVisible();
  await page.mouse.up();
  await expect(page.locator(".pick-frame")).toHaveCount(0);
  expect(await marks(page)).toEqual(["C4/4", "D", "C3/2"]);
  expect((await pitches(page)).sort()).toEqual([48, 60, 62]);
});

test("one selection at a time: the score's ends the source's, and the other way round", async ({ page }) => {
  await open(page);
  await write(page, "melody: C4/4 D E F");
  await select(page, "D");
  await expect.poll(() => pitches(page)).toEqual([62]);
  await clickNote(page, 1); // the same note, now from the score
  expect(await marks(page)).toEqual(["D"]);
  expect(await page.locator("#source").evaluate((e) => e.selectionEnd - e.selectionStart)).toBe(0);
  await select(page, "E F");
  await expect.poll(() => pitches(page)).toEqual([64, 65]);
  expect(await marks(page)).toEqual([]);
});

test("ties and grace notes: each printed note has its own word", async ({ page }) => {
  await open(page);
  await write(page, "melody: C4/2 D~ | D/4 E acciaccatura { F4 G } A/2");
  const words = ["C4/2", "D~", "D/4", "E", "F4", "G", "A/2"];
  await expect(page.locator("#score g.note")).toHaveCount(words.length);
  for (const [i, word] of words.entries()) {
    await clickNote(page, i);
    expect(await marks(page), `note ${i + 1}`).toEqual([word]);
  }
});

test("in every tune, each printed note belongs to exactly one word, of its own name", async ({ page }) => {
  await open(page);
  const tunes = await page.evaluate(async () => (await import("./tunes.mjs")).TUNES.map((t) => t.text));
  expect(tunes.length).toBeGreaterThan(3);
  for (const text of tunes) {
    await write(page, text);
    await page.waitForTimeout(200);
    const wrong = await page.evaluate(async (text) => {
      const { compile, toolkit } = window.zhiyinPlayground;
      const source = document.getElementById("source");
      const words = [...new Map(compile(text).timeline.notes.map((n) => [n.from, n])).values()];
      const found = new Map();
      const wrong = [];
      for (const { from, to } of words) {
        source.setSelectionRange(from, to);
        source.dispatchEvent(new Event("select"));
        const lit = [...document.querySelectorAll("#score g.note.picked")];
        const word = text.slice(from, to);
        if (lit.length === 0) wrong.push(`${word} at ${from}: nothing lit`);
        for (const note of lit) {
          if (found.has(note.id)) wrong.push(`${word} at ${from}: also ${found.get(note.id)}`);
          found.set(note.id, word);
          const name = toolkit.getElementAttr(note.id).pname.toUpperCase();
          // A chord by its name, like `[G2 7]`, `home` or `q`, does not spell its notes.
          const spelled = /^[A-G]/.test(word) || /^\[([A-G][#b♯♭n]*\d? ?)+\]/.test(word);
          if (spelled && !word.includes(name)) wrong.push(`${word} at ${from}: ${name}`);
        }
      }
      const printed = document.querySelectorAll("#score g.note").length;
      if (printed !== found.size) wrong.push(`${printed} notes printed, ${found.size} found`);
      return wrong;
    }, text);
    expect(wrong, text.slice(0, 60)).toEqual([]);
  }
});

test("a narrower window keeps the highlight; an edit takes it away; an error has none", async ({ page }) => {
  await open(page);
  await write(page, "melody: C4/4 D E F");
  await clickNote(page, 1);
  await page.setViewportSize({ width: 900, height: 700 });
  await page.waitForTimeout(500);
  expect(await marks(page)).toEqual(["D"]);
  expect(await pitches(page)).toEqual([62]);
  await page.locator("#source").press("End");
  await page.locator("#source").pressSequentially(" | G/1");
  await expect(page.locator("#source-links mark")).toHaveCount(0);
  await expect(page.locator("#score .picked, #score .ring")).toHaveCount(0);
  await page.locator("#source").fill("melody: C4/4 D E H");
  await expect(page.locator("#score")).toHaveAttribute("data-state", "stale");
  await select(page, "D E");
  await clickNote(page, 0);
  await page.waitForTimeout(100);
  await expect(page.locator("#score .picked, #source-links mark")).toHaveCount(0);
});

test("a click brings a word far down into view in the source, a selection a line of the score", async ({ page }) => {
  await open(page);
  const bars = Array.from({ length: 100 }, (_, i) => `block ${i + 1}..${i + 1} {\n  melody: C4/8 D E F G A B C5\n}`).join("\n");
  await write(page, bars);
  await page.locator("#source").evaluate((e) => {
    e.focus();
    const at = e.value.lastIndexOf("G A B");
    e.setSelectionRange(at, at + 5);
  });
  await expect(page.locator("#score g.note.picked")).toHaveCount(3);
  await expect(page.locator("#score g.note.picked").first()).toBeInViewport();
  await page.locator("#source").evaluate((e) => (e.scrollTop = 0));
  await page.locator("#score g.note .notehead").last().scrollIntoViewIfNeeded();
  await clickNote(page, 799);
  expect(await marks(page)).toEqual(["C5"]);
  expect(await page.locator("#source").evaluate((e) => e.scrollTop)).toBeGreaterThan(1000);
});

test("the switch turns Highlight off, and the browser remembers; Spotlight has its own", async ({ page }) => {
  await open(page);
  await write(page, "melody: C4/4 D E F");
  const link = page.getByRole("switch", { name: "Highlight" });
  await expect(link).toHaveAttribute("aria-checked", "true");
  await select(page, "D E");
  await expect.poll(() => pitches(page)).toEqual([62, 64]);
  await link.click();
  await expect(link).toHaveAttribute("aria-checked", "false");
  expect(await pitches(page)).toEqual([]);
  await clickNote(page, 0);
  await expect(page.locator("#source-links mark")).toHaveCount(0);
  await page.reload();
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
  await expect(link).toHaveAttribute("aria-checked", "false");
  await expect(page.getByRole("switch", { name: "Spotlight" })).toHaveAttribute("aria-checked", "true");
});

test("Spotlight and Highlight show together, in different colours", async ({ page }) => {
  await open(page);
  await write(page, "tempo 60\nmelody: C4/4 D E F");
  await clickNote(page, 1);
  await page.evaluate(async () => {
    const { player, spotlight, compile } = window.zhiyinPlayground;
    const text = document.getElementById("source").value;
    Object.defineProperty(player, "playing", { value: true, configurable: true });
    Object.defineProperty(player, "position", { value: 0.5, configurable: true });
    spotlight.follow(text, compile(text).timeline);
    spotlight.start();
    const frame = () => new Promise((done) => requestAnimationFrame(done));
    await frame();
    await frame();
  });
  expect(await pitches(page, "sounding")).toEqual([60]);
  expect(await pitches(page, "picked")).toEqual([62]);
  expect(await marks(page)).toEqual(["D"]);
  expect(await page.locator("#source-marks mark").allTextContents()).toEqual(["C4/4"]);
  const colour = (selector) => page.locator(selector).first().evaluate((e) => getComputedStyle(e).color);
  expect(await colour("#score g.note.sounding")).not.toBe(await colour("#score g.note.picked"));
});

test.describe("on a phone", () => {
  test.use({ viewport: { width: 390, height: 800 }, hasTouch: true });
  test("a tap marks a note, and the bar over the score fits", async ({ page }) => {
    await open(page);
    await write(page, "melody: C4/4 D E F");
    await page.locator("#score g.note .notehead").nth(2).scrollIntoViewIfNeeded();
    const { x, y } = await head(page, 2);
    await page.touchscreen.tap(x, y);
    await expect.poll(() => marks(page)).toEqual(["E"]);
    const bar = await page.locator(".score-bar").boundingBox();
    const play = await page.locator("#play").boundingBox();
    expect(play.x + play.width).toBeLessThanOrEqual(bar.x + bar.width + 1);
    expect(play.height).toBeLessThan(40); // one line
  });
});
