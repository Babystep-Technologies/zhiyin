// Syntax highlighting in the source box (playground only; no compiler change).
import { test, expect } from "@playwright/test";
import { tokens } from "../src/highlight.mjs";
import { TUNES } from "../src/tunes.mjs";
import { WHATS_NEW } from "../src/whatsnew.mjs";

const classes = (text) => tokens(text).filter((r) => r.cls).map((r) => `${r.cls}:${r.text}`);

test.describe("the tokenizer", () => {
  test("header words, labels, notes and lengths", () => {
    expect(classes('title "Ode"\nkey G major\nmelody: Bb4/4. D#5 r q')).toEqual([
      "key:title", 'string:"Ode"', "key:key", "note:G", "key:major",
      "label:melody", "note:Bb4", "length:/4.", "note:D#5", "rest:r", "rest:q",
    ]);
  });

  test("a staff label with a hand, bars, marks, dynamics and a comment", () => {
    expect(classes("pno.rh: p C5/4!tr^3 | mf D // soft")).toEqual([
      "label:pno.rh", "mark:p", "note:C5", "length:/4", "mark:!tr", "mark:^3", "bar:|", "mark:mf", "note:D",
      "comment:// soft",
    ]);
  });

  test("a made-up name is plain, and bass is not a flat B", () => {
    expect(classes("let bass = [C3 E3]")).toEqual(["key:let", "brace:[", "note:C3", "note:E3", "brace:]"]);
  });

  test("a lone quote and a lowercase note do not break it", () => {
    expect(classes('title "open')).toEqual(["key:title", 'string:"open']);
    expect(classes("c4")).toEqual([]);
  });

  test("the runs always give back the text exactly", () => {
    const texts = [...TUNES.map((t) => t.text), ...WHATS_NEW.flatMap((v) => v.items.map((i) => i.example)).filter(Boolean),
      "", "\n\n", "  \t C4/4 ~ ## \u00e9\u4e2d", 'a "b'];
    for (const text of texts) expect(tokens(text).map((r) => r.text).join("")).toBe(text);
  });
});

async function open(page) {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
}

test.describe("in the playground", () => {
  test("the coloured layer holds the editor's text exactly, and the editor's own text is hidden", async ({ page }) => {
    await open(page);
    const text = "title \"Hi\"\npart pno piano\npno.rh: p C5/4 D | E/2 // end\npno.lh: R";
    await page.locator("#source").fill(text);
    await expect(page.locator("#source-highlight .hl-key").first()).toHaveText("title");
    await expect(page.locator("#source-highlight div")).toHaveText(text + "\n", { useInnerText: false });
    await expect(page.locator(".source-box")).toHaveClass(/highlighted/);
    await expect(page.locator("#source")).toHaveCSS("color", "rgba(0, 0, 0, 0)");
    await expect(page.locator("#source-highlight .hl-label").first()).toHaveText("pno.rh");
    await expect(page.locator("#source-highlight .hl-comment")).toHaveText("// end");
  });

  test("text set by a tune arrow is coloured too", async ({ page }) => {
    await open(page);
    await page.locator("#tune-next").click();
    const first = TUNES[0].text.split("\n")[0].split(" ")[0];
    await expect(page.locator("#source-highlight .hl-key").first()).toHaveText(first);
  });

  test("the layer lies exactly over the text and follows the scroll", async ({ page }) => {
    await open(page);
    await page.locator("#source").fill(Array.from({ length: 80 }, (_, i) => `// line ${i}`).join("\n"));
    const box = async (sel) => page.locator(sel).evaluate((e) => {
      const r = e.getBoundingClientRect();
      return { x: r.x, y: r.y, w: r.width, h: r.height };
    });
    const t = await box("#source");
    const h = await box("#source-highlight");
    expect(Math.abs(h.x - t.x - 1)).toBeLessThan(2); // inside the 1px border
    expect(Math.abs(h.y - t.y - 1)).toBeLessThan(2);
    await page.locator("#source").evaluate((e) => (e.scrollTop = 300));
    await expect.poll(() => page.locator("#source-highlight div").evaluate((e) => new DOMMatrix(getComputedStyle(e).transform).m42)).toBe(-300);
  });

  test("the colours read well in both themes", async ({ page }) => {
    await open(page);
    await page.locator("#source").fill("title \"x\"");
    // The editor's background and the colour of a header word, once the theme has settled.
    const settled = { light: ["rgb(241, 236, 224)", "rgb(122, 62, 157)"], dark: ["rgb(24, 21, 18)", "rgb(201, 160, 232)"] };
    const lum = (c) => {
      const [r, g, b] = c.match(/\d+/g).map((v) => {
        const x = v / 255;
        return x <= 0.03928 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4;
      });
      return 0.2126 * r + 0.7152 * g + 0.0722 * b;
    };
    for (const [theme, [bg, fg]] of Object.entries(settled)) {
      await page.locator(`[data-theme-choice="${theme}"]`).click();
      await expect(page.locator("#source")).toHaveCSS("background-color", bg);
      await expect(page.locator("#source-highlight .hl-key")).toHaveCSS("color", fg);
      const [hi, lo] = [lum(fg), lum(bg)].sort((a, b) => b - a);
      expect((hi + 0.05) / (lo + 0.05)).toBeGreaterThan(4.5);
    }
  });
});
