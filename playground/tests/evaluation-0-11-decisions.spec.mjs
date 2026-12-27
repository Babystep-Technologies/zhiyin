// What Marshall decided after the evaluation of 0.11 (loops/0.11/QUESTIONS.md, Q15: E04, E08, E09).
import { expect, test } from "@playwright/test";

const open = async (page) => {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
};
const write = async (page, text) => {
  await page.locator("#source").fill(text);
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
};
const play = (page) => page.locator("#play");

// Play without sound: the test sees what would sound in window.sent, and sets the clock.
const silence = (page) =>
  page.evaluate(() => {
    const { player } = window.zhiyinPlayground;
    window.sent = [];
    window.clock = { playing: false, position: 0 };
    Object.defineProperty(player, "playing", { get: () => window.clock.playing, configurable: true });
    Object.defineProperty(player, "position", { get: () => window.clock.position, configurable: true });
    let changed;
    player.play = async (midi, onChange, { from = 0, to = null } = {}) => {
      window.sent.push({ from, to });
      window.clock = { playing: true, position: from };
      changed = onChange;
      onChange?.();
    };
    player.stop = player.pause = () => {
      window.clock.playing = false;
      changed?.();
    };
  });
const sent = (page) => page.evaluate(() => window.sent.at(-1));
const at = (page, seconds) =>
  page.evaluate(async (s) => {
    window.clock.position = s;
    for (let i = 0; i < 3; i++) await new Promise((done) => requestAnimationFrame(done));
  }, seconds);
const select = (page, words) =>
  page.locator("#source").evaluate((e, w) => {
    const from = e.value.indexOf(w);
    if (from < 0) throw new Error(`not in the source: ${w}`);
    e.focus();
    e.setSelectionRange(from, from + w.length);
  }, words);

const slide = (page, to) =>
  page.locator("#play-slider").evaluate((e, v) => {
    e.value = v;
    e.dispatchEvent(new Event("input"));
    e.dispatchEvent(new Event("change"));
  }, to);
const type = async (page, more) => {
  await page.locator("#source").evaluate((e) => e.setSelectionRange(e.value.length, e.value.length));
  await page.locator("#source").pressSequentially(more);
};
const THREE = "tempo 60\nmelody: C4/4 D E F | G A B C5 | D/1";

test("E04: the first key that breaks the text forgets the pause, and Play starts at the beginning", async ({ page }) => {
  await open(page);
  await write(page, THREE);
  await silence(page);
  await play(page).click();
  await at(page, 5);
  await play(page).click();
  await expect(play(page)).toHaveText(/Resume/);
  await type(page, " X");
  await expect(page.locator("#score")).toHaveAttribute("data-state", "stale");
  await expect(play(page)).toHaveText("▶ Play");
  await expect(page.locator("#play-where")).toHaveText("Bar 1 of 3");
  await play(page).click();
  expect(await sent(page)).toEqual({ from: 0, to: null });
});

test("E04: the first key that breaks the text forgets the part", async ({ page }) => {
  await open(page);
  await write(page, THREE);
  await silence(page);
  await select(page, "G A");
  await expect(play(page)).toHaveText(/Play part/);
  await type(page, " X");
  await expect(play(page)).toHaveText("▶ Play");
  await expect(page.locator("#play-clear")).toBeHidden();
});

test("E04: while the text has an error, the slider moves in the last good score", async ({ page }) => {
  await open(page);
  await write(page, THREE);
  await silence(page);
  await type(page, " X");
  await expect(page.locator("#score")).toHaveAttribute("data-state", "stale");
  await slide(page, 4);
  await expect(page.locator("#play-where")).toHaveText("Bar 2 of 3");
  await play(page).click();
  expect((await sent(page)).from).toBeCloseTo(4, 3);
  await slide(page, 8); // at once, while it plays
  expect((await sent(page)).from).toBeCloseTo(8, 3);
  await at(page, 9);
  await play(page).click();
  await expect(play(page)).toHaveText(/Resume/);
  await play(page).click();
  expect((await sent(page)).from).toBeCloseTo(9, 3);
});

test("E08: with Highlight off, a rectangle in the score still chooses a part, without colours", async ({ page }) => {
  await open(page);
  await write(page, THREE);
  await silence(page);
  await page.locator("#highlight").click();
  const heads = page.locator("#score g.note .notehead");
  const [a, b] = [await heads.nth(1).boundingBox(), await heads.nth(2).boundingBox()];
  await page.mouse.move(a.x - 5, a.y - 25);
  await page.mouse.down();
  await page.mouse.move(b.x + b.width + 5, b.y + 25, { steps: 4 });
  await page.mouse.up();
  await expect(play(page)).toHaveText(/Play part/);
  await expect(page.locator("#score .picked")).toHaveCount(0);
  await expect(page.locator("#source-links mark")).toHaveCount(0);
  await play(page).click();
  expect(await sent(page)).toEqual({ from: 1, to: 3 });
  await play(page).click();
  await page.keyboard.press("Escape");
  await expect(play(page)).not.toHaveText(/part/);
});

test("E09: a click in the source leaves Follow on; scrolling or typing there puts it aside", async ({ page }) => {
  await open(page);
  await write(page, `tempo 60\nmelody: ${Array(60).fill("C4/4 D E F").join(" | ")}`);
  await silence(page);
  const follow = page.locator("#follow");
  const source = page.locator("#source");
  await play(page).click();
  await source.click({ position: { x: 90, y: 30 } });
  await expect(follow).toHaveAttribute("aria-checked", "true");
  // The scroll bar, or a selection dragged past the edge: the box moves under a pressed pointer.
  const box = await source.boundingBox();
  await page.mouse.move(box.x + 90, box.y + 30);
  await page.mouse.down();
  await source.evaluate(async (e) => {
    e.scrollTop = e.scrollTop > 50 ? 0 : 100;
    for (let i = 0; i < 3; i++) await new Promise((done) => requestAnimationFrame(done));
  });
  await page.mouse.up();
  await expect(follow).toHaveAttribute("aria-checked", "false");
  await follow.click();
  await expect(follow).toHaveAttribute("aria-checked", "true");
  await page.mouse.move(box.x + 90, box.y + 30); // not over the player, which scrolls nothing
  await page.mouse.wheel(0, 60);
  await expect(follow).toHaveAttribute("aria-checked", "false");
  await follow.click();
  await source.press("ArrowRight");
  await expect(follow).toHaveAttribute("aria-checked", "false");
});
