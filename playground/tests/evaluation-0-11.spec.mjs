// What the evaluation of 0.11 found in the player (loops/0.11/EVALUATION.md, E01 to E06).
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
const line = (page) => page.locator("#score .play-line:not(.start)");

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
const middle = async (locator) => {
  const box = await locator.boundingBox();
  return box.x + box.width / 2;
};
const select = (page, words) =>
  page.locator("#source").evaluate((e, w) => {
    const from = e.value.indexOf(w);
    if (from < 0) throw new Error(`not in the source: ${w}`);
    e.focus();
    e.setSelectionRange(from, from + w.length);
  }, words);

for (const [text, words, to] of [
  ["tempo 60\nmelody: C4/2 D~ | D/2 E", "D~", 6],
  ["tempo 60\nmelody: [C4 E4]/2~ [C4 E4]/2 | C4/1", "[C4 E4]/2~", 4],
  ["tempo 60\nmelody: C4/1~ | C4/1~ | C4/2 D", "C4/1~", 10],
  ["tempo 60\nmelody: C4/2 D | E/2 F", "D", 4],
]) {
  test(`E01: a part sounds its tied notes to their end: ${words} of ${text.split("\n")[1]}`, async ({ page }) => {
    await open(page);
    await write(page, text);
    await silence(page);
    await select(page, words);
    await play(page).click();
    expect((await sent(page)).to).toBeCloseTo(to, 6);
  });
}

for (const [what, bar, small] of [
  ["one small note", "C5/4 acciaccatura { D5 } C5/2.", 1],
  ["two small notes", "C5/4 acciaccatura { D5 E5 } C5/2.", 2],
  ["four small notes", "C5/4 acciaccatura { D5 E5 F5 G5 } C5/2.", 4],
  ["an appoggiatura", "C5/4 appoggiatura { D5/8 } C5/2 D5/4", 1],
]) {
  test(`E02: the line is on the note after ${what} when it starts`, async ({ page }) => {
    await open(page);
    await write(page, `tempo 60\nmelody: ${bar}`);
    await silence(page);
    const note = await middle(page.locator("#score g.note .notehead").nth(1 + small));
    await play(page).click();
    await at(page, 1);
    expect(Math.abs((await middle(line(page))) - note)).toBeLessThan(2);
  });
}

test("E02: the line never goes back when another staff has small notes", async ({ page }) => {
  await open(page);
  await write(page, "tempo 60\ntime 5/8\npart a flute\npart b cello\na: C5/8 acciaccatura { C5 F5 } [C5 E5]/2\nb: C3/4~ C3/8 [C3 E3]/8.. E3/32");
  await silence(page);
  await play(page).click();
  const seen = [];
  for (let s = 0; s < 2.5; s += 0.125) {
    await at(page, s);
    seen.push(await middle(line(page)));
  }
  expect(seen).toEqual([...seen].sort((a, b) => a - b));
  expect(new Set(seen).size).toBe(seen.length);
});

for (const focus of ["the source", "Play"]) {
  test(`E03: Escape takes away a part selected in the source, with the focus on ${focus}`, async ({ page }) => {
    await open(page);
    await write(page, "tempo 60\nmelody: C4/4 D E F");
    await silence(page);
    await select(page, "D E");
    await expect(play(page)).toHaveText(/Play part/);
    if (focus === "Play") await play(page).focus();
    await page.keyboard.press("Escape");
    await expect(play(page)).not.toHaveText(/part/);
    await play(page).click();
    expect(await sent(page)).toEqual({ from: 0, to: null });
  });
}

test("E05: Page Down after a click on Play puts Follow aside; keys on the slider do not", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await open(page);
  await write(page, `tempo 60\nmelody: ${Array(60).fill("C4/4 D E F").join(" | ")}`);
  await silence(page);
  await play(page).click();
  await page.locator("#play-slider").focus();
  await page.keyboard.press("ArrowRight");
  await expect(page.locator("#follow")).toHaveAttribute("aria-checked", "true");
  await play(page).focus();
  await page.keyboard.press("PageDown");
  await expect(page.locator("#follow")).toHaveAttribute("aria-checked", "false");
});

test("E06: another tune chosen while the sounds load stops the first", async ({ page }) => {
  let release;
  const held = new Promise((done) => (release = done));
  await page.route(/\.sf[23]/, async (route) => {
    await held;
    await route.continue();
  });
  await open(page);
  await play(page).click();
  await expect(play(page)).toHaveAttribute("data-state", "loading");
  await page.locator("#tune-next").click();
  await expect(play(page)).toHaveAttribute("data-state", "idle");
  release();
  await page.waitForTimeout(1500);
  expect(await page.evaluate(() => window.zhiyinPlayground.player.playing)).toBe(false);
});
