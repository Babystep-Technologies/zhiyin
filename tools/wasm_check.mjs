// Layer 10: the WebAssembly build of compile() must agree byte for byte with `zy build`.
//
// Usage: node tools/wasm_check.mjs <zy_wasm.wasm> <tests/fixtures> <target/verify/fixtures> [fixture-id]
//
// For every normal fixture with an `input.zy` (Core IR fixtures never pass through
// compile), this compiles the source through zhiyin.mjs and compares:
//   score.musicxml  with out.musicxml (both absent, or the same bytes)
//   score.mid       with out.midi     (both absent, or the same bytes)
//   performance.mid with out.performance (both absent, or the same bytes)
//   diagnostics.json with JSON.stringify(out.diagnostics, null, 2)
// Prints a JSON list of {fixture, ok, detail} and exits 0; verify.py records them.

import { readFileSync, readdirSync, existsSync } from "node:fs";
import { join } from "node:path";
import { load } from "../crates/zy-wasm/zhiyin.mjs";

const [wasmPath, fixturesDir, outDir, only] = process.argv.slice(2);
const results = [];

function compareBytes(name, expected, got) {
  if (expected === null && got === null) return null;
  if (expected === null) return `${name}: zy build wrote none, wasm produced ${got.length} bytes`;
  if (got === null) return `${name}: zy build wrote ${expected.length} bytes, wasm produced none`;
  if (Buffer.compare(Buffer.from(expected), Buffer.from(got)) !== 0) {
    const a = Buffer.from(expected), b = Buffer.from(got);
    let i = 0;
    while (i < a.length && i < b.length && a[i] === b[i]) i++;
    return `${name}: differs at byte ${i} (zy build ${a.length} bytes, wasm ${b.length} bytes)`;
  }
  return null;
}

let zy;
try {
  zy = await load(readFileSync(wasmPath));
} catch (e) {
  console.log(JSON.stringify([{ fixture: "wasm", ok: false, detail: `cannot load ${wasmPath}: ${e.message}` }]));
  process.exit(0);
}

const ids = readdirSync(fixturesDir, { withFileTypes: true })
  .filter((d) => d.isDirectory())
  .map((d) => d.name)
  .filter((id) => !existsSync(join(fixturesDir, id, ".selftest")))
  .filter((id) => existsSync(join(fixturesDir, id, "input.zy")))
  .filter((id) => !only || id === only)
  .sort();

for (const id of ids) {
  const out = join(outDir, id);
  const read = (name) => (existsSync(join(out, name)) ? readFileSync(join(out, name)) : null);
  let detail = [];
  try {
    const source = readFileSync(join(fixturesDir, id, "input.zy"), "utf8");
    const got = zy.compile(source);
    const xml = got.musicxml === null ? null : new TextEncoder().encode(got.musicxml);
    const diags = new TextEncoder().encode(JSON.stringify(got.diagnostics, null, 2));
    detail = [
      compareBytes("score.musicxml", read("score.musicxml"), xml),
      compareBytes("score.mid", read("score.mid"), got.midi),
      compareBytes("performance.mid", read("performance.mid"), got.performance),
      compareBytes("diagnostics.json", read("diagnostics.json"), diags),
    ].filter(Boolean);
  } catch (e) {
    detail = [`compile threw: ${e.message}`];
  }
  results.push({ fixture: id, ok: detail.length === 0, detail: detail.join("\n") });
}

console.log(JSON.stringify(results));
