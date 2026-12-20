// Contract 0.1, section 6, "Playground browser tests": P4 (F14); changed by contract 0.5,
// Revision 1 (F45): Play now plays the rendered sound of the SoundFont, not a simple tone.
//
// Before the page loads, AudioBufferSourceNode.start is wrapped so the test can see the audio
// buffer the page plays: its rate, length, samples, and when it starts.
import { test, expect } from "@playwright/test";

test("P4: Play plays one sound buffer, 3.0 s at 44,100 Hz, loud at each of the four notes", async ({ page }) => {
  await page.addInitScript(() => {
    window.__sources = [];
    window.__oscillators = 0;
    const start = AudioBufferSourceNode.prototype.start;
    AudioBufferSourceNode.prototype.start = function (when = 0) {
      const b = this.buffer;
      window.__sources.push({
        lead: when - this.context.currentTime,
        rate: b.sampleRate,
        seconds: b.duration,
        left: Array.from(b.getChannelData(0)),
      });
      return start.call(this, when);
    };
    const osc = OscillatorNode.prototype.start;
    OscillatorNode.prototype.start = function (...a) {
      window.__oscillators++;
      return osc.apply(this, a);
    };
  });
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
  await page.locator("#source").fill("melody: C4/4 D E F");
  await expect(page.locator("#score svg g.note")).toHaveCount(4);

  await page.locator("#play").click();
  await expect.poll(() => page.evaluate(() => window.__sources.length), { timeout: 30_000 }).toBe(1);
  const s = await page.evaluate(() => ({ ...window.__sources[0], oscillators: window.__oscillators }));

  expect(s.rate).toBe(44100);
  expect(s.seconds).toBeCloseTo(3.0, 3);
  expect(s.lead).toBeGreaterThan(0.0);
  expect(s.lead).toBeLessThan(0.1);
  expect(s.oscillators).toBe(0);
  const rms = (from, to) => {
    const w = s.left.slice(Math.round(from * 44100), Math.round(to * 44100));
    return Math.sqrt(w.reduce((a, x) => a + x * x, 0) / w.length);
  };
  for (const t of [0, 0.5, 1.0, 1.5]) expect(rms(t + 0.05, t + 0.15), `note at ${t} s`).toBeGreaterThanOrEqual(0.003);
});
