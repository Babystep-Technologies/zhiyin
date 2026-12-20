// Builds the playground into dist/: the page, the compiler (zy-wasm) and Verovio.
// Run `cargo build -p zy-wasm --target wasm32-unknown-unknown --release` first.
import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "..");
const out = join(here, "dist");
// Every version lives at its own path (/v0.1/), so an old share link opens the
// playground it was written for. The version comes from the workspace Cargo.toml.
const cargo = readFileSync(join(root, "Cargo.toml"), "utf8");
const [, major, minor] = cargo.match(/^version = "(\d+)\.(\d+)\./m) ?? [];
if (major === undefined) throw new Error("no version in Cargo.toml");
const version = `v${major}.${minor}`;
const dist = join(out, version);
const wasm = join(root, "target", "wasm32-unknown-unknown", "release", "zy_wasm.wasm");
if (!existsSync(wasm)) {
  console.error(`missing ${wasm}\nbuild it with: cargo build -p zy-wasm --target wasm32-unknown-unknown --release`);
  process.exit(1);
}

const synth = join(root, "target", "wasm32-unknown-unknown", "release", "zy_synth.wasm");
if (!existsSync(synth)) {
  console.error(`missing ${synth}\nbuild it with: cargo build -p zy-synth --target wasm32-unknown-unknown --release`);
  process.exit(1);
}
// The SoundFont: fetched once and checked by SHA-256 (tools/fetch_soundfont.py).
const soundfont = execFileSync("python3", [join(root, "tools", "fetch_soundfont.py")], { encoding: "utf8" }).trim().split("\n").pop();

rmSync(out, { recursive: true, force: true });
mkdirSync(join(dist, "verovio"), { recursive: true });
const copy = (from, to) => copyFileSync(from, join(dist, to));
for (const f of readdirSync(join(here, "src"))) copy(join(here, "src", f), f);
copy(join(root, "crates", "zy-wasm", "zhiyin.mjs"), "zhiyin.mjs");
copy(wasm, "zy_wasm.wasm");
copy(synth, "zy_synth.wasm");
// Our own copy of the SoundFont, shared by every version, never the author's link (his licence).
mkdirSync(join(out, "sounds"), { recursive: true });
copyFileSync(soundfont, join(out, "sounds", "GeneralUser-GS.sf2"));
writeFileSync(join(out, "sounds", "NOTICE.txt"), readFileSync(join(root, "NOTICE")));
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
// The root opens the newest version, keeping any share link's `#` part.
writeFileSync(
  join(out, "index.html"),
  `<!doctype html><meta charset="utf-8"><title>Zhiyin playground</title>
<script>location.replace("${version}/" + location.hash)</script>
<a href="${version}/">Open the Zhiyin playground ${version}</a>
`,
);
console.log(`built ${dist}`);
