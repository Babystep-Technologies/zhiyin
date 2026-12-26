// Contract 0.10, section 6, "Playground browser tests": P54 to P58 (F81).
import { expect, test } from "@playwright/test";

const GUITAR = `time 6/8
tempo 90
key E minor
part gt guitar
gt: r/2 r/8 E4/8 | G/4 A/8 B/8. C5/16 B4/8 | A/4 F/8 D/8. E/16 F/8 | G/4 E/8 E/8. D#/16 E/8 | F/4. B3/4 E4/8 | G/4 A/8 B/8. C5/16 B4/8 | A/4 F/8 D/8. E/16 F/8 | G/8. F/16 E/8 D#/8. C#/16 D#/8 | E/4. E`; // fixture 056a
const SUDDEN = "melody: p cresc { C5/4 D E F } ff | p G5/1"; // fixture 057a
const EIGHT_BARS = "final-rit on\nmelody: C4/1 | C | C | C | C | C | C | C"; // fixture 062a

async function open(page) {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
}

async function typeSource(page, text) {
  await page.locator("#source").fill(text);
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
}

/** When the last note starts, in seconds, as written and as performed. */
const lastNotes = (page, source) =>
  page.evaluate(async (src) => {
    const { readMidi } = await import(new URL("./midi.mjs", location.href).href);
    const { midi, performance } = window.zhiyinPlayground.compile(src);
    return { written: readMidi(midi).at(-1).start, performed: readMidi(performance).at(-1).start };
  }, source);

/** Keeps what the page plays, so that a test can listen to it. */
const keepSound = (page) =>
  page.addInitScript(() => {
    window.__sources = [];
    const start = AudioBufferSourceNode.prototype.start;
    AudioBufferSourceNode.prototype.start = function (when = 0) {
      const { sampleRate, duration } = this.buffer;
      window.__sources.push({ sampleRate, duration, left: this.buffer.getChannelData(0) });
      return start.call(this, when);
    };
  });
const play = async (page) => {
  await page.locator("#play").click();
  await expect.poll(() => page.evaluate(() => window.__sources.length), { timeout: 30_000 }).toBe(1);
};
/** How loud the sound that was played is between two moments, in seconds. */
const loudness = (page, from, to) =>
  page.evaluate(([from, to]) => {
    const { sampleRate, left } = window.__sources[0];
    const w = left.slice(Math.round(from * sampleRate), Math.round(to * sampleRate));
    return Math.sqrt(w.reduce((a, x) => a + x * x, 0) / w.length);
  }, [from, to]);

test("P54: All syntax has a 0.10 section above 0.9 with its two items", async ({ page }) => {
  await open(page);
  await page.locator("#whats-new-button").click();
  await expect(page.locator("#whats-new")).toBeVisible();
  const versions = await page.locator("#whats-new .version").evaluateAll((els) => els.map((el) => el.textContent));
  expect(versions.indexOf("0.10")).toBeGreaterThanOrEqual(0);
  expect(versions.indexOf("0.10")).toBeLessThan(versions.indexOf("0.9"));
  for (const topic of ["guitar", "sudden"]) {
    // Trying an example closes the panel, so open it again each time.
    if (!(await page.locator("#whats-new").isVisible())) await page.locator("#whats-new-button").click();
    const item = page.locator(`#whats-new li[data-topic="${topic}"]`);
    await expect(item).toHaveCount(1);
    const example = await item.locator("code.example").textContent();
    const out = await page.evaluate((src) => window.zhiyinPlayground.compile(src), example);
    expect(out.diagnostics.filter((d) => d.severity === "error"), example).toEqual([]);
    await item.locator("button.try").click();
    await expect(page.locator("#source")).toHaveValue(example);
  }
});

test("P55: a guitar has a treble clef with an 8 below and its name, and Play sounds", async ({ page }) => {
  await keepSound(page);
  await open(page);
  await typeSource(page, GUITAR);
  // Verovio draws music signs with SMuFL glyphs; U+E052 is the G clef with an 8 below.
  const clef = await page.locator("#score svg g.clef use").first().evaluate((use) => use.getAttribute("href") ?? use.getAttribute("xlink:href"));
  expect(clef).toMatch(/^#E052/);
  const label = page.locator("#score svg g.label").first();
  await expect(label).toHaveText("Guitar");
  const [name, staff] = await Promise.all([label.boundingBox(), page.locator("#score svg g.staff").first().boundingBox()]);
  expect(name.x + name.width).toBeLessThan(staff.x);
  await play(page);
  // The first note comes after five eighths of silence: 5/6 of a bar of 2 seconds.
  expect(await loudness(page, 1.7, 2)).toBeGreaterThan(0.001);
  expect(await loudness(page, 1.7, 2)).toBeGreaterThan(20 * (await loudness(page, 0.5, 1.5)));
});

test("P56: a hairpin arrives at ff before the barline, and p stands after it", async ({ page }) => {
  await open(page);
  await typeSource(page, SUDDEN);
  await expect(page.locator("#score svg g.hairpin")).toHaveCount(1);
  await expect(page.locator("#score svg g.dynam")).toHaveCount(3); // p, ff, p
  const { dynamics, hairpin, barline } = await page.evaluate(() => {
    const box = (el) => {
      const { left, right } = el.getBoundingClientRect();
      return { left, right };
    };
    return {
      dynamics: [...document.querySelectorAll("#score svg g.dynam")].map(box).sort((a, b) => a.left - b.left),
      hairpin: box(document.querySelector("#score svg g.hairpin")),
      barline: box(document.querySelector("#score svg g.barLine")),
    };
  });
  const [first, loud, soft] = dynamics;
  expect(first.right).toBeLessThanOrEqual(hairpin.left);
  expect(hairpin.right).toBeLessThanOrEqual(loud.left);
  expect(loud.right).toBeLessThan(barline.left);
  expect(soft.left).toBeGreaterThan(barline.right);
});

test("P57: Play slows down at the end of eight bars with final-rit on; the written sound does not", async ({ page }) => {
  await keepSound(page);
  await open(page);
  await typeSource(page, EIGHT_BARS);
  const { written, performed } = await lastNotes(page, EIGHT_BARS);
  expect(written).toBeCloseTo(14, 3);
  expect(performed).toBeCloseTo(14.27, 3);
  await play(page);
  // In what the page plays, the last note is heard from 14.270 seconds, not from 14.
  const before = await loudness(page, 14.22, 14.26);
  expect(await loudness(page, 14.28, 14.32)).toBeGreaterThan(3 * before);
  expect(await loudness(page, 14.01, 14.05)).toBeLessThan(3 * (await loudness(page, 13.95, 13.99)));
});

test("P58: Spotlight waits with the ending: bar 7 at 14.1 seconds, bar 8 at 14.4", async ({ page }) => {
  await open(page);
  await typeSource(page, EIGHT_BARS);
  // What is marked at a moment, on both sides, with the test holding the player's clock.
  const seenAt = (seconds) =>
    page.evaluate(async (at) => {
      const { player, spotlight, compile } = window.zhiyinPlayground;
      const text = document.getElementById("source").value;
      Object.defineProperty(player, "playing", { value: true, configurable: true });
      Object.defineProperty(player, "position", { value: at, configurable: true });
      spotlight.follow(text, compile(text).timeline);
      spotlight.start();
      const frame = () => new Promise((done) => requestAnimationFrame(done));
      await frame();
      await frame();
      const before = [];
      for (const n of document.getElementById("source-marks").firstElementChild.childNodes) {
        if (n.nodeName === "MARK") return { bar: before.join("").split("|").length, word: n.textContent, notes: lit() };
        before.push(n.textContent);
      }
      function lit() {
        return [...document.querySelectorAll("#score g.note")].flatMap((n, i) => (n.classList.contains("sounding") ? [i + 1] : []));
      }
      return null;
    }, seconds);
  expect(await seenAt(14.1)).toEqual({ bar: 7, word: "C", notes: [7] });
  expect(await seenAt(14.4)).toEqual({ bar: 8, word: "C", notes: [8] });
});
