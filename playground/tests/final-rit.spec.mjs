// Contract 0.10, Revision 3: P59 and P60 (F82).
import { expect, test } from "@playwright/test";

const STEADY = "final-rit off\nmelody: C4/1 | C | C | C | C | C | C | C"; // fixture 064a

test("P59: All syntax has `final-rit` in the 0.10 section", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
  await page.locator("#whats-new-button").click();
  const item = page.locator('#whats-new li[data-topic="final-rit"]');
  await expect(item).toHaveCount(1);
  expect(await item.evaluate((li) => li.closest("ul").previousElementSibling.previousElementSibling.querySelector(".version").textContent)).toBe("0.10");
  const example = await item.locator("code.example").textContent();
  const out = await page.evaluate((src) => window.zhiyinPlayground.compile(src), example);
  expect(out.diagnostics).toEqual([]);
  await item.locator("button.try").click();
  await expect(page.locator("#source")).toHaveValue(example);
  await expect(page.locator("#source-highlight .hl-key").first()).toHaveText("final-rit");
});

test("P60: with final-rit off the last bar comes in time, in what plays and in Spotlight", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
  await page.locator("#source").fill(STEADY);
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
  const seen = await page.evaluate(async () => {
    const { player, spotlight, compile } = window.zhiyinPlayground;
    const { readMidi } = await import(new URL("./midi.mjs", location.href).href);
    const text = document.getElementById("source").value;
    const played = [];
    player.play = async (midi) => void played.push(midi);
    document.getElementById("play").click();
    await new Promise((done) => setTimeout(done, 50));
    const last = readMidi(played[0]).at(-1).start;
    Object.defineProperty(player, "playing", { value: true, configurable: true });
    Object.defineProperty(player, "position", { value: 14.1, configurable: true });
    spotlight.follow(text, compile(text).timeline);
    spotlight.start();
    const frame = () => new Promise((done) => requestAnimationFrame(done));
    await frame();
    await frame();
    const notes = [...document.querySelectorAll("#score g.note")];
    return { last, lit: notes.flatMap((n, i) => (n.classList.contains("sounding") ? [i + 1] : [])) };
  });
  expect(seen.last).toBeCloseTo(14, 3);
  expect(seen.lit).toEqual([8]);
});
