// Contract 0.1, section 6, "Playground browser tests": P4 (F14).
//
// Before the page loads, OscillatorNode.start is wrapped so the test can see what
// the page schedules in Web Audio: each oscillator's frequency and start time.
import { test, expect } from "@playwright/test";

const midiHz = (key) => 440 * 2 ** ((key - 69) / 12);

test("P4: Play schedules MIDI 60, 62, 64, 65, each 0.5 seconds apart at tempo 120", async ({ page }) => {
  await page.addInitScript(() => {
    window.__scheduled = [];
    const start = OscillatorNode.prototype.start;
    OscillatorNode.prototype.start = function (when = 0) {
      window.__scheduled.push({ frequency: this.frequency.value, when });
      return start.call(this, when);
    };
  });
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
  await page.locator("#source").fill("melody: C4/4 D E F");
  await expect(page.locator("#score svg g.note")).toHaveCount(4);

  await page.locator("#play").click();
  await expect.poll(() => page.evaluate(() => window.__scheduled.length)).toBe(4);
  const scheduled = await page.evaluate(() => window.__scheduled);

  const expected = [60, 62, 64, 65].map(midiHz);
  scheduled.forEach((s, i) => expect(s.frequency).toBeCloseTo(expected[i], 2));
  const first = scheduled[0].when;
  scheduled.forEach((s, i) => expect(s.when - first).toBeCloseTo(i * 0.5, 6));
});
