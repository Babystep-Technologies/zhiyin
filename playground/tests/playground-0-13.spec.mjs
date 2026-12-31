// Contract 0.13, D12: P85 and P86 (F119). The heading, the 0.13 section of All syntax, and every piece of
// "Try this music" from its first bar to its last, in the order played. P81 to P84 are in repeats.spec.mjs.
import { expect, test } from "@playwright/test";
import { tokens } from "../src/highlight.mjs";
import { TUNES } from "../src/tunes.mjs";

const TOPICS = ["repeat", "ending", "upbeat", "da-capo", "coda", "words", "tempo-words", "long-trill", "marcato"];

const open = async (page) => {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
};

test("P85: the heading says 0.13, and All syntax has a 0.13 section whose examples all compile", async ({ page }) => {
  await open(page);
  await expect(page.locator("h1 .version")).toHaveText("0.13");
  await page.locator("#whats-new-button").click();
  await expect(page.locator("#whats-new")).toBeVisible();
  const versions = await page.locator("#whats-new .version").evaluateAll((els) => els.map((el) => el.textContent));
  expect(versions.slice(0, 2)).toEqual(["0.13", "0.12"]);
  for (const topic of TOPICS) {
    const item = page.locator(`#whats-new li[data-topic="${topic}"]`);
    await expect(item, topic).toHaveCount(1);
    const example = await item.locator("code.example").textContent();
    const out = await page.evaluate((src) => window.zhiyinPlayground.compile(src), example);
    expect(out.diagnostics, topic).toEqual([]);
    await item.locator("button.try").click();
    await expect(page.locator("#source"), topic).toHaveValue(example);
    await expect(page.locator("#score"), topic).toHaveAttribute("data-state", "current");
    await expect(page.locator("#score g.measure"), topic).toHaveCount(out.musicxml.match(/<measure /g).length);
    await page.locator("#whats-new-button").click();
    await expect(page.locator("#whats-new")).toBeVisible();
  }
});

// The clock is set to a moment in every bar that is played. The player must then name that bar, and the
// line must stand in the bar as it is printed.
test("P86: every piece in Try this music is drawn to its last bar, and the line gets through all of it", async ({ page }) => {
  test.setTimeout(180_000);
  await page.emulateMedia({ reducedMotion: "reduce" });
  await open(page);
  await page.evaluate(() => {
    const { player } = window.zhiyinPlayground;
    window.clock = { playing: false, position: 0 };
    Object.defineProperty(player, "playing", { get: () => window.clock.playing, configurable: true });
    Object.defineProperty(player, "position", { get: () => window.clock.position, configurable: true });
    let changed;
    player.play = async (midi, onChange, { from = 0 } = {}) => {
      window.clock = { playing: true, position: from };
      changed = onChange;
      onChange?.();
    };
    player.stop = player.pause = () => {
      window.clock.playing = false;
      changed?.();
    };
  });
  for (const { name, text } of TUNES) {
    await page.locator("#source").fill(text);
    await expect(page.locator("#score"), name).toHaveAttribute("data-state", "current");
    const printed = await page.evaluate((t) => window.zhiyinPlayground.compile(t).musicxml.split("</part>")[0].match(/<measure /g).length, text);
    await expect(page.locator("#score g.measure"), name).toHaveCount(printed);
    await page.locator("#play").click();
    const { bars, wrong } = await page.evaluate(async (t) => {
      const { bars, tempos } = window.zhiyinPlayground.compile(t).timeline;
      const seconds = (q) => {
        const { start, seconds, quarter } = tempos.findLast((m) => m.start <= q);
        return seconds + (q - start) * quarter;
      };
      const measures = [...document.querySelectorAll("#score g.measure")];
      const wrong = [];
      for (const [i, bar] of bars.entries()) {
        window.clock.position = seconds((bar.start + bar.end) / 2);
        for (let k = 0; k < 2; k++) await new Promise((done) => requestAnimationFrame(done));
        const line = document.querySelector("#score .play-line:not(.start)").getBoundingClientRect();
        const box = measures[bar.printed].getBoundingClientRect();
        const x = line.left + line.width / 2;
        const inside = line.height > 0 && x > box.left - 2 && x < box.right + 2 && line.top < box.bottom && line.bottom > box.top;
        const said = document.getElementById("play-where").textContent;
        const place = bar.number === 0 ? "Upbeat" : `Bar ${bar.number} of `;
        const pass = bar.pass > 1 ? /, \d+\w\w time$/.test(said) : !/time$/.test(said);
        if (!inside || !said.startsWith(place) || !pass) wrong.push({ played: i, printed: bar.printed, said, inside });
      }
      return { bars: bars.map((b) => b.printed), wrong };
    }, text);
    expect(wrong, name).toEqual([]);
    expect([...new Set(bars)].sort((a, b) => a - b), `${name}: every printed bar is played`).toEqual(Array.from({ length: printed }, (_, i) => i));
    await page.locator("#play").click();
  }
});

test("the new words and the repeat signs have their colours in the source", () => {
  const classes = (text) => tokens(text).filter((r) => r.cls).map((r) => `${r.cls}:${r.text}`);
  expect(classes("melody: |: segno C5 | ending 1 { D :| } ending 2 { E fine :|: F dc-al-fine }")).toEqual([
    "label:melody", "bar:|:", "key:segno", "note:C5", "bar:|", "key:ending", "number:1", "brace:{", "note:D", "bar::|", "brace:}",
    "key:ending", "number:2", "brace:{", "note:E", "key:fine", "bar::|:", "note:F", "key:dc-al-fine", "brace:}",
  ]);
  expect(classes("block upbeat {")).toEqual(["key:block", "key:upbeat", "brace:{"]);
});
