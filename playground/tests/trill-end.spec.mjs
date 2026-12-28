// The small notes that end a trill (contract 0.12, D10) in the playground: drawn small after their note, and
// followed by Spotlight one by one.
import { expect, test } from "@playwright/test";
import { tokens } from "../src/highlight.mjs";

const text = "tempo 60\nmelody: F5/2!tr trill-end { E5 F } acciaccatura { A } G/2";

const open = async (page) => {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
  await page.locator("#source").fill(text);
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
};

test("two small notes stand between the trill and the next note", async ({ page }) => {
  await open(page);
  const heads = await page.locator("#score g.note .notehead").evaluateAll((all) => all.map((h) => h.getBoundingClientRect()).map((r) => [r.x, r.width]));
  expect(heads).toHaveLength(5);
  const [f, e, f2, a, g] = heads;
  expect([f, e, f2, a, g].map((h) => h[0])).toEqual([f, e, f2, a, g].map((h) => h[0]).toSorted((x, y) => x - y));
  for (const small of [e, f2, a]) expect(small[1]).toBeLessThan(f[1]);
});

test("Spotlight goes from the trill to each of the notes that end it", async ({ page }) => {
  await open(page);
  const lit = await page.evaluate(async () => {
    const { player, spotlight, compile } = window.zhiyinPlayground;
    const source = document.getElementById("source").value;
    let now = 0;
    Object.defineProperty(player, "playing", { value: true, configurable: true });
    Object.defineProperty(player, "position", { get: () => now, configurable: true });
    spotlight.follow(source, compile(source).timeline);
    spotlight.start();
    const frame = () => new Promise((done) => requestAnimationFrame(done));
    const order = [...document.querySelectorAll("#score g.note")];
    const seen = [];
    for (now of [1, 2 - 1.5 / 12, 2 - 0.5 / 12, 2.02, 3]) {
      await frame();
      await frame();
      const notes = [...document.querySelectorAll("#score g.note.sounding")].map((n) => order.indexOf(n));
      seen.push([document.querySelector("#source-marks mark")?.textContent, ...notes]);
    }
    return seen;
  });
  expect(lit).toEqual([["F5/2!tr", 0], ["E5", 1], ["F", 2], ["A", 3], ["G/2", 4]]);
});

test("`trill-end` is coloured as a word of the language", () => {
  const coloured = (line) => tokens(line).filter((r) => r.cls === "key").map((r) => r.text);
  expect(coloured("melody: F5/2!tr trill-end { E5 F } G/2")).toEqual(["trill-end"]);
});
