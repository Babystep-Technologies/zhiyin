// Contract 0.9, D16 (F70): Spotlight slows down with a `rit` and goes on with `a-tempo`, in the
// source and in the score together.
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

test("Spotlight slows down with a rit and goes on with a-tempo", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
  await page.locator("#source").fill("melody: C5/4 D E F | rit { E5/4 D C5 B4 } | a-tempo C5/1");
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
  // Without the rit, the B would sound from 3.5 to 4 seconds.
  expect(await seenAt(page, 3.6)).toEqual({ words: ["C5"], notes: [6] });
  expect(await seenAt(page, 4.3)).toEqual({ words: ["B4"], notes: [7] });
  expect(await seenAt(page, 4.45)).toEqual({ words: ["C5/1"], notes: [8] });
});
