// The pedal (contract 0.12, D5) in the playground: its signs are printed and its words coloured,
// and words beside it still find their own notes.
import { expect, test } from "@playwright/test";

const open = async (page, text) => {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
  await page.locator("#source").fill(text);
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
};
const PEDAL = "tempo 60\npart pno piano\npno.rh: ped C5/4 E ped G B | C6/1\npno.lh: C3/2 G2 | C3/2 * r";

test("the pedal's signs are printed, and its words have the colour of a word", async ({ page }) => {
  await open(page, PEDAL);
  await expect(page.locator("#score g.pedal")).toHaveCount(4); // Ped., star, Ped., star
  const words = await page.locator("#source-highlight [class^=hl-]").evaluateAll((all) => all.filter((s) => ["ped", "*"].includes(s.textContent)).map((s) => [s.textContent, s.className]));
  expect(words).toEqual([["ped", "hl-key"], ["ped", "hl-key"], ["*", "hl-key"]]);
});

test("words beside the pedal still light up their own notes", async ({ page }) => {
  await open(page, PEDAL);
  await page.locator("#source").evaluate((e) => {
    const at = e.value.indexOf("E ped G");
    e.focus();
    e.setSelectionRange(at, at + "E ped G".length);
  });
  const picked = () => page.evaluate(() => [...document.querySelectorAll("#score g.note.picked")].map((n) => window.zhiyinPlayground.toolkit.getMIDIValuesForElement(n.id).pitch));
  await expect.poll(picked).toEqual([76, 79]);
});
