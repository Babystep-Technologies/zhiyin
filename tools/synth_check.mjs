// Layer 10, sound (contract 0.5, Revision 1, D20): the WebAssembly build of zy-synth and
// `zy play --out` make the same WAV file: the same 44-byte header and length, and every sample
// within 1 step of 32,768 (the maths libraries of the browser and of the machine round a few
// values differently; Marshall chose this rule, answer A to Q4).
//
// usage: node tools/synth_check.mjs <zy_synth.wasm> <soundfont.sf2> <fixtures-out-dir> <wav-dir> <name>...
// <fixtures-out-dir>/<name>/performance.mid is the MIDI file `zy play` plays; <wav-dir>/<name>.wav is what `zy play` wrote.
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
    const midi = fs.readFileSync(`${outDir}/${name}/performance.mid`);
    const frames = x.render_sound(fontAt, font.length, put(midi), midi.length);
    const wasm = Buffer.from(new Uint8Array(x.memory.buffer, x.wav_ptr(), x.wav_len()));
    const native = fs.readFileSync(`${wavDir}/${name}.wav`);
    let detail = "";
    if (frames === 0) detail = "the WebAssembly synthesizer made no sound";
    else if (wasm.length !== native.length) detail = `the WebAssembly sound is ${wasm.length} bytes, zy play's is ${native.length}`;
    else if (!wasm.subarray(0, 44).equals(native.subarray(0, 44))) detail = "the two WAV headers differ";
    else {
      let worst = 0;
      for (let i = 44; i + 1 < wasm.length; i += 2) worst = Math.max(worst, Math.abs(wasm.readInt16LE(i) - native.readInt16LE(i)));
      if (worst > 1) detail = `a sample differs by ${worst} steps; at most 1 is allowed`;
    }
    results.push({ fixture: name, ok: detail === "", detail });
  } catch (e) {
    results.push({ fixture: name, ok: false, detail: String(e) });
  }
}
console.log(JSON.stringify(results));
