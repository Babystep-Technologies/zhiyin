// What the evaluation of 0.12 found in the playground (loops/0.12/EVALUATION.md, E01, E02, E04, E05; Q25):
// the new signs together, in both hands.
import { expect, test } from "@playwright/test";

const open = async (page) => {
  const faults = [];
  page.on("pageerror", (e) => faults.push(e.message));
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
  return faults;
};
const write = async (page, text) => {
  await page.locator("#source").fill(text);
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
};
const pitches = (page, kind) =>
  page.evaluate((k) => [...document.querySelectorAll(`#score g.note.${k}`)].map((n) => window.zhiyinPlayground.toolkit.getMIDIValuesForElement(n.id).pitch).sort((a, b) => a - b), kind);
/** The text's words in the order they are written, with their times in seconds. */
const words = (page, text) =>
  page.evaluate((t) => {
    const { notes, tempos } = window.zhiyinPlayground.compile(t).timeline;
    const seconds = (q) => {
      const { start, seconds, quarter } = tempos.findLast((m) => m.start <= q);
      return seconds + (q - start) * quarter;
    };
    return notes.map((n) => ({ from: n.from, to: n.to, word: t.slice(n.from, n.to), start: seconds(n.start), end: seconds(n.end) })).sort((a, b) => a.from - b.from);
  }, text);
const silence = (page) =>
  page.evaluate(() => {
    const { player } = window.zhiyinPlayground;
    window.clock = { playing: false, position: 0 };
    let changed;
    Object.defineProperty(player, "playing", { get: () => window.clock.playing, configurable: true });
    Object.defineProperty(player, "position", { get: () => window.clock.position, configurable: true });
    player.play = async (_, onChange, { from = 0 } = {}) => {
      window.sent = { from };
      window.clock = { playing: true, position: from };
      changed = onChange;
      onChange?.();
    };
    player.stop = player.pause = () => {
      window.clock.playing = false;
      changed?.();
    };
  });
const at = (page, seconds) =>
  page.evaluate(async (s) => {
    window.clock.position = s;
    for (let i = 0; i < 3; i++) await new Promise((done) => requestAnimationFrame(done));
  }, seconds);

// Each text, and the pitch of every word in the order they are written.
const TEXTS = [
  {
    what: "a trill over triplets, whose end meets the left hand's C",
    text: "tempo 60\npart pno piano\npno.rh: D5/4!tr trill-end { C5 D } D5/2.!tr trill-end { C5 }\npno.lh: triplet { E4/8 G4 C5 } G4/2.",
    pitches: [74, 72, 74, 74, 72, 64, 67, 72, 67],
  },
  {
    what: "a trill's end, then more notes",
    text: "tempo 60\npart pno piano\npno.rh: D5/4!tr trill-end { C5 D } E5/4 D5/2\npno.lh: triplet { E4/8 G4 C5 } C4/4 G4/2",
    pitches: [74, 72, 74, 76, 74, 64, 67, 72, 60, 67],
  },
  { what: "a run of three in 5/8", text: "tempo 60\ntime 5/8\nmelody: run 5/8 { A5 G4 B4 } | C5/4 D/8 E F | G/4 A/4. | B/8 C/2", pitches: [81, 67, 71, 72, 74, 76, 77, 79, 81, 83, 72] },
  { what: "a run of seven in 9/8", text: "tempo 60\ntime 9/8\nmelody: run 9/8 { C5 D E F G A B } | C6/4. B5 A", pitches: [72, 74, 76, 77, 79, 81, 83, 84, 83, 81] },
  {
    what: "a run of three in 5/8 against eighths",
    text: "tempo 60\ntime 5/8\npart pno piano\npno.rh: run 5/8 { A5 G5 B5 } | C5/4 D/4.\npno.lh: C3/8 D E F G | run 5/8 { A3 G3 B3 }",
    pitches: [81, 79, 83, 72, 74, 48, 50, 52, 53, 55, 57, 55, 59],
  },
  { what: "a tie out of a run", text: "tempo 60\nmelody: C5/4 8vb { run 1/4 { A4 E D~ } D } C/4", pitches: [72, 69, 64, 62, 62, 60] },
  { what: "a tie out of a longer run", text: "tempo 60\nmelody: C5/8 run 3/8 { A4 E D C D E D C F D C D~ } D C/4 C/8", pitches: [72, 69, 64, 62, 60, 62, 64, 62, 60, 65, 62, 60, 62, 62, 60, 60] },
  { what: "ties into, through and out of a run", text: "tempo 60\nmelody: C5/4 D~ run 1/4 { D~ D~ D~ } D", pitches: [72, 74, 74, 74, 74, 74] },
  { what: "a short tied note before a trill's end", text: "tempo 60\nmelody: D5/2.!tr~ D/8 trill-end { C D E F } E/8", pitches: [74, 74, 72, 74, 76, 77, 76] },
];

for (const { what, text, pitches: expected } of TEXTS) {
  test(`Highlight, Spotlight and the line: ${what}`, async ({ page }) => {
    const faults = await open(page);
    await silence(page);
    await write(page, text);
    const all = await words(page, text);
    expect(all).toHaveLength(expected.length);
    for (const [i, w] of all.entries()) {
      expect(w.end, w.word).toBeGreaterThan(w.start);
      await page.locator("#source").evaluate((e, { from, to }) => {
        e.focus();
        e.setSelectionRange(from, to);
      }, w);
      await expect.poll(() => pitches(page, "picked"), { message: `${w.word}, word ${i + 1}` }).toEqual([expected[i]]);
    }
    await page.locator("#play-clear").click();
    await page.locator("#play").click();
    let before = 0;
    for (const time of [...new Set(all.flatMap((w) => [w.start + 1e-3, (w.start + w.end) / 2]))].sort((a, b) => a - b)) {
      await at(page, time);
      const marks = await page.locator("#source-marks mark").allTextContents();
      const lit = await pitches(page, "sounding");
      expect(marks.length, `at ${time}`).toBe(lit.length);
      // The pitches of the marked words are those of the notes that are lit.
      const marked = marks.map((m) => all.flatMap((w, i) => (w.word === m && w.start <= time && time < w.end ? [expected[i]] : [])));
      expect([...marked.flat()].filter((p) => !lit.includes(p)), `at ${time}: ${marks}`).toEqual([]);
      const x = (await page.locator("#score .play-line:not(.start)").boundingBox()).x;
      expect(x, `at ${time}`).toBeGreaterThanOrEqual(before - 0.5);
      before = x;
    }
    expect(faults).toEqual([]);
  });
}

test("a run prints its number, and a click after it starts there", async ({ page }) => {
  await open(page);
  await silence(page);
  await write(page, "tempo 60\ntime 9/8\nmelody: run 9/8 { C5 D E F G A B } | C6/4. B5 A | run 9/8 { C5 D E F G A B C6 D E F }");
  const numbers = () => page.locator("#score g.tupletNum").evaluateAll((all) => all.map((g) => [...g.querySelectorAll("[data-digit]")].map((d) => d.dataset.digit).join("") || [...g.querySelectorAll("use")].map((u) => (u.getAttribute("href") ?? u.getAttribute("xlink:href")).slice(4, 5)).join("")));
  expect(await numbers()).toEqual(["7", "11"]);
  for (const g of await page.locator("#score g.tupletNum").all()) expect((await g.boundingBox()).width).toBeGreaterThan(2);
  const starts = (await words(page, await page.locator("#source").inputValue())).map((w) => w.start);
  const box = await page.locator("#score g.note .notehead").nth(7).boundingBox();
  await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2);
  await page.locator("#play").click();
  expect((await page.evaluate(() => window.sent)).from).toBeCloseTo(starts[7], 3);
});

test("a fault while the marks are drawn does not end them for the next text", async ({ page }) => {
  await open(page);
  await silence(page);
  await write(page, "tempo 60\nmelody: C5/4 D E F");
  await page.evaluate(() => {
    const { toolkit } = window.zhiyinPlayground;
    const real = toolkit.renderToTimemap;
    window.mend = () => (toolkit.renderToTimemap = real);
    toolkit.renderToTimemap = () => {
      window.faults = (window.faults ?? 0) + 1;
      throw new Error("made by the test");
    };
  });
  await page.locator("#play").click();
  await at(page, 0.5);
  expect(await page.evaluate(() => window.faults)).toBeGreaterThan(1); // in Spotlight and in the line
  await page.evaluate(() => window.mend());
  // The music goes on while the next text is written, as when another tune is picked.
  await write(page, "tempo 60\nmelody: G5/4 A B C6");
  await page.evaluate(() => (window.clock.playing = false));
  await at(page, 0);
  await page.locator("#play").click();
  await at(page, 1.5);
  expect(await pitches(page, "sounding")).toEqual([81]);
  await expect(page.locator("#score .play-line:not(.start)")).toBeVisible();
});
