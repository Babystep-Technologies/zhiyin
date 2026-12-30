// zhiyin in JavaScript: the hand-written wrapper around zy_wasm.wasm (Q7).
//
//   import { load } from "./zhiyin.mjs";
//   const zy = await load(wasmBytesOrUrl);
//   const out = zy.compile("melody: C4/4 D E F");
//   out.musicxml     string | null      (null when errors prevent a score)
//   out.midi         Uint8Array | null  (a Standard MIDI File of exactly what is written)
//   out.performance  Uint8Array | null  (the same as a player gives it: what to play)
//   out.diagnostics  [{ code, severity, line, column, message, help? }]
//   out.timeline     { quarter, tempos, bars, struck, notes: [{ start, end, from, to, staff, voice, grace, bar }] } | null
//                    which source text sounds when: `from` and `to` are positions in the source
//                    string, `start` and `end` are in quarter notes, `quarter` is in seconds;
//                    `tempos` is [{ start, seconds, quarter }]: from `start` on, which is `seconds`
//                    into the piece, a quarter note lasts `quarter` seconds;
//                    while a grace note sounds, it is the only one its staff sounds;
//                    `bars` is [{ start, end, printed, number, pass }]: the bars in the order played,
//                    `printed` counts them on the page from 0, `number` is 0 for the upbeat, and `pass`
//                    says which time it is; `bar` of a note is an index into it. What is played again
//                    is in both lists again;
//                    `struck` is [{ tick, end, channel, key, words }]: each note of the performance, and
//                    which of `notes` it sounds, by index
//
// The same compile() as the command line: ./verify layer 10 requires
// byte-identical outputs for every fixture. Works in browsers and in Node.

/**
 * Loads the WebAssembly module.
 * @param {BufferSource | URL | string | Response} wasm the module's bytes, or where to fetch them
 * @returns {Promise<{ compile(source: string): { musicxml: string | null, midi: Uint8Array | null, performance: Uint8Array | null, diagnostics: object[], timeline: object | null } }>}
 */
export async function load(wasm) {
  let bytes = wasm;
  if (typeof wasm === "string" || wasm instanceof URL) bytes = await fetch(wasm);
  if (typeof Response !== "undefined" && bytes instanceof Response) bytes = await bytes.arrayBuffer();
  const { instance } = await WebAssembly.instantiate(bytes, {});
  const x = instance.exports;
  const encoder = new TextEncoder();
  const decoder = new TextDecoder();

  // The memory can grow during any call, so take a fresh view each time.
  const view = (ptr, len) => new Uint8Array(x.memory.buffer, ptr, len);

  // The compiler counts UTF-8 bytes; a JavaScript string counts UTF-16 units.
  function inText(timeline, input) {
    if (!timeline || input.every((b) => b < 0x80)) return timeline;
    const unit = (byte) => decoder.decode(input.subarray(0, byte)).length;
    return { ...timeline, notes: timeline.notes.map((n) => ({ ...n, from: unit(n.from), to: unit(n.to) })) };
  }

  function compile(source) {
    const input = encoder.encode(String(source));
    const ptr = x.zy_alloc(input.length);
    try {
      view(ptr, input.length).set(input);
      x.zy_compile(ptr, input.length);
    } finally {
      x.zy_free(ptr, input.length);
    }
    const result = JSON.parse(decoder.decode(view(x.zy_result_json_ptr(), x.zy_result_json_len())));
    // slice() copies the bytes out, because the next compile reuses the buffer.
    const midi = result.midi ? view(x.zy_result_midi_ptr(), x.zy_result_midi_len()).slice() : null;
    const performance = result.midi ? view(x.zy_result_performance_ptr(), x.zy_result_performance_len()).slice() : null;
    return { musicxml: result.musicxml, midi, performance, diagnostics: result.diagnostics, timeline: inText(result.timeline, input) };
  }

  return { compile };
}
