// Contract 0.1, section 6, "Playground browser tests": P5-P7 (F15).
import { test, expect } from "@playwright/test";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

// The link names the version it was made in: /v<major>.<minor>/, from the workspace Cargo.toml
// (the same source build.mjs uses), so the test needs no edit when a version is released.
const [, MAJOR, MINOR] = readFileSync(fileURLToPath(new URL("../../Cargo.toml", import.meta.url)), "utf8").match(/^version = "(\d+)\.(\d+)\./m);
const VERSION_PATH = `/v${MAJOR}.${MINOR}/#`;

const SOURCE = 'title "Shared"\ntime 3/4\nmelody: G4/4 A B | C5/2.';

async function open(page, url = "/") {
  await page.goto(url);
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
}

async function typeAndShare(page, context) {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await open(page);
  await page.locator("#source").fill(SOURCE);
  await expect(page.locator("#score svg g.note")).toHaveCount(4);
  await page.locator("#share").dispatchEvent("click"); // Share is hidden for now
  await expect(page.locator("#share-status")).toContainText("copied");
  return page.evaluate(() => navigator.clipboard.readText());
}

test("P5: a copied share link opens the same source in a new page", async ({ page, context }) => {
  const link = await typeAndShare(page, context);
  expect(link).toContain(VERSION_PATH);

  const other = await context.newPage();
  await open(other, link);
  await expect(other.locator("#source")).toHaveValue(SOURCE);
  await expect(other.locator("#score svg g.note")).toHaveCount(4);
});

// Contract 0.1, section 2: the syntax 0.1 adds.
const TOPICS = [
  "notes", "accidentals", "barline-rule", "octaves", "lengths", "dots", "carrying",
  "bars", "title", "time", "tempo", "part", "blocks",
];

// Contract 0.3, section 6, "What's new for 0.3": its three items must be there.
const TOPICS_0_3 = ["rest", "bar-rest", "left-out"];
const TOPICS_0_4 = ["tie", "tie-barline", "tie-sign", "tie-auto"];
// Contract 0.5, section 6, "What's new for 0.5".
const TOPICS_0_5 = ["piano", "chord", "chord-q", "chord-tie", "sound"];
// Contract 0.6, section 6, "What's new for 0.6".
const TOPICS_0_6 = ["named-chord", "let", "chord-symbols"];
// Contract 0.7, section 6, "What's new for 0.7".
const TOPICS_0_7 = ["acciaccatura", "appoggiatura", "ornaments"];
// Contract 0.8, section 6, "Changed expectations".
const TOPICS_0_8 = ["trill", "mordent", "turn", "fingering"];
// Contract 0.9, section 6, "Changed expectations".
const TOPICS_0_9 = ["dynamics", "hairpin", "slur", "articulation", "tempo-change", "fermata"];

test("P7: What's new lists 0.1's syntax with one example each", async ({ page }) => {
  await open(page);
  await expect(page.locator("#whats-new")).toBeHidden();
  await page.locator("#whats-new-button").click();
  await expect(page.locator("#whats-new")).toBeVisible();
  await expect(page.locator("#whats-new")).toContainText("0.1");

  const items = page.locator("#whats-new li[data-topic]");
  const topics = await items.evaluateAll((els) => els.map((el) => el.dataset.topic));
  for (const topic of TOPICS) expect(topics, `topic ${topic}`).toContain(topic);
  for (const topic of TOPICS_0_3) expect(topics, `topic ${topic}`).toContain(topic);
  for (const topic of TOPICS_0_4) expect(topics, `topic ${topic}`).toContain(topic);
  for (const topic of TOPICS_0_5) expect(topics, `topic ${topic}`).toContain(topic);
  for (const topic of TOPICS_0_6) expect(topics, `topic ${topic}`).toContain(topic);
  for (const topic of TOPICS_0_7) expect(topics, `topic ${topic}`).toContain(topic);
  for (const topic of TOPICS_0_8) expect(topics, `topic ${topic}`).toContain(topic);
  for (const topic of TOPICS_0_9) expect(topics, `topic ${topic}`).toContain(topic);

  for (const item of await items.all()) {
    await expect(item.locator("code.example")).toHaveCount(1);
    const example = await item.locator("code.example").textContent();
    const out = await page.evaluate((src) => window.zhiyinPlayground.compile(src), example);
    // Hints are allowed: an example may show one on purpose (0.3, Q2). Errors are not.
    expect(out.diagnostics.filter((d) => d.severity === "error"), `example: ${example}`).toEqual([]);
    expect(out.musicxml).not.toBeNull();
  }

  // Each example can be tried in the editor.
  const first = items.first();
  const example = await first.locator("code.example").textContent();
  await first.locator("button.try").click();
  await expect(page.locator("#source")).toHaveValue(example);
  await expect(page.locator("#score")).toHaveAttribute("data-state", "current");
});
