// The sound (contract 0.5, Revision 1, D18): the WebAssembly synthesizer (zy-synth) and the
// SoundFont GeneralUser GS. Both load on first use and are kept, so only the first Play waits.

export const SOUNDFONT_MB = 32;
export const RATE = 44100;

let loading = null; // a promise of { x, fontAt, fontLength }

function load() {
  loading ??= (async () => {
    const [wasm, font] = await Promise.all([
      fetch(new URL("./zy_synth.wasm", import.meta.url)),
      fetch(new URL("../sounds/GeneralUser-GS.sf2", import.meta.url)),
    ]);
    if (!wasm.ok || !font.ok) throw new Error("the sounds could not be downloaded");
    const [{ instance }, bytes] = await Promise.all([
      WebAssembly.instantiate(await wasm.arrayBuffer(), {}),
      font.arrayBuffer().then((b) => new Uint8Array(b)),
    ]);
    const x = instance.exports;
    const fontAt = x.alloc(bytes.length);
    new Uint8Array(x.memory.buffer, fontAt, bytes.length).set(bytes);
    return { x, fontAt, fontLength: bytes.length };
  })().catch((e) => {
    loading = null; // a failed load can be tried again
    throw e;
  });
  return loading;
}

/** Downloads the synthesizer and the SoundFont if they are not here yet. */
export const ready = load;

/**
 * Renders a MIDI file to sound: two Float32Arrays at 44,100 Hz, as long as the score plus a
 * 1 second release tail.
 * @param {Uint8Array} midi
 */
export async function renderSound(midi) {
  const { x, fontAt, fontLength } = await load();
  const midiAt = x.alloc(midi.length);
  new Uint8Array(x.memory.buffer, midiAt, midi.length).set(midi);
  const frames = x.render_sound(fontAt, fontLength, midiAt, midi.length);
  if (frames === 0) throw new Error("the sound could not be made");
  // Copy out: the next render reuses the wasm memory.
  const left = new Float32Array(x.memory.buffer, x.left_ptr(), frames).slice();
  const right = new Float32Array(x.memory.buffer, x.right_ptr(), frames).slice();
  return { rate: RATE, left, right };
}
