// Builds the playground into dist/: the page, the compiler (zy-wasm) and Verovio.
// Run `cargo build -p zy-wasm --target wasm32-unknown-unknown --release` first.
import { copyFileSync, existsSync, mkdirSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "..");
const dist = join(here, "dist");
const wasm = join(root, "target", "wasm32-unknown-unknown", "release", "zy_wasm.wasm");
if (!existsSync(wasm)) {
  console.error(`missing ${wasm}\nbuild it with: cargo build -p zy-wasm --target wasm32-unknown-unknown --release`);
  process.exit(1);
}

rmSync(dist, { recursive: true, force: true });
mkdirSync(join(dist, "verovio"), { recursive: true });
const copy = (from, to) => copyFileSync(from, join(dist, to));
for (const f of readdirSync(join(here, "src"))) copy(join(here, "src", f), f);
copy(join(root, "crates", "zy-wasm", "zhiyin.mjs"), "zhiyin.mjs");
copy(wasm, "zy_wasm.wasm");
// Verovio's own files, unmodified (LGPL-3.0-only; see NOTICE.txt).
const vrv = join(here, "node_modules", "verovio", "dist");
copy(join(vrv, "verovio-module.mjs"), "verovio/verovio-module.mjs");
copy(join(vrv, "verovio.mjs"), "verovio/verovio.mjs");
writeFileSync(
  join(dist, "verovio", "NOTICE.txt"),
  `The files in this folder are Verovio 6.4.1, unmodified, from the npm package "verovio".
Verovio is licensed under the GNU Lesser General Public License, version 3 only.
Licence: https://www.gnu.org/licenses/lgpl-3.0.html
Source:  https://github.com/rism-digital/verovio/tree/version-6.4.1
You may replace these files with another build of Verovio with the same interface.
`,
);
console.log(`built ${dist}`);
