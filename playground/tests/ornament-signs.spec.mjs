// Ornaments with accidentals of their own (contract 0.12, D11) in the playground: every sign is drawn, also those
// that Verovio leaves out at a mordent and a prall, and the brackets are part of the note's word.
import { expect, test } from "@playwright/test";
import { tokens } from "../src/highlight.mjs";

const open = async (page, text) => {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
  await page.locator("#source").fill(text);
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
};

/** For each ornament on the page of this kind, left to right in each staff, the shapes it is drawn with. */
const shapes = (page, kind) =>
  page.locator(`#score g.${kind}`).evaluateAll((all) => all.map((g) => [...g.querySelectorAll("use")].map((u) => (u.getAttribute("href") ?? u.getAttribute("xlink:href")).slice(1, 5))));

const [FLAT, NATURAL, SHARP] = ["E260", "E261", "E262"];

test("a turn has a sign over it and one under it, a trill one over it", async ({ page }) => {
  await open(page, "tempo 60\nmelody: C5/2!turn[Db B=] D!tr[Eb]");
  const [turn] = await shapes(page, "turn");
  expect(turn).toHaveLength(3);
  expect(turn).toEqual(expect.arrayContaining([FLAT, NATURAL]));
  expect((await shapes(page, "trill"))[0]).toContain(FLAT);
});

test("each mordent and prall has its own sign, in two parts and two voices", async ({ page }) => {
  await open(
    page,
    `part pno piano
part vln violin
pno.rh: G4/2!mordent[F#] A!prall[Bb] | G4/2!mordent A!prall[B=]
pno.lh.1: C4/2!prall[Db] E3!mordent | C4/1!mordent[Bb]
pno.lh.2: C3/1!mordent[B=] | C3/1
vln: C5/1!mordent[Bb] | D5/2!prall[E#] D`,
  );
  const drawn = await shapes(page, "mordent");
  const signs = drawn.map((s) => s.filter((x) => [FLAT, NATURAL, SHARP].includes(x))[0] ?? null);
  expect(signs).toEqual([SHARP, FLAT, FLAT, null, NATURAL, FLAT, null, NATURAL, FLAT, SHARP]);
});

test("the note's word goes to the end of its brackets", async ({ page }) => {
  await open(page, "tempo 60\nmelody: C5/2!turn[Db B=] D");
  const lit = await page.evaluate(async () => {
    const { player, spotlight, compile } = window.zhiyinPlayground;
    const source = document.getElementById("source").value;
    Object.defineProperty(player, "playing", { value: true, configurable: true });
    Object.defineProperty(player, "position", { get: () => 0.5, configurable: true });
    spotlight.follow(source, compile(source).timeline);
    spotlight.start();
    for (let i = 0; i < 2; i++) await new Promise((done) => requestAnimationFrame(done));
    return document.querySelector("#source-marks mark")?.textContent;
  });
  expect(lit).toBe("C5/2!turn[Db B=]");
});

test("an ornament and its brackets have one colour", () => {
  const coloured = (line) => tokens(line).filter((r) => r.cls === "mark").map((r) => r.text);
  expect(coloured("melody: C5/2!turn[Db B=] D!tr [C4 E4]")).toEqual(["!turn[Db B=]", "!tr"]);
});
