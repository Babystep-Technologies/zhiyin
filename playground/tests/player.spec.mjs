// The player along the bottom (contract 0.11, D9): pause, the line that follows the music, playing
// from a place, playing only a selected part, and Follow.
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
const where = (page) => page.locator("#play-where");
const line = (page) => page.locator("#score .play-line:not(.start)");
const flag = (page) => page.locator("#score .play-line.start");

// Play without sound: what would sound is kept in window.sent, and the test sets the clock.
const silence = (page) =>
  page.evaluate(async () => {
    const { readMidi } = await import("./midi.mjs");
    const { player } = window.zhiyinPlayground;
    window.sent = [];
    window.sentOns = []; // how many note-on events are in each file, counted byte by byte
    const ons = (bytes) => bytes.filter((b, i) => b >> 4 === 9 && bytes[i + 1] < 128 && bytes[i + 2] > 0 && bytes[i + 2] < 128).length;
    window.clock = { playing: false, position: 0 };
    Object.defineProperty(player, "playing", { get: () => window.clock.playing, configurable: true });
    Object.defineProperty(player, "position", { get: () => window.clock.position, configurable: true });
    let changed;
    player.play = async (midi, onChange, { from = 0, to = null } = {}) => {
      window.sentOns.push(ons(midi));
      window.sent.push({ from, to, notes: readMidi(midi).map(({ key, start, end }) => ({ key, start, end })) });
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
const keys = async (page) => (await sent(page)).notes.map((n) => n.key);
const frames = (page) =>
  page.evaluate(async () => {
    for (let i = 0; i < 3; i++) await new Promise((done) => requestAnimationFrame(done));
  });
const at = async (page, seconds) => {
  await page.evaluate((s) => (window.clock.position = s), seconds);
  await frames(page);
};
const head = async (page, n) => {
  const box = await page.locator("#score g.note .notehead").nth(n).boundingBox();
  return { x: box.x + box.width / 2, y: box.y + box.height / 2 };
};
const clickNote = async (page, n) => {
  const { x, y } = await head(page, n);
  await page.mouse.click(x, y);
};
const select = (page, words) =>
  page.locator("#source").evaluate((e, w) => {
    const from = e.value.indexOf(w);
    if (from < 0) throw new Error(`not in the source: ${w}`);
    e.focus();
    e.setSelectionRange(from, from + w.length);
  }, words);
// Clicks a length in the source, which has a colour and so an element of its own to aim at.
const clickLength = async (page, n) => {
  const box = await page.locator("#source-highlight .hl-length").nth(n).boundingBox();
  await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2);
};
const middle = async (locator) => {
  const box = await locator.boundingBox();
  return box.x + box.width / 2;
};
const PIANO = "tempo 60\npart pno piano\npno.rh: C4/4 D E F | G/2 A\npno.lh: C3/2 D | E/1";
const LONG = `tempo 60\nmelody: ${Array(60).fill("C4/4 D E F").join(" | ")}`;

test("P65: Pause keeps the place, and Resume goes on from there", async ({ page }) => {
  await open(page);
  await write(page, "tempo 60\nmelody: C4/4 D E F | G A B C5");
  await play(page).click();
  await page.waitForFunction(() => window.zhiyinPlayground.player.position > 0.6, null, { timeout: 30_000 });
  await expect(play(page)).toHaveText(/Pause/);
  await play(page).click();
  await expect(play(page)).toHaveText(/Resume/);
  await expect(play(page)).toHaveAttribute("data-state", "idle");
  await expect(line(page)).toBeVisible();
  const stopped = Number(await page.locator("#play-slider").inputValue());
  expect(stopped).toBeGreaterThan(0.5);
  await page.waitForTimeout(300); // time passes, the music does not
  expect(Number(await page.locator("#play-slider").inputValue())).toBe(stopped);
  await play(page).click();
  await page.waitForFunction(() => window.zhiyinPlayground.player.playing);
  const position = await page.evaluate(() => window.zhiyinPlayground.player.position);
  expect(position).toBeGreaterThan(stopped - 0.1);
  expect(position).toBeLessThan(stopped + 1);
  await page.locator("#to-start").click(); // from bar 1 again, still playing
  await page.waitForFunction((s) => window.zhiyinPlayground.player.playing && window.zhiyinPlayground.player.position < s, stopped);
});

test("P66: the line stands on the note that sounds, and moves between notes", async ({ page }) => {
  await open(page);
  await write(page, PIANO);
  await silence(page);
  await expect(line(page)).toBeHidden();
  await play(page).click();
  for (const [seconds, note] of [[0, 0], [1, 1], [3, 3], [4, 6]]) {
    await at(page, seconds);
    const x = await middle(page.locator("#score g.note").and(page.locator(`#${await noteAt(page, seconds)}`)).locator(".notehead"));
    expect(Math.abs((await middle(line(page))) - x), `second ${seconds}, note ${note}`).toBeLessThan(2);
  }
  await expect(where(page)).toHaveText("Bar 2 of 2");
  await at(page, 1);
  const one = await middle(line(page));
  await at(page, 1.5);
  const between = await middle(line(page));
  await at(page, 2);
  const two = await middle(line(page));
  expect(between - one).toBeGreaterThan(3);
  expect(two - between).toBeGreaterThan(3);
  const box = await line(page).boundingBox();
  const staves = await page.locator("#score g.staff").evaluateAll((s) => s.map((e) => e.getBoundingClientRect()).map((b) => [b.top, b.bottom]));
  expect(box.y).toBeLessThanOrEqual(Math.min(...staves.map((s) => s[0]))); // over both staves
  expect(box.y + box.height).toBeGreaterThanOrEqual(Math.max(...staves.map((s) => s[1])) - 1);
});
const noteAt = (page, quarter) =>
  page.evaluate((q) => window.zhiyinPlayground.toolkit.renderToTimemap().find((m) => m.qstamp === q).on[0], quarter);

test("P67: a click on a note or a word is where Play starts", async ({ page }) => {
  await open(page);
  await write(page, "tempo 60\nmelody: C4/4 D/4 E/4 F/4 | G/2 A/2");
  await silence(page);
  await play(page).click(); // typing chose no place
  expect((await sent(page)).from).toBe(0);
  await play(page).click();
  await clickNote(page, 2);
  await expect(flag(page)).toBeVisible();
  await play(page).click();
  expect(await sent(page)).toMatchObject({ from: 2, to: null });
  expect(await keys(page)).toHaveLength(6); // everything after it sounds
  await play(page).click();
  await clickLength(page, 4);
  await expect(where(page)).toHaveText("Bar 2 of 2");
  await play(page).click();
  expect((await sent(page)).from).toBe(4);
  await play(page).click();
  await page.locator("#highlight").click(); // the Highlight switch does not matter
  await clickNote(page, 1);
  await play(page).click();
  expect((await sent(page)).from).toBe(1);
  await play(page).click();
  await page.locator("#to-start").click();
  await expect(flag(page)).toBeHidden();
  await play(page).click();
  expect((await sent(page)).from).toBe(0);
});

test("P68: only what is selected in the source plays, one hand or both", async ({ page }) => {
  await open(page);
  await write(page, PIANO);
  await silence(page);
  await select(page, "D | E/1"); // the left hand alone
  await expect(play(page)).toHaveText(/Play part/);
  await expect(page.locator("#play-part")).toBeVisible();
  await play(page).click();
  expect(await sent(page)).toMatchObject({ from: 2, to: 8 });
  expect(await keys(page)).toEqual([50, 52]);
  await at(page, 4.5); // Spotlight leaves the silent hand alone
  await expect(page.locator("#score g.note.sounding")).toHaveCount(1);
  expect(await page.locator("#source-marks mark").allTextContents()).toEqual(["E/1"]);
  await play(page).click();
  await select(page, "G/2 A\npno.lh: C3/2");
  await play(page).click();
  expect((await keys(page)).sort()).toEqual([48, 67, 69]);
  await play(page).click();
  await page.locator("#play-clear").click();
  await expect(page.locator("#play-clear")).toBeHidden();
  await play(page).click();
  expect(await keys(page)).toHaveLength(9);
});

test("P69: a rectangle in the score plays as a part, and Escape takes it away", async ({ page }) => {
  await open(page);
  await write(page, PIANO);
  await silence(page);
  const first = await head(page, 1);
  const last = await head(page, 2);
  await page.mouse.move(first.x - 12, first.y - 25);
  await page.mouse.down();
  await page.mouse.move(last.x + 12, last.y + 18, { steps: 4 });
  await page.mouse.up();
  await play(page).click();
  expect(await sent(page)).toMatchObject({ from: 1, to: 3 });
  expect(await keys(page)).toEqual([62, 64]);
  await play(page).click();
  await page.keyboard.press("Escape");
  await expect(play(page)).not.toHaveText(/part/);
});

test("a part keeps a tied note whole, small notes, and one of two hands on the same key", async ({ page }) => {
  await open(page);
  await write(page, "tempo 60\nmelody: C4/2 D~ | D/2 E");
  await silence(page);
  await select(page, "D/2 E");
  await play(page).click();
  expect(await keys(page)).toEqual([62, 64]);
  expect((await sent(page)).from).toBe(2); // where the tied note is struck
  await play(page).click();
  await write(page, "tempo 60\npart pno piano\npno.rh: C4/2 E\npno.lh: C4/2 G3");
  await select(page, "C4/2 G3");
  await play(page).click();
  expect((await keys(page)).sort()).toEqual([55, 60]);
  await play(page).click();
  await select(page, "E");
  await play(page).click();
  expect(await keys(page)).toEqual([64]);
  expect(await page.evaluate(() => window.sentOns.at(-1))).toBe(1); // no key both hands struck is left over
  await play(page).click();
  await write(page, "tempo 60\nornaments modern\nmelody: C4/2 acciaccatura { D5/16 } C5/2");
  await select(page, "acciaccatura { D5/16 } C5/2");
  await play(page).click();
  const part = await sent(page);
  expect(part.notes.map((n) => n.key)).toEqual([74, 72]);
  expect(part.from).toBeLessThanOrEqual(part.notes[0].start + 1e-6); // the small note is not cut
});

test("P70: the slider goes to any bar, also while it plays", async ({ page }) => {
  await open(page);
  await write(page, LONG);
  await silence(page);
  const slider = page.locator("#play-slider");
  const box = await slider.boundingBox();
  await page.mouse.click(box.x + box.width / 2, box.y + box.height - 11);
  await expect(where(page)).toHaveText(/Bar (30|31) of 60/);
  await expect(slider).toHaveAttribute("aria-valuetext", /Bar (30|31) of 60/);
  await play(page).click();
  expect(Math.abs((await sent(page)).from - 120)).toBeLessThan(2);
  await page.mouse.click(box.x + box.width / 4, box.y + box.height - 11);
  await expect.poll(() => page.evaluate(() => window.sent.length)).toBe(2);
  expect(Math.abs((await sent(page)).from - 60)).toBeLessThan(2);
  const labels = await page.locator("#play-bars span").allTextContents();
  expect(labels[0]).toBe("1");
  expect(labels.length).toBeLessThanOrEqual(13);
});

test("P71: Follow scrolls the page and the source to the music, until the person scrolls", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await open(page);
  await write(page, LONG);
  await silence(page);
  await page.evaluate(() => {
    window.scrollTo(0, 0);
    document.getElementById("source").scrollTop = 0;
  });
  await page.locator("#spotlight").click(); // Follow needs no Spotlight
  await play(page).click();
  await at(page, 230);
  const inView = async () => {
    const l = await line(page).boundingBox();
    const top = await page.locator(".alpha").evaluate((e) => e.offsetHeight);
    const bottom = (await page.locator("#player").boundingBox()).y;
    return l.y >= top && l.y + l.height <= bottom;
  };
  expect(await inView()).toBe(true);
  expect(await page.evaluate(() => window.scrollY)).toBeGreaterThan(100);
  expect(await page.locator("#source").evaluate((e) => e.scrollTop)).toBeGreaterThan(50);
  await page.mouse.move(900, 300);
  await page.mouse.wheel(0, -3000);
  await expect(page.locator("#follow")).toHaveAttribute("aria-checked", "false");
  await expect.poll(() => page.evaluate(() => window.scrollY)).toBe(0);
  await at(page, 239);
  expect(await page.evaluate(() => window.scrollY)).toBe(0); // it is left where the person put it
  await page.locator("#follow").click();
  await expect(page.locator("#follow")).toHaveAttribute("aria-checked", "true");
  await frames(page);
  expect(await inView()).toBe(true);
  await page.evaluate(() => document.activeElement.blur());
  await page.keyboard.press("PageUp"); // the keyboard scrolls too
  await expect(page.locator("#follow")).toHaveAttribute("aria-checked", "false");
});

test("Follow turned off stays off, and is remembered", async ({ page }) => {
  await open(page);
  await write(page, LONG);
  await silence(page);
  await page.locator("#follow").click();
  await page.evaluate(() => window.scrollTo(0, 0));
  await play(page).click();
  await at(page, 230);
  expect(await page.evaluate(() => window.scrollY)).toBe(0);
  await expect(page.locator("#follow")).toHaveAttribute("aria-checked", "false");
  await open(page);
  await expect(page.locator("#follow")).toHaveAttribute("aria-checked", "false");
});

test("P72: an edit forgets the place, the part and the pause", async ({ page }) => {
  await open(page);
  await write(page, PIANO);
  await silence(page);
  await select(page, "D | E/1");
  await play(page).click();
  await at(page, 3);
  await play(page).click();
  await expect(play(page)).toHaveText(/Resume/);
  await write(page, `${PIANO}\n`);
  await expect(play(page)).toHaveText("▶ Play");
  await expect(line(page)).toBeHidden();
  await play(page).click();
  expect(await sent(page)).toMatchObject({ from: 0, to: null });
  expect(await keys(page)).toHaveLength(9);
});

test("on a phone the player fits, with everything in reach", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await open(page);
  await write(page, PIANO);
  await select(page, "D | E/1");
  await expect(page.locator("#play-clear")).toBeVisible();
  for (const id of ["to-start", "play", "play-slider", "play-clear", "follow"]) {
    const box = await page.locator(`#${id}`).boundingBox();
    expect(box.x, id).toBeGreaterThanOrEqual(0);
    expect(box.x + box.width, id).toBeLessThanOrEqual(390);
    expect(box.y + box.height, id).toBeLessThanOrEqual(844);
  }
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(390);
});
