// Spotlight: the notes sounding now are marked in the source and in the score together.
import { expect, test } from "@playwright/test";
import { TUNES } from "../src/tunes.mjs";
import { WHATS_NEW } from "../src/whatsnew.mjs";

const open = async (page) => {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
};
const write = async (page, text) => {
  await page.locator("#source").fill(text);
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
};

// A player whose clock the test sets, so that any moment can be looked at without sound.
const holdAt = (page, seconds) =>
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
  }, seconds);
const marks = (page) => page.locator("#source-marks mark").allTextContents();

test("both sides mark the sounding notes, and clear when the sound stops", async ({ page }) => {
  await open(page);
  await write(page, "tempo 60\npart pno piano\npno.rh: C4/4 r [E4 G4]/2 | D/1\npno.lh: C3/2 D | E/1");
  await holdAt(page, 0.5);
  expect(await marks(page)).toEqual(["C4/4", "C3/2"]);
  await expect(page.locator("#score g.note.sounding")).toHaveCount(2);
  await holdAt(page, 1.5); // a rest over a held note
  expect(await marks(page)).toEqual(["C3/2"]);
  await expect(page.locator("#score g.note.sounding")).toHaveCount(1);
  await holdAt(page, 2.5); // a chord is one word and two notes
  expect(await marks(page)).toEqual(["[E4 G4]/2", "D"]);
  await expect(page.locator("#score g.note.sounding")).toHaveCount(3);
  await page.evaluate(() => Object.defineProperty(window.zhiyinPlayground.player, "playing", { value: false }));
  await expect(page.locator("#source-marks mark")).toHaveCount(0);
  await expect(page.locator("#score .sounding, #score .halo")).toHaveCount(0);
});

test("a tied note moves on in the source when it does in the score", async ({ page }) => {
  await open(page);
  await write(page, "tempo 60\nmelody: C4/2 D~ | D/4 E F G");
  const lit = () => page.locator("#score g.note.sounding").evaluateAll((notes) => notes.map((n) => [...document.querySelectorAll("#score g.note")].indexOf(n)));
  await holdAt(page, 3);
  expect(await marks(page)).toEqual(["D~"]);
  expect(await lit()).toEqual([1]);
  await holdAt(page, 4.5);
  expect(await marks(page)).toEqual(["D/4"]);
  expect(await lit()).toEqual([2]);
});

test("grace notes light up one by one, then their note, on both sides", async ({ page }) => {
  await open(page);
  // At tempo 60, a short grace note is 1/16 of a second.
  for (const [style, times] of [["classical", [1.03, 1.09, 1.5]], ["modern", [0.9, 0.97, 1.5]]]) {
    const first = style === "modern" ? "ornaments modern\n" : "";
    await write(page, `${first}tempo 60\npart pno piano\npno.rh: C4/4 acciaccatura { D4 E } F G/2\npno.lh: C3/1`);
    for (const [i, word] of ["D4", "E", "F"].entries()) {
      await holdAt(page, times[i]);
      expect(await marks(page), `${style}, ${times[i]} s`).toEqual([word, "C3/1"]);
      const lit = await page.evaluate(() => [...document.querySelectorAll("#score g.sounding")].map((n) => window.zhiyinPlayground.toolkit.getMIDIValuesForElement(n.id).pitch));
      expect(lit, `${style}, ${times[i]} s`).toEqual([[62, 64, 65][i], 48]);
    }
  }
});

test("an edit takes the marks away, because the sound is the old text's", async ({ page }) => {
  await open(page);
  await write(page, "melody: C4/1 | D/1");
  await holdAt(page, 0.5);
  expect(await marks(page)).toEqual(["C4/1"]);
  await write(page, "melody: E4/1 | D/1");
  await expect(page.locator("#source-marks mark")).toHaveCount(0);
  await expect(page.locator("#score .sounding")).toHaveCount(0);
});

test("the switch turns Spotlight off, also while playing, and is remembered", async ({ page }) => {
  await open(page);
  const toggle = page.getByRole("switch", { name: "Spotlight" });
  await expect(toggle).toHaveAttribute("aria-checked", "true");
  await write(page, "melody: C4/1 | D/1");
  await holdAt(page, 0.5);
  expect(await marks(page)).toEqual(["C4/1"]);
  await toggle.click();
  await expect(page.locator("#source-marks mark")).toHaveCount(0);
  await expect(page.locator("#score .sounding")).toHaveCount(0);
  await toggle.click();
  await expect(page.locator("#source-marks mark")).toHaveText(["C4/1"]);
  await toggle.click();
  await page.reload();
  await expect(toggle).toHaveAttribute("aria-checked", "false");
});

test("text outside ASCII does not shift the marks", async ({ page }) => {
  await open(page);
  await write(page, 'title "茉莉花 🎵"\nmelody: C4/1 | D/1');
  await holdAt(page, 2.5);
  expect(await marks(page)).toEqual(["D/1"]);
});

test("the marks lie exactly over the words, also after wrapping and scrolling", async ({ page }) => {
  await open(page);
  const bars = Array.from({ length: 60 }, () => "C4/4 D E F").join(" | ");
  await write(page, `melody: ${bars}`);
  await holdAt(page, 110.1); // far down a wrapped line
  const seen = await page.evaluate(() => {
    const s = document.getElementById("source");
    const m = document.querySelector("#source-marks mark").getBoundingClientRect();
    const b = s.getBoundingClientRect();
    const layer = document.querySelector("#source-marks div");
    return { inside: m.top >= b.top && m.bottom <= b.bottom, scrolled: s.scrollTop > 0, over: layer.scrollHeight - s.scrollHeight };
  });
  expect(seen.inside).toBe(true);
  expect(seen.scrolled).toBe(true);
  expect(Math.abs(seen.over)).toBeLessThanOrEqual(2); // the two texts wrap alike
});

// One test for each piece, because it waits two frames at every moment of the music.
const PIECES = [...TUNES.map((t) => [t.name, [t.text]]), ["the examples", WHATS_NEW.flatMap((r) => r.items.map((i) => i.example))]];
for (const [name, texts] of PIECES) {
  test(`what lights up is what the sound file plays: ${name}`, async ({ page }) => {
    test.setTimeout(90_000);
    await open(page);
    const wrong = await page.evaluate(async (texts) => {
      const { compile, toolkit, player, spotlight } = window.zhiyinPlayground;
      const base = document.querySelector('script[src="app.mjs"]').src;
      const load = (name) => import(new URL(name, base).href);
      const { readMidi } = await load("midi.mjs");
      const source = document.getElementById("source");
      const score = document.getElementById("score");
      const frame = () => new Promise((done) => requestAnimationFrame(done));
      const wrong = [];
      for (const whole of texts) {
        // The notes that end a trill light up one by one (contract 0.12, D10), and a text without its
        // trills cannot have them. So they go from both sides, and every other note is checked.
        const text = whole.replace(/ trill-end \{[^}]*\}/g, "");
        const out = compile(text);
        if (!out.midi) continue;
        source.value = text;
        source.dispatchEvent(new Event("input"));
        while (score.dataset.state === "pending") await new Promise((r) => setTimeout(r, 20));
        // An ornament plays notes that are not printed, while its one note stays lit (contract 0.8,
        // D12; P46). So the sound is read without the signs, and every printed note is still checked.
        // Nor does a note's light go out early when it sounds short (contract 0.9, D16), so the signs
        // that shorten a note go too: slurs, staccato, tenuto and portato, and marcato and staccatissimo (0.13).
        const plain = text.replace(/!(tr|mordent|prall|turn|arpeggio)\b(\[[^\]]*\])?/g, "").replace(/!(marcato|staccatissimo)\b/g, "").replace(/[()]/g, "").replace(/(?<=\S)(-'|'|-)(?=\s|$)/g, "");
        const written = compile(plain);
        const notes = readMidi(written.midi);
        // The page plays the performance (contract 0.10, D15), whose tempo bends. So each moment of the
        // written sound is looked at when the performance gets there: both files have the same notes.
        const starts = (midi) => [...new Set(readMidi(midi).map((n) => n.start))].sort((a, b) => a - b);
        const [from, to] = [starts(written.midi), starts(written.performance)];
        const played = (at) => {
          const i = from.findLastIndex((start) => start <= at);
          if (i < 0) return at;
          const pace = i + 1 < from.length ? (to[i + 1] - to[i]) / (from[i + 1] - from[i]) : 1;
          return to[i] + (at - from[i]) * pace;
        };
        const times = [...new Set(notes.flatMap((n) => [n.start, n.end]))].sort((a, b) => a - b);
        Object.defineProperty(player, "playing", { value: true, configurable: true });
        spotlight.follow(text, out.timeline);
        for (let i = 0; i + 1 < times.length; i++) {
          const at = (times[i] + times[i + 1]) / 2;
          Object.defineProperty(player, "position", { value: played(at), configurable: true });
          spotlight.start();
          await frame();
          await frame();
          const set = (list) => [...new Set(list)].sort((a, b) => a - b).join(" ");
          const heard = set(notes.filter((n) => n.start <= at && at < n.end).map((n) => n.key));
          const lit = set([...score.querySelectorAll("g.note.sounding")].map((n) => toolkit.getMIDIValuesForElement(n.id).pitch));
          const marked = document.querySelectorAll("#source-marks mark").length;
          if (heard !== lit || (heard !== "") !== marked > 0) wrong.push({ text, at, heard, lit, marked });
        }
      }
      return wrong;
    }, texts);
    expect(wrong).toEqual([]);
  });
}
