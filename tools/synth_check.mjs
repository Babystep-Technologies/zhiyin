// Layer 10, sound (contract 0.5, Revision 1, D20): the WebAssembly build of zy-synth and
// `zy play --out` make the same WAV file, byte for byte.
//
// usage: node tools/synth_check.mjs <zy_synth.wasm> <soundfont.sf2> <fixtures-out-dir> <wav-dir> <name>...
// <fixtures-out-dir>/<name>/score.mid is the MIDI file; <wav-dir>/<name>.wav is what `zy play` wrote.
import fs from "node:fs";

const [wasmPath, fontPath, outDir, wavDir, ...names] = process.argv.slice(2);
const { instance } = await WebAssembly.instantiate(fs.readFileSync(wasmPath), {});
const x = instance.exports;
const font = fs.readFileSync(fontPath);
const put = (bytes) => {
  const at = x.alloc(bytes.length);
  new Uint8Array(x.memory.buffer, at, bytes.length).set(bytes);
  return at;
};
const fontAt = put(font);
const results = [];
for (const name of names) {
  try {
    const midi = fs.readFileSync(`${outDir}/${name}/score.mid`);
    const frames = x.render_sound(fontAt, font.length, put(midi), midi.length);
    const wasm = Buffer.from(new Uint8Array(x.memory.buffer, x.wav_ptr(), x.wav_len()));
    const native = fs.readFileSync(`${wavDir}/${name}.wav`);
    const same = frames > 0 && wasm.equals(native);
    results.push({ fixture: name, ok: same, detail: same ? "" : `the WebAssembly sound (${wasm.length} bytes) differs from zy play (${native.length} bytes)` });
  } catch (e) {
    results.push({ fixture: name, ok: false, detail: String(e) });
  }
}
console.log(JSON.stringify(results));
