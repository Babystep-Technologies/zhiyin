// Contract 0.10, D4: the page plays the performance, and gives tests the written sound beside it.
import { test, expect } from "@playwright/test";

async function open(page) {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
}

/** The lengths of the notes of a one-track MIDI file, in ticks, in the order they end. */
const lengthsOf = (bytes) => {
  const at = [...bytes.keys()].filter((k) => String.fromCharCode(...bytes.slice(k, k + 4)) === "MTrk");
  const lengths = [];
  for (const start of at) {
    let k = start + 8;
    let time = 0;
    let status = 0;
    const open = new Map();
    const number = () => {
      let n = 0;
      for (;;) {
        const b = bytes[k++];
        n = n * 128 + (b & 127);
        if (b < 128) return n;
      }
    };
    for (;;) {
      time += number();
      if (bytes[k] >= 128) status = bytes[k++];
      if (status === 0xff) {
        const kind = bytes[k++];
        const size = number();
        k += size;
        if (kind === 0x2f) break;
      } else if (status >> 4 === 0xc || status >> 4 === 0xd) k += 1;
      else {
        const [key, loud] = [bytes[k], bytes[k + 1]];
        k += 2;
        if (status >> 4 === 9 && loud > 0) open.set(key, time);
        else if (status >> 4 === 8 || status >> 4 === 9) lengths.push(time - open.get(key));
      }
    }
  }
  return lengths;
};

test("the compiler gives the written sound and the performance", async ({ page }) => {
  await open(page);
  const out = await page.evaluate(() => {
    const { midi, performance } = window.zhiyinPlayground.compile("melody: C4/4 D E F | (C4/2 D)");
    return { written: Array.from(midi), performance: Array.from(performance) };
  });
  // Quarter notes of 960 ticks stop a quarter early; the slur joins its notes, and its end is as written.
  const written = lengthsOf(out.written);
  const performed = lengthsOf(out.performance);
  expect(written.slice(0, 4)).toEqual([960, 960, 960, 960]);
  expect(performed.slice(0, 4)).toEqual([720, 720, 720, 720]);
  expect(performed.slice(4)).toEqual(written.slice(4));
});

test("Play sounds the performance", async ({ page }) => {
  await open(page);
  await page.fill("#source", "melody: C4/4 D E F");
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
  const same = await page.evaluate(async () => {
    const { player, compile } = window.zhiyinPlayground;
    const played = [];
    player.play = async (midi) => void played.push(Array.from(midi).join());
    document.getElementById("play").click();
    await new Promise((done) => setTimeout(done, 50));
    const out = compile(document.getElementById("source").value);
    return { performance: played[0] === Array.from(out.performance).join(), written: played[0] === Array.from(out.midi).join() };
  });
  expect(same).toEqual({ performance: true, written: false });
});
