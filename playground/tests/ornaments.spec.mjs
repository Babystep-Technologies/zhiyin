// Contract 0.8, section 6, "Playground browser tests": P41 to P45 (F64). P46 is in
// spotlight-ornaments.spec.mjs.
//
// Verovio draws the signs as g.trill, g.mordent (both kinds) and g.turn, and a finger as g.fing.
import { test, expect } from "@playwright/test";

async function open(page) {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
}

async function typeSource(page, text) {
  await page.locator("#source").fill(text);
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
}

// The notes of the MIDI file: at the default tempo, 120, one second is 1920 ticks.
function midi(page, source) {
  return page.evaluate(async (src) => {
    const { readMidi } = await import(new URL("./midi.mjs", location.href).href);
    const ticks = (seconds) => Math.round(seconds * 1920);
    const notes = readMidi(window.zhiyinPlayground.compile(src).midi);
    return notes.map((n) => ({ key: n.key, start: ticks(n.start), length: ticks(n.end) - ticks(n.start) }));
  }, source);
}

test("P41: All syntax has a 0.8 section above 0.7 with its four items", async ({ page }) => {
  await open(page);
  await page.locator("#whats-new-button").click();
  await expect(page.locator("#whats-new")).toBeVisible();
  const versions = await page.locator("#whats-new .version").evaluateAll((els) => els.map((el) => el.textContent));
  expect(versions.indexOf("0.8")).toBeGreaterThanOrEqual(0);
  expect(versions.indexOf("0.8")).toBeLessThan(versions.indexOf("0.7"));
  for (const topic of ["trill", "mordent", "turn", "fingering"]) {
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

test("P42: each ornament is one sign over one note", async ({ page }) => {
  await open(page);
  await typeSource(page, "melody: C5/4!tr D5/4!mordent E5/4!prall F5/4!turn");
  await expect(page.locator("#score svg g.note")).toHaveCount(4);
  await expect(page.locator("#score svg g.trill")).toHaveCount(1);
  await expect(page.locator("#score svg g.mordent")).toHaveCount(2);
  await expect(page.locator("#score svg g.turn")).toHaveCount(1);
});

test("P43: a trill starts on the upper note, and with ornaments modern on the main note", async ({ page }) => {
  await open(page);
  const source = "melody: C5/4!tr r/4 r/2";
  await typeSource(page, source);
  const trill = (keys, length) => keys.map((key, i) => ({ key, start: i * length, length }));
  expect(await midi(page, source)).toEqual(trill([74, 72, 74, 72, 74, 72], 160));
  const modern = `ornaments modern\n${source}`;
  await typeSource(page, modern);
  expect(await midi(page, modern)).toEqual(trill([72, 74, 72, 74, 72], 192));
});

test("P44: finger numbers print above the right hand and below the left, and change no sound", async ({ page }) => {
  await open(page);
  const source = "part pno piano\npno.rh: C5/2^3 D^4\npno.lh: C3/2^5 G^1";
  await typeSource(page, source);
  await expect(page.locator("#score svg g.fing")).toHaveCount(4);
  const seen = await page.evaluate(() => {
    const middle = (el) => (el.getBoundingClientRect().top + el.getBoundingClientRect().bottom) / 2;
    // The five lines of each staff, top staff first.
    const staves = [...document.querySelectorAll("#score svg g.staff")].map((staff) => {
      const lines = [...staff.querySelectorAll(":scope > path")].map((p) => p.getBoundingClientRect());
      return { top: Math.min(...lines.map((l) => l.top)), bottom: Math.max(...lines.map((l) => l.bottom)) };
    });
    const fingers = [...document.querySelectorAll("#score svg g.fing")].map((el) => ({ text: el.textContent.trim(), y: middle(el) }));
    const texts = (list) => list.map((f) => f.text).sort();
    return {
      staves: staves.length,
      above: texts(fingers.filter((f) => f.y < staves[0].top)),
      below: texts(fingers.filter((f) => f.y > staves[1].bottom)),
    };
  });
  expect(seen).toEqual({ staves: 2, above: ["3", "4"], below: ["1", "5"] });
  const same = await page.evaluate((src) => {
    const { compile } = window.zhiyinPlayground;
    const bytes = (text) => [...compile(text).midi].join();
    return bytes(src) === bytes(src.replace(/\^\d/g, ""));
  }, source);
  expect(same).toBe(true);
});

test("P45: ^6 is one E0217, and the last good score stays", async ({ page }) => {
  await open(page);
  await typeSource(page, "melody: C4/1");
  await page.locator("#source").fill("melody: C4/1^6");
  await expect(page.locator("#score")).toHaveAttribute("data-state", "stale");
  const items = page.locator("#diagnostics li");
  await expect(items).toHaveCount(1);
  await expect(items.first()).toHaveAttribute("data-code", "E0217");
  await expect(items.first()).toHaveAttribute("data-line", "1");
  await expect(items.first()).toHaveAttribute("data-column", "13");
  await expect(page.locator("#score svg g.note")).toHaveCount(1);
});
