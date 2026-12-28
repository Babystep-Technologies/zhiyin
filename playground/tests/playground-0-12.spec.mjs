// Contract 0.12, D13: P73 to P80 (F105). The heading, the 0.12 section of All syntax, the four pieces, and
// Highlight, Spotlight, the line and Follow with every new sign.
import { readFileSync } from "node:fs";
import { expect, test } from "@playwright/test";
import { TUNES } from "../src/tunes.mjs";

const TOPICS = ["triplet", "run", "voices", "pedal", "free", "small", "8va", "clef", "trill-end", "ornament-signs", "romantic"];

// One text for each new sign, and the words of its notes from left to right.
const SIGNS = [
  { sign: "a triplet and a tuplet", text: "melody: triplet { C5/8 D E } F/4 tuplet 5:4 { G/16 A B C6 D } E/4", words: ["C5/8", "D", "E", "F/4", "G/16", "A", "B", "C6", "D", "E/4"] },
  { sign: "a run", text: "melody: run 1/2 { C5 D E F G A B } C6/2", words: ["C5", "D", "E", "F", "G", "A", "B", "C6/2"] },
  { sign: "two voices", text: "melody.1: G5/2 F\nmelody.2: _/4 C5 D B4", words: ["G5/2", "C5", "F", "D", "B4"] },
  { sign: "the pedal", text: "part pno piano\npno.rh: R\npno.lh: ped C3/4 E ped G * C4", words: ["C3/4", "E", "G", "C4"] },
  { sign: "a free bar", text: "block 1 free {\n  melody: C5/4 D E F G A\n}\nblock 2 {\n  melody: B4/2 G4\n}", words: ["C5/4", "D", "E", "F", "G", "A", "B4/2", "G4"] },
  { sign: "small notes", text: "melody: C5/2 small { D/8 E F G }", words: ["C5/2", "D/8", "E", "F", "G"] },
  { sign: "8va and 8vb", text: "melody: C6/4 8va { D7 E } C6 | 8vb { D3 E3 } F4 G", words: ["C6/4", "D7", "E", "C6", "D3", "E3", "F4", "G"] },
  { sign: "changes of clef", text: "part pno piano\npno.rh: R\npno.lh: C3/4 clef treble E5 D clef bass B2", words: ["C3/4", "E5", "D", "B2"] },
  { sign: "the end of a trill", text: "melody: F5/2!tr trill-end { E5 G } A/2", words: ["F5/2!tr", "E5", "G", "A/2"] },
  { sign: "ornaments with signs", text: "melody: C5/2!turn[Db B=] D/2!tr[Eb]", words: ["C5/2!turn[Db B=]", "D/2!tr[Eb]"] },
  { sign: "the romantic style", text: "style romantic\nmelody: p C5/4 D E F | f G/1", words: ["C5/4", "D", "E", "F", "G/1"] },
].map((s) => ({ ...s, text: `tempo 60\n${s.text}` }));

const PIECES = [
  ["Für Elise", "079a-fur-elise"],
  ["Nocturne in E flat, Op. 9 No. 2", "080a-nocturne"],
  ["Prelude, Cello Suite No. 1", "081a-cello-prelude"],
  ["La Cucaracha", "082a-la-cucaracha"],
].map(([name, fixture]) => ({ name, text: readFileSync(new URL(`../../tests/fixtures/${fixture}/input.zy`, import.meta.url), "utf8") }));

const open = async (page) => {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
};
const write = async (page, text) => {
  await page.locator("#source").fill(text);
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current", { timeout: 15_000 });
};
// Play without sound: the test sets the clock, and what would sound is kept in window.sent.
const silence = (page) =>
  page.evaluate(() => {
    const { player } = window.zhiyinPlayground;
    window.clock = { playing: false, position: 0 };
    let changed;
    Object.defineProperty(player, "playing", { get: () => window.clock.playing, configurable: true });
    Object.defineProperty(player, "position", { get: () => window.clock.position, configurable: true });
    player.play = async (midi, onChange, { from = 0 } = {}) => {
      window.sent = { from, midi: Array.from(midi) };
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
const line = (page) => page.locator("#score .play-line:not(.start)");
const middle = (box) => box.x + box.width / 2;
/** The score's noteheads from left to right, line by line: the place in the page's own order, and where it is. */
const heads = (page) =>
  page.locator("#score g.note .notehead").evaluateAll((all) => {
    const systems = [...document.querySelectorAll("#score g.system")];
    return all
      .map((h, n) => ({ n, system: systems.indexOf(h.closest("g.system")), x: h.getBoundingClientRect().x }))
      .sort((a, b) => a.system - b.system || a.x - b.x || a.n - b.n)
      .map(({ n }) => n);
  });
/** The timeline's notes with their words, in the order they sound, and their times in seconds: a
 * performance speeds up and slows down a little, so a quarter at 60 is not always one second. */
const timeline = (page, text) =>
  page.evaluate((t) => {
    const { notes, tempos } = window.zhiyinPlayground.compile(t).timeline;
    const seconds = (q) => {
      const { start, seconds, quarter } = tempos.findLast((m) => m.start <= q);
      return seconds + (q - start) * quarter;
    };
    return notes.map((n) => ({ ...n, word: t.slice(n.from, n.to), start: seconds(n.start), end: seconds(n.end) })).sort((a, b) => a.start - b.start);
  }, text);

test("P73: the heading says 0.12, and All syntax has a 0.12 section with every new sign", async ({ page }) => {
  await open(page);
  await expect(page.locator("h1 .version")).toHaveText("0.12");
  await page.locator("#whats-new-button").click();
  await expect(page.locator("#whats-new")).toBeVisible();
  const versions = await page.locator("#whats-new .version").evaluateAll((els) => els.map((el) => el.textContent));
  expect(versions.slice(0, 2)).toEqual(["0.12", "0.11"]);
  for (const topic of TOPICS) {
    const item = page.locator(`#whats-new li[data-topic="${topic}"]`);
    await expect(item, topic).toHaveCount(1);
    const example = await item.locator("code.example").textContent();
    const out = await page.evaluate((src) => window.zhiyinPlayground.compile(src), example);
    expect(out.diagnostics, topic).toEqual([]);
    await item.locator("button.try").click();
    await expect(page.locator("#source"), topic).toHaveValue(example);
    await expect(page.locator("#score"), topic).toHaveAttribute("data-state", "current");
    await expect(page.locator("#score g.note").first(), topic).toBeVisible();
    await page.locator("#whats-new-button").click();
    await expect(page.locator("#whats-new")).toBeVisible();
  }
});

test("P74: with every new sign, a click on a note finds its word", async ({ page }) => {
  await open(page);
  for (const { sign, text, words } of SIGNS) {
    await write(page, text);
    const order = await heads(page);
    expect(order, sign).toHaveLength(words.length);
    const found = [];
    for (const n of order) {
      const box = await page.locator("#score g.note .notehead").nth(n).boundingBox();
      await page.mouse.click(middle(box), box.y + box.height / 2);
      await expect(page.locator("#score g.note.picked"), `${sign}, note ${n}`).toHaveCount(1);
      found.push(await page.locator("#source-links mark").textContent());
    }
    expect(found, sign).toEqual(words);
  }
});

test("P75: with every new sign, a selected word finds its note", async ({ page }) => {
  await open(page);
  for (const { sign, text, words } of SIGNS) {
    await write(page, text);
    const order = await heads(page);
    const notes = await timeline(page, text);
    const left = [...notes];
    for (const [i, word] of words.entries()) {
      const note = left.splice(left.findIndex((n) => n.word === word), 1)[0];
      await page.locator("#source").evaluate((e, { from, to }) => {
        e.focus();
        e.setSelectionRange(from, to);
      }, note);
      const picked = () => page.locator("#score g.note").evaluateAll((all) => all.flatMap((n, k) => (n.classList.contains("picked") ? [k] : [])));
      await expect.poll(picked, { message: `${sign}, ${word}` }).toEqual([order[i]]);
    }
  }
});

test("P76: with every new sign, Spotlight lights each note and its word in its turn", async ({ page }) => {
  await open(page);
  await silence(page);
  for (const { sign, text, words } of SIGNS) {
    await write(page, text);
    const notes = await timeline(page, text);
    expect(notes.map((n) => n.word).sort(), sign).toEqual([...words].sort());
    await page.locator("#play").click();
    for (const { word, start, end } of notes) {
      await at(page, (start + end) / 2);
      const now = notes.filter((n) => n.start <= (start + end) / 2 && (start + end) / 2 < n.end).map((n) => n.word);
      const marks = await page.locator("#source-marks mark").allTextContents();
      expect(marks.sort(), `${sign}, ${word}`).toEqual(now.sort());
      await expect(page.locator("#score g.note.sounding"), `${sign}, ${word}`).toHaveCount(now.length);
    }
    await page.locator("#play").click();
  }
});

test("P77: with every new sign, the line goes from note to note and never back", async ({ page }) => {
  await open(page);
  await silence(page);
  for (const { sign, text } of SIGNS) {
    await write(page, text);
    const notes = await timeline(page, text);
    await page.locator("#play").click();
    let before = 0;
    for (const start of [...new Set(notes.map((n) => n.start))]) {
      await at(page, start + 1e-3);
      await expect(line(page), sign).toBeVisible();
      const x = middle(await line(page).boundingBox());
      expect(x, `${sign}, at ${start}`).toBeGreaterThan(before);
      before = x;
      if (notes.every((n) => n.start !== start || n.grace)) continue; // it passes over grace notes, and those that end a trill
      const lit = await page.locator("#score g.note.sounding .notehead").evaluateAll((all) => all.map((h) => h.getBoundingClientRect()).map((b) => b.x + b.width / 2));
      expect(Math.min(...lit.map((h) => Math.abs(h - x))), `${sign}, at ${start}`).toBeLessThan(3);
    }
    await page.locator("#play").click();
  }
});

test("P78: the four pieces are in Try this music, whole and without a message", async ({ page }) => {
  await open(page);
  for (const { name, text } of PIECES) {
    const tune = TUNES.find((t) => t.name === name);
    expect(tune?.text.trim(), name).toBe(text.trim());
    const out = await page.evaluate((t) => window.zhiyinPlayground.compile(t), tune.text);
    expect(out.diagnostics, name).toEqual([]);
  }
});

test("P79: through each of the four pieces the line and Follow keep up with the music", async ({ page }) => {
  test.setTimeout(120_000);
  await page.emulateMedia({ reducedMotion: "reduce" });
  await open(page);
  await silence(page);
  for (const { name, text } of PIECES) {
    await write(page, text);
    await page.locator("#play").click();
    const seconds = Number(await page.locator("#play-slider").getAttribute("max"));
    expect(seconds, name).toBeGreaterThan(30);
    let bar = 0;
    for (let i = 0; i < 40; i++) {
      await at(page, (seconds * i) / 40);
      const now = Number((await page.locator("#play-where").textContent()).match(/Bar (\d+) of/)[1]);
      expect(now, name).toBeGreaterThanOrEqual(bar);
      bar = now;
      const seen = await page.evaluate(() => {
        const l = document.querySelector("#score .play-line:not(.start)").getBoundingClientRect();
        return l.height > 0 && l.top >= document.querySelector(".alpha").offsetHeight && l.bottom <= document.getElementById("player").getBoundingClientRect().top;
      });
      expect(seen, `${name}, bar ${bar}`).toBe(true);
    }
    expect(bar, name).toBeGreaterThan(text.match(/^\s*block \d+/gm).length);
    await page.locator("#play").click();
  }
});

test("P80: style romantic changes what Play plays, not the score", async ({ page }) => {
  await open(page);
  await silence(page);
  const nocturne = PIECES[1].text;
  expect(nocturne).toContain("style romantic\n");
  const plain = nocturne.replace("style romantic\n", "");
  const played = [];
  const scores = [];
  for (const text of [nocturne, plain]) {
    await write(page, text);
    await page.locator("#play").click();
    played.push(await page.evaluate(() => window.sent.midi));
    await page.locator("#play").click();
    scores.push(await page.evaluate((t) => window.zhiyinPlayground.compile(t).musicxml, text));
  }
  expect(played[0]).not.toEqual(played[1]);
  expect(scores[0]).toBe(scores[1]);
});
