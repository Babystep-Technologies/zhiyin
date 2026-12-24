// Contract 0.2, section 6, "Playground browser tests": P13 (F22, Q2 and Q3).
//
// The playground collects no feedback and carries no email address. The page has no
// Feedback control and no mailto: link, and none of the text files zhiyin writes for
// a version (plus Verovio's NOTICE.txt) contains `mailto:` or an email address.
// Verovio's two JavaScript files are third-party and served unmodified; they hold
// lookalike strings (MEI attribute names such as att.beaming.vis@beam.rend), so they
// are not scanned (Q3).
import { test, expect } from "@playwright/test";
import { readdirSync, statSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { join, relative, sep } from "node:path";

const dist = fileURLToPath(new URL("../dist", import.meta.url));
const TEXT = /\.(html|mjs|js|css|txt)$/;
const THIRD_PARTY_SCRIPT = /(^|\/)verovio\/verovio(-module)?\.mjs$/;
const ADDRESS = /[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+\.[A-Za-z]{2,}/;

// Every file the build wrote, as the path the server serves it at.
function built(dir = dist) {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    return statSync(path).isDirectory() ? built(path) : [relative(dist, path).split(sep).join("/")];
  });
}

test("P13: no Feedback control, no mailto: link and no email address in what the playground serves", async ({ page, request }) => {
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-ready", "true", { timeout: 15_000 });
  await expect(page.locator("#feedback")).toHaveCount(0);
  await expect(page.locator('a[href^="mailto:"]')).toHaveCount(0);

  const files = built().filter((f) => TEXT.test(f) && !THIRD_PARTY_SCRIPT.test(f));
  expect(files.length, "files scanned").toBeGreaterThan(5);
  expect(files, "the playground's own page and script are scanned").toEqual(
    expect.arrayContaining([expect.stringMatching(/v\d+\.\d+\/index\.html$/), expect.stringMatching(/v\d+\.\d+\/app\.mjs$/), expect.stringMatching(/verovio\/NOTICE\.txt$/)]),
  );
  for (const file of files) {
    const response = await request.get(`/${file}`);
    expect(response.status(), `GET /${file}`).toBe(200);
    const text = await response.text();
    expect(text, `${file} mentions mailto:`).not.toContain("mailto:");
    expect(text.match(ADDRESS)?.[0] ?? null, `${file} holds an email address`).toBeNull();
  }
});
