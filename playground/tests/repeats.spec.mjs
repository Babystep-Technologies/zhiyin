// The playground follows the order played (contract 0.13, D12): the notes on the page are marked on
// every pass, the line goes back with the music, and the player says which time through it is.
import { expect, test } from "@playwright/test";

const open = async (page) => {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
};
const write = async (page, text) => {
  await page.locator("#source").fill(text);
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
  await expect(page.locator("#diagnostics li[data-severity=error]")).toHaveCount(0);
};
const play = (page) => page.locator("#play");
const where = (page) => page.locator("#play-where");
const line = (page) => page.locator("#score .play-line:not(.start)");

// Play without sound: what would sound is kept in window.sent, and the test sets the clock.
const silence = (page) =>
  page.evaluate(async () => {
    const { readMidi } = await import("./midi.mjs");
    const { player } = window.zhiyinPlayground;
    window.sent = [];
    window.clock = { playing: false, position: 0 };
    Object.defineProperty(player, "playing", { get: () => window.clock.playing, configurable: true });
    Object.defineProperty(player, "position", { get: () => window.clock.position, configurable: true });
    let changed;
    player.play = async (midi, onChange, { from = 0, to = null, skips = [] } = {}) => {
      const notes = readMidi(midi);
      window.sent.push({ from, to, skips, end: notes.end, notes: notes.map(({ key, start, end }) => ({ key, start, end })) });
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
/** Sets the clock to each time in turn, and says what the page shows then. */
const showAt = (page, seconds) =>
  page.evaluate(async (times) => {
    const out = [];
    const notes = [...document.querySelectorAll("#score g.note")];
    const middle = (e) => (e.getBoundingClientRect().left + e.getBoundingClientRect().right) / 2;
    for (const s of times) {
      window.clock.position = s;
      for (let i = 0; i < 3; i++) await new Promise((done) => requestAnimationFrame(done));
      const lit = notes.flatMap((n, i) => (n.classList.contains("sounding") ? [i] : []));
      out.push({
        lit,
        words: [...document.querySelectorAll("#source-marks mark")].map((m) => m.textContent),
        line: middle(document.querySelector("#score .play-line:not(.start)")),
        head: lit.length ? middle(notes[lit[0]].querySelector(".notehead")) : null,
        where: document.getElementById("play-where").textContent,
      });
    }
    return out;
  }, seconds);
const range = (from, to, step) => Array.from({ length: Math.round((to - from) / step) }, (_, i) => from + i * step);
const clickNote = async (page, n) => {
  const box = await page.locator("#score g.note .notehead").nth(n).boundingBox();
  await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2);
};
const select = (page, words) =>
  page.locator("#source").evaluate((e, w) => {
    const from = e.value.indexOf(w);
    if (from < 0) throw new Error(`not in the source: ${w}`);
    e.focus();
    e.setSelectionRange(from, from + w.length);
  }, words);

const REPEAT = "tempo 60\nmelody: |: C5/4 D E F :| G/4 A B C5";
// Played: the upbeat, 1, 2, 1, 3, 4, 5, the upbeat, 1, 3, 4.
const JUMPS = `tempo 60
time 3/4
block upbeat {
  melody: G4/4
}
block {
  melody: |: C5/4 D E | ending 1 { F/2. :| } ending 2 { G/2. } | A/2. fine | B/2 dc-al-fine
}`;

test("P81: on the second pass the same printed notes are marked, and the line goes back once", async ({ page }) => {
  await open(page);
  await write(page, REPEAT);
  await silence(page);
  await play(page).click();
  const seen = await showAt(page, range(0.02, 12, 1));
  expect(seen.map((s) => s.lit)).toEqual([0, 1, 2, 3, 0, 1, 2, 3, 4, 5, 6, 7].map((n) => [n]));
  expect(seen.map((s) => s.words[0])).toEqual(["C5/4", "D", "E", "F", "C5/4", "D", "E", "F", "G/4", "A", "B", "C5"]);
  for (const s of seen) expect(Math.abs(s.line - s.head)).toBeLessThan(3);
  const path = (await showAt(page, range(0, 12, 0.2))).map((s) => s.line);
  const back = path.flatMap((x, i) => (i > 0 && x < path[i - 1] - 1 ? [i] : []));
  expect(back).toEqual([20]); // 4 seconds in, and nowhere else
});

test("P82: the same with endings, an upbeat and D.C. al Fine", async ({ page }) => {
  await open(page);
  await write(page, JUMPS);
  await silence(page);
  await play(page).click();
  // [seconds it starts, the printed note]
  const order = [[0, 0], [1, 1], [2, 2], [3, 3], [4, 4], [7, 1], [8, 2], [9, 3], [10, 5], [13, 6], [16, 7], [18, 0], [19, 1], [20, 2], [21, 3], [22, 5], [25, 6]];
  const seen = await showAt(page, order.map(([s]) => s + 0.02));
  expect(seen.map((s) => s.lit)).toEqual(order.map(([, n]) => [n]));
  for (const s of seen) expect(Math.abs(s.line - s.head)).toBeLessThan(3);
  const path = (await showAt(page, range(0, 28, 0.25))).map((s) => s.line);
  const back = path.flatMap((x, i) => (i > 0 && x < path[i - 1] - 1 ? [i * 0.25] : []));
  expect(back).toEqual([7, 18]); // the repeat and the D.C.; over ending 1 it goes on to the right
  expect((await sent(page)).end).toBeCloseTo(28, 2);
});

test("P83: a click plays from the first pass, and a selected part plays once", async ({ page }) => {
  await open(page);
  await write(page, JUMPS);
  await silence(page);
  await clickNote(page, 2);
  await play(page).click();
  expect(await sent(page)).toMatchObject({ from: 2, to: null, skips: [] });
  await play(page).click();
  await page.locator("#source").evaluate((e) => {
    const at = e.value.indexOf("E |");
    e.focus();
    e.setSelectionRange(at, at);
    e.dispatchEvent(new MouseEvent("click"));
  });
  await play(page).click();
  await expect.poll(async () => (await sent(page)).from).toBe(3);
  await play(page).click();

  await select(page, "D E"); // played three times in the piece
  await play(page).click();
  expect(await sent(page)).toMatchObject({ from: 2, to: 4, skips: [] });
  expect(await keys(page)).toEqual([74, 76]);
  await play(page).click();

  // Both endings: the bar between them, played again, is passed over.
  await select(page, "D E | ending 1 { F/2. :| } ending 2 { G/2. }");
  await play(page).click();
  expect(await sent(page)).toMatchObject({ from: 2, to: 13, skips: [{ at: 7, to: 10 }] });
  expect(await keys(page)).toEqual([74, 76, 77, 79]);
  const seen = await showAt(page, [4.1, 10.1]);
  expect(seen.map((s) => s.lit)).toEqual([[4], [5]]);
  await play(page).click();

  // Out of a repeated section: the pass that goes on into the next bar, so that nothing is passed over.
  await write(page, REPEAT);
  await select(page, "E F :| G/4 A");
  await play(page).click();
  expect(await sent(page)).toMatchObject({ from: 6, to: 10, skips: [] });
  expect(await keys(page)).toEqual([76, 77, 79, 81]);
});

test("P84: the player says the bar and the pass, its slider covers the sound, and Follow goes back", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await open(page);
  await write(page, JUMPS);
  await silence(page);
  await expect(where(page)).toHaveText("Upbeat");
  await play(page).click();
  const seen = await showAt(page, [0.1, 1.1, 4.1, 7.1, 10.1, 13.1, 16.1, 18.1, 19.1, 22.1, 25.1]);
  expect(seen.map((s) => s.where)).toEqual([
    "Upbeat", "Bar 1 of 5", "Bar 2 of 5", "Bar 1 of 5, 2nd time", "Bar 3 of 5", "Bar 4 of 5", "Bar 5 of 5",
    "Upbeat, 2nd time", "Bar 1 of 5, 3rd time", "Bar 3 of 5, 2nd time", "Bar 4 of 5, 2nd time",
  ]);
  const slider = page.locator("#play-slider");
  const width = async (s) => (await showAt(page, [s]), (await slider.boundingBox()).width);
  expect(await width(7.1)).toBe(await width(1.1)); // "2nd time" does not push it
  expect(Number(await slider.getAttribute("max"))).toBe(28);
  expect((await sent(page)).end).toBeCloseTo(28, 2);
  await play(page).click();
  // Bar 1 is on the slider three times.
  expect((await page.locator("#play-bars span").allTextContents()).filter((t) => t === "1")).toHaveLength(3);

  const long = `tempo 60\nmelody: |: ${Array(60).fill("C4/4 D E F").join(" | ")} :|`;
  await write(page, long);
  await play(page).click();
  const lines = async () => (await line(page).boundingBox()).y;
  await showAt(page, [239]);
  const down = await page.evaluate(() => [window.scrollY, document.getElementById("source").scrollTop]);
  expect(down[0]).toBeGreaterThan(100);
  expect(down[1]).toBeGreaterThan(50);
  expect(await lines()).toBeGreaterThan(0);
  const [, back] = await showAt(page, [239.9, 240.1]);
  expect(back.where).toBe("Bar 1 of 60, 2nd time");
  const up = await page.evaluate(() => [window.scrollY, document.getElementById("source").scrollTop]);
  expect(up[0]).toBeLessThan(down[0] - 50);
  expect(up[1]).toBeLessThan(down[1]);
  const top = await page.locator(".alpha").evaluate((e) => e.offsetHeight);
  expect(await lines()).toBeGreaterThanOrEqual(top);
});

test("a tie into the second ending goes on to its own printed note", async ({ page }) => {
  await open(page);
  await write(page, "tempo 60\nmelody: |: D5/2 E~ | ending 1 { E/2 F :| } ending 2 { E/4 G D/2 }");
  await silence(page);
  await play(page).click();
  const seen = await showAt(page, [2.1, 4.1, 10.1, 12.1, 13.1]);
  expect(seen.map((s) => s.lit)).toEqual([[1], [2], [1], [4], [5]]);
  expect(seen.map((s) => s.words[0])).toEqual(["E~", "E/2", "E~", "E/4", "G"]);
});

test("the sound itself passes over what is not selected", async ({ page }) => {
  await open(page);
  await write(page, "tempo 240\nmelody: |: C5/1 | ending 1 { D/1 :| } ending 2 { E/1 }");
  await select(page, "D/1 :| } ending 2 { E/1");
  await play(page).click();
  // Ending 1 is seconds 1 to 2, ending 2 seconds 3 to 4.
  const seen = await page.evaluate(async () => {
    const { player } = window.zhiyinPlayground;
    const out = [];
    const until = performance.now() + 30_000;
    while (!player.playing && performance.now() < until) await new Promise((done) => setTimeout(done, 20));
    while (player.playing && performance.now() < until) {
      out.push(player.position);
      await new Promise((done) => requestAnimationFrame(done));
    }
    return out;
  });
  expect(seen.some((s) => s > 1.5 && s < 2)).toBe(true);
  expect(seen.filter((s) => s > 2.001 && s < 2.999)).toEqual([]);
  expect(seen.some((s) => s > 3.5)).toBe(true);
});
