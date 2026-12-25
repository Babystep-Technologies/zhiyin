// Contract 0.9, D16 (F69): Spotlight follows a new tempo inside the piece, in the source and in the
// score together.
import { expect, test } from "@playwright/test";

// What is marked at a moment, on both sides, with the test holding the player's clock. The printed
// notes are given by their place in the score, from 0.
const seenAt = (page, seconds) =>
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
    const notes = [...document.querySelectorAll("#score g.note")];
    return {
      words: [...document.querySelectorAll("#source-marks mark")].map((m) => m.textContent),
      notes: notes.flatMap((n, i) => (n.classList.contains("sounding") ? [i] : [])),
    };
  }, seconds);

test("Spotlight follows a slower and then a faster tempo", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
  await page.locator("#source").fill("melody: C5/2 tempo 60 D | tempo 4=240 E5/2 F");
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
  // C5 for 1 second at 120, D for 2 at 60, then half a second each at 240.
  expect(await seenAt(page, 0.9)).toEqual({ words: ["C5/2"], notes: [0] });
  expect(await seenAt(page, 1.1)).toEqual({ words: ["D"], notes: [1] });
  expect(await seenAt(page, 2.9)).toEqual({ words: ["D"], notes: [1] });
  expect(await seenAt(page, 3.1)).toEqual({ words: ["E5/2"], notes: [2] });
  expect(await seenAt(page, 3.6)).toEqual({ words: ["F"], notes: [3] });
});
