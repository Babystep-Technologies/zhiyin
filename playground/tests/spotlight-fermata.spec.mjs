// Contract 0.9, D16 (F71): Spotlight waits on a fermata, in the source and in the score together,
// while the other hand plays on.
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

test("Spotlight waits on a fermata while the left hand plays on", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
  await page
    .locator("#source")
    .fill("part pno piano\npno.rh: C5/1!fermata | D5/1\npno.lh: C3/4 D E F | G3/1");
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
  // The quarters keep time; the last one waits until 4 seconds.
  expect((await seenAt(page, 1.4)).words).toEqual(["C5/1!fermata", "E"]);
  expect((await seenAt(page, 1.6)).words).toEqual(["C5/1!fermata", "F"]);
  expect((await seenAt(page, 3.9)).words).toEqual(["C5/1!fermata", "F"]);
  expect((await seenAt(page, 4.1)).words).toEqual(["D5/1", "G3/1"]);
});
