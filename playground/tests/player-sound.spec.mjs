// The player is heard: the sound that reaches the speakers, not only which notes are sent.
import { expect, test } from "@playwright/test";

const open = async (page) => {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
};
const write = async (page, text) => {
  await page.locator("#source").fill(text);
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
};
const play = (page) => page.locator("#play");
const head = async (page, n) => {
  const box = await page.locator("#score g.note .notehead").nth(n).boundingBox();
  return { x: box.x + box.width / 2, y: box.y + box.height / 2 };
};
const clickNote = async (page, n) => {
  const { x, y } = await head(page, n);
  await page.mouse.click(x, y);
};
const select = (page, words) =>
  page.locator("#source").evaluate((e, w) => {
    const from = e.value.indexOf(w);
    if (from < 0) throw new Error(`not in the source: ${w}`);
    e.focus();
    e.setSelectionRange(from, from + w.length);
  }, words);
// Clicks a length in the source, which has a colour and so an element of its own to aim at.
const clickLength = async (page, n) => {
  const box = await page.locator("#source-highlight .hl-length").nth(n).boundingBox();
  await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2);
};

test("a chosen place, a part and Resume are heard, not only shown", async ({ page }) => {
  // Listens to what reaches the speakers: every connection to them also goes to a meter.
  await page.addInitScript(() => {
    const connect = AudioNode.prototype.connect;
    AudioNode.prototype.connect = function (to, ...rest) {
      if (to instanceof AudioDestinationNode) {
        window.meter ??= new AnalyserNode(this.context, { fftSize: 8192 });
        connect.call(this, window.meter);
      }
      return connect.call(this, to, ...rest);
    };
    window.loudness = () => {
      if (!window.meter) return 0;
      const wave = new Float32Array(window.meter.fftSize);
      window.meter.getFloatTimeDomainData(wave);
      return Math.max(...wave.map(Math.abs));
    };
  });
  await open(page);
  await write(page, "tempo 60\nmelody: C4/4 D/4 E/4 F/4 | G/2 A/2");
  const heard = async (what) => {
    await play(page).click();
    await page.waitForFunction(() => window.zhiyinPlayground.player.playing, null, { timeout: 30_000 });
    await expect.poll(() => page.evaluate(() => window.loudness()), { message: what, timeout: 1500 }).toBeGreaterThan(0.01);
    await play(page).click();
    await expect.poll(() => page.evaluate(() => window.loudness()), { message: `${what}, paused` }).toBeLessThan(0.001);
  };
  await heard("from the start");
  await heard("Resume");
  await clickNote(page, 2);
  await heard("from a note");
  await clickLength(page, 4);
  await heard("from a word");
  await select(page, "E/4 F/4 | G/2");
  await heard("a part");
});
