// Contract 0.9, section 6, "Playground browser tests": P47 to P53 (F72).
//
// Verovio draws a dynamic as g.dynam, a hairpin as g.hairpin, a slur as g.slur, the signs of an
// articulation as g.artic, and *rit.* and *a tempo* as g.tempo or g.dir.
import { expect, test } from "@playwright/test";

const RIT = "melody: C5/4 D E F | rit { E5/4 D C5 B4 } | a-tempo C5/1"; // fixture 053a

async function open(page) {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
}

async function typeSource(page, text) {
  await page.locator("#source").fill(text);
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
}

// The notes of the MIDI file, in seconds, and where the file ends.
function midi(page, source) {
  return page.evaluate(async (src) => {
    const { readMidi } = await import(new URL("./midi.mjs", location.href).href);
    const notes = readMidi(window.zhiyinPlayground.compile(src).midi);
    return { notes: [...notes], end: notes.end };
  }, source);
}

// The top and bottom of the first staff's five lines, and of each element, on the screen.
function places(page, selector) {
  return page.evaluate((wanted) => {
    const box = (el) => {
      const { top, bottom } = el.getBoundingClientRect();
      return { top, bottom, text: el.textContent.trim() };
    };
    const lines = [...document.querySelector("#score svg g.staff").querySelectorAll(":scope > path")].map(box);
    return {
      staff: { top: Math.min(...lines.map((l) => l.top)), bottom: Math.max(...lines.map((l) => l.bottom)) },
      found: [...document.querySelectorAll(wanted)].map(box),
    };
  }, selector);
}

test("P47: All syntax has a 0.9 section above 0.8 with its six items", async ({ page }) => {
  await open(page);
  await page.locator("#whats-new-button").click();
  await expect(page.locator("#whats-new")).toBeVisible();
  const versions = await page.locator("#whats-new .version").evaluateAll((els) => els.map((el) => el.textContent));
  expect(versions.indexOf("0.9")).toBeGreaterThanOrEqual(0);
  expect(versions.indexOf("0.9")).toBeLessThan(versions.indexOf("0.8"));
  for (const topic of ["dynamics", "hairpin", "slur", "articulation", "tempo-change", "fermata"]) {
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

test("P48: p, a hairpin and f stand under the staff, and the sound grows between them", async ({ page }) => {
  await open(page);
  const source = "melody: p cresc { C5/4 D E F } | f G5/1"; // fixture 050a
  await typeSource(page, source);
  await expect(page.locator("#score svg g.dynam")).toHaveCount(2);
  await expect(page.locator("#score svg g.hairpin")).toHaveCount(1);
  const { staff, found } = await places(page, "#score svg g.dynam, #score svg g.hairpin");
  for (const mark of found) expect(mark.top).toBeGreaterThan(staff.bottom);
  expect((await midi(page, source)).notes.map((n) => n.velocity)).toEqual([52, 63, 74, 85, 96]);
});

test("P49: ( ) is one slur, over four notes and before a whole note", async ({ page }) => {
  await open(page);
  await typeSource(page, "melody: (C5/4 D E F) | G5/1"); // fixture 051a
  await expect(page.locator("#score svg g.slur")).toHaveCount(1);
  await expect(page.locator("#score svg g.note")).toHaveCount(5);
  const printed = await page.evaluate(() => {
    const boxes = [...document.querySelectorAll("#score svg g.note")].map((n) => n.getBoundingClientRect());
    const slur = document.querySelector("#score svg g.slur").getBoundingClientRect();
    return {
      stems: [...document.querySelectorAll("#score svg g.note")].map((n) => n.querySelectorAll("g.stem path").length),
      overFour: slur.left < boxes[0].right && slur.right > boxes[3].left && slur.right < boxes[4].left,
    };
  });
  // A quarter has a stem and a whole note has none.
  expect(printed).toEqual({ stems: [1, 1, 1, 1, 0], overFour: true });
});

test("P50: a dot, a line, a dot with a line, and an accent", async ({ page }) => {
  await open(page);
  await typeSource(page, "melody: C5/4' D- E-' F!accent");
  await expect(page.locator("#score svg g.note")).toHaveCount(4);
  // The signs of each note, by their names in SMuFL, the standard for music fonts.
  const NAMES = { E4A0: "accent", E4A1: "accent", E4A2: "dot", E4A3: "dot", E4A4: "line", E4A5: "line", E4B2: "dot with line", E4B3: "dot with line" };
  const signs = await page.evaluate(
    (names) =>
      [...document.querySelectorAll("#score svg g.note")].map((note) =>
        [...note.querySelectorAll("g.artic use")].map((use) => {
          const code = (use.getAttribute("href") ?? use.getAttribute("xlink:href")).slice(1, 5);
          return names[code] ?? code;
        }).sort().join(" with "),
      ),
    NAMES,
  );
  expect(signs).toEqual(["dot", "line", "dot with line", "accent"]);
});

test("P51: rit. and a tempo stand above the staff, and Play slows down with them", async ({ page }) => {
  await page.addInitScript(() => {
    window.__sources = [];
    const start = AudioBufferSourceNode.prototype.start;
    AudioBufferSourceNode.prototype.start = function (when = 0) {
      const { sampleRate, duration } = this.buffer;
      window.__sources.push({ sampleRate, duration, left: this.buffer.getChannelData(0) });
      return start.call(this, when);
    };
  });
  await open(page);
  await typeSource(page, RIT);
  const { staff, found } = await places(page, "#score svg g.tempo, #score svg g.dir");
  // Where the rit. ends, the score also has a tempo that prints nothing.
  const printed = found.filter((mark) => mark.text !== "");
  expect(printed.map((mark) => mark.text)).toEqual(["rit.", "a tempo"]);
  for (const mark of printed) expect(mark.bottom).toBeLessThan(staff.top);

  const { notes, end } = await midi(page, RIT);
  expect(end).toBeCloseTo(6.368, 3);
  expect(notes.at(-1).start).toBeCloseTo(4.368, 3);

  await page.locator("#play").click();
  await expect.poll(() => page.evaluate(() => window.__sources.length), { timeout: 30_000 }).toBe(1);
  const played = await page.evaluate(() => {
    const { sampleRate, duration, left } = window.__sources[0];
    const rms = (from, to) => {
      const w = left.slice(Math.round(from * sampleRate), Math.round(to * sampleRate));
      return Math.sqrt(w.reduce((a, x) => a + x * x, 0) / w.length);
    };
    return { duration, before: rms(4.32, 4.36), after: rms(4.38, 4.42) };
  });
  // The page renders one second more than the score, for the last note to die away (P4).
  expect(played.duration).toBeCloseTo(7.368, 2);
  // The B has faded by its end, and the last note is heard starting at 4.368 seconds.
  expect(played.after).toBeGreaterThan(4 * played.before);
});

test("P52: Spotlight lights the B at 4.2 seconds and the last C at 4.5", async ({ page }) => {
  await open(page);
  await typeSource(page, RIT);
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
      return {
        words: [...document.querySelectorAll("#source-marks mark")].map((m) => m.textContent),
        notes: [...document.querySelectorAll("#score g.note")].flatMap((n, i) => (n.classList.contains("sounding") ? [i] : [])),
      };
    }, seconds);
  expect(await seenAt(4.2)).toEqual({ words: ["B4"], notes: [7] });
  expect(await seenAt(4.5)).toEqual({ words: ["C5/1"], notes: [8] });
});

test("P53: a slur left open is one E0218, and the last good score stays", async ({ page }) => {
  await open(page);
  await typeSource(page, "melody: C4/1");
  await page.locator("#source").fill("melody: (C4/2 D4");
  await expect(page.locator("#score")).toHaveAttribute("data-state", "stale");
  const items = page.locator("#diagnostics li");
  await expect(items).toHaveCount(1);
  await expect(items.first()).toHaveAttribute("data-code", "E0218");
  await expect(items.first()).toHaveAttribute("data-line", "1");
  await expect(items.first()).toHaveAttribute("data-column", "9");
  await expect(page.locator("#score svg g.note")).toHaveCount(1);
});
