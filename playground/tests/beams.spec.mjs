// Contract 0.11, section 6, "Playground browser tests": P61 to P64 (F89).
import { readFileSync } from "node:fs";
import { expect, test } from "@playwright/test";

const INVENTION = readFileSync(new URL("../../tests/fixtures/066a-bach-invention-1/input.zy", import.meta.url), "utf8");
const EIGHTHS = "melody: C4/8 D E F G F E D"; // fixture 065a

async function open(page) {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
}
async function typeSource(page, text) {
  await page.locator("#source").fill(text);
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
}
const lit = (page, kind) =>
  page.evaluate((k) => [...document.querySelectorAll(`#score g.note.${k}`)].map((n) => window.zhiyinPlayground.toolkit.getMIDIValuesForElement(n.id).pitch), kind);

test("P61: All syntax has a 0.11 section above 0.10 with beams, and the heading says 0.11", async ({ page }) => {
  await open(page);
  await expect(page.locator("h1 .version")).toHaveText("0.11");
  await page.locator("#whats-new-button").click();
  await expect(page.locator("#whats-new")).toBeVisible();
  const versions = await page.locator("#whats-new .version").evaluateAll((els) => els.map((el) => el.textContent));
  expect(versions.indexOf("0.11")).toBeGreaterThanOrEqual(0);
  expect(versions.indexOf("0.11")).toBeLessThan(versions.indexOf("0.10"));
  const item = page.locator('#whats-new li[data-topic="beams"]');
  await expect(item).toHaveCount(1);
  const example = await item.locator("code.example").textContent();
  const out = await page.evaluate((src) => window.zhiyinPlayground.compile(src), example);
  expect(out.diagnostics).toEqual([]);
  await item.locator("button.try").click();
  await expect(page.locator("#source")).toHaveValue(example);
  await expect(page.locator("#score svg g.beam")).toHaveCount(2);
});

test("P62: the Invention has two staves, beams and a final barline, and Play sounds", async ({ page }) => {
  await page.addInitScript(() => {
    window.__sources = [];
    const start = AudioBufferSourceNode.prototype.start;
    AudioBufferSourceNode.prototype.start = function (when = 0) {
      window.__sources.push({ rate: this.buffer.sampleRate, left: this.buffer.getChannelData(0) });
      return start.call(this, when);
    };
  });
  await open(page);
  await typeSource(page, INVENTION);
  await expect(page.locator("#diagnostics li")).toHaveCount(0);
  await expect(page.locator("#score svg g.measure")).toHaveCount(22);
  await expect(page.locator("#score svg g.measure").first().locator("g.staff")).toHaveCount(2);
  expect(await page.locator("#score svg g.beam").count()).toBeGreaterThan(100);
  // A thin and a thick line at the end, a single line at every other barline.
  const lines = await page.locator("#score svg g.measure").evaluateAll((bars) => bars.map((b) => new Set([...b.querySelectorAll("g.barLine path")].map((p) => p.getAttribute("stroke-width"))).size));
  expect(lines.slice(0, -1).every((n) => n === 1)).toBe(true);
  expect(lines.at(-1)).toBe(2);
  await page.locator("#play").click();
  await expect.poll(() => page.evaluate(() => window.__sources.length), { timeout: 30_000 }).toBe(1);
  // The right hand begins after a sixteenth rest, at 0.21 seconds.
  const loud = await page.evaluate(() => {
    const { rate, left } = window.__sources[0];
    const part = left.slice(0.25 * rate, 1.25 * rate);
    return Math.sqrt(part.reduce((a, x) => a + x * x, 0) / part.length);
  });
  expect(loud).toBeGreaterThan(0.001);
});

test("P63: Highlight finds notes under a beam, from the source and from the score", async ({ page }) => {
  await open(page);
  await typeSource(page, EIGHTHS);
  await page.locator("#source").evaluate((e) => {
    const at = e.value.indexOf("E");
    e.focus();
    e.setSelectionRange(at, at + 1);
  });
  await expect.poll(() => lit(page, "picked")).toEqual([64]);
  const box = await page.locator("#score g.note .notehead").nth(4).boundingBox();
  await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2);
  await expect.poll(() => lit(page, "picked")).toEqual([67]);
  await expect(page.locator("#source-links mark")).toHaveText(["G"]);
});

test("P64: Spotlight lights each note under a beam in its turn", async ({ page }) => {
  await open(page);
  await typeSource(page, EIGHTHS);
  await expect(page.locator("#score svg g.beam g.note")).toHaveCount(8);
  for (const [i, key] of [60, 62, 64, 65, 67, 65, 64, 62].entries()) {
    // Eighths at 120 last a quarter of a second; the test holds the player's clock.
    await page.evaluate(async (at) => {
      const { player, spotlight, compile } = window.zhiyinPlayground;
      const text = document.getElementById("source").value;
      Object.defineProperty(player, "playing", { value: true, configurable: true });
      Object.defineProperty(player, "position", { value: at, configurable: true });
      spotlight.follow(text, compile(text).timeline);
      spotlight.start();
      const frame = () => new Promise((done) => requestAnimationFrame(done));
      await frame();
      await frame();
    }, i / 4 + 0.1);
    expect(await lit(page, "sounding"), `note ${i + 1}`).toEqual([key]);
    const index = await page.evaluate(() => [...document.querySelectorAll("#score g.note")].findIndex((n) => n.classList.contains("sounding")));
    expect(index).toBe(i);
  }
});
