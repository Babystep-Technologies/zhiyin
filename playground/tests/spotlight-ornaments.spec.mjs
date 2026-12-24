// Contract 0.8, section 6, "Playground browser tests": P46 (F63). An ornament plays several notes,
// but it is one note on the page and one word in the source, which stay lit while it plays.
import { expect, test } from "@playwright/test";

const open = async (page) => {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
};
const write = async (page, text) => {
  await page.locator("#source").fill(text);
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
};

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

test("P46: while a trill plays, its one note and its one word stay lit", async ({ page }) => {
  await open(page);
  await write(page, "melody: acciaccatura { D5 } C5/2!tr D5/2");
  // At 120 the grace note sounds for 1/16 of a second and the trill until 1 second.
  expect(await seenAt(page, 0.03)).toEqual({ words: ["D5"], notes: [0] });
  for (let at = 0.07; at < 1; at += 0.05) {
    expect(await seenAt(page, at), `${at} s`).toEqual({ words: ["C5/2!tr"], notes: [1] });
  }
  expect(await seenAt(page, 1.1)).toEqual({ words: ["D5/2"], notes: [2] });
});

test("grace notes after an ornament still light up when they sound", async ({ page }) => {
  await open(page);
  await write(page, "melody: C5/2!tr acciaccatura { E5 } D5/4!turn [C5 E5]!mordent");
  expect(await seenAt(page, 0.5)).toEqual({ words: ["C5/2!tr"], notes: [0] });
  expect(await seenAt(page, 1.03)).toEqual({ words: ["E5"], notes: [1] });
  expect(await seenAt(page, 1.3)).toEqual({ words: ["D5/4!turn"], notes: [2] });
  expect(await seenAt(page, 1.55)).toEqual({ words: ["[C5 E5]!mordent"], notes: [3, 4] });
});

test("a tied note with a trill moves on in the source when it does in the score", async ({ page }) => {
  await open(page);
  await write(page, "melody: C5/1!tr~ | C5/2 D5/2");
  expect(await seenAt(page, 1)).toEqual({ words: ["C5/1!tr~"], notes: [0] });
  expect(await seenAt(page, 2.5)).toEqual({ words: ["C5/2"], notes: [1] });
  expect(await seenAt(page, 3.5)).toEqual({ words: ["D5/2"], notes: [2] });
});
