// Reads a Standard MIDI File into notes with times in seconds (F14).
//
// Playback uses the sound reading, the MIDI file compile() produces, so the
// playground sounds exactly what ./verify checks with mido. Only what zhiyin
// writes is needed: formats 0 and 1, ticks per quarter, note on and off, and
// tempo; every other event is skipped by its length.

/**
 * @param {Uint8Array} bytes a Standard MIDI File
 * @returns {{ key: number, velocity: number, channel: number, start: number, end: number }[]}
 *   notes sorted by start time, in seconds. The array's `end` property is where the file ends, in
 *   seconds: the score's end, which can be later than the last note (a rest at the end is heard)
 */
export function readMidi(bytes) {
  return parse(bytes);
}

/**
 * The same file with every note taken out but these. What is taken out becomes a controller that
 * does nothing, so every other byte and time stays as it is.
 * @param {Uint8Array} bytes a Standard MIDI File, as zhiyin writes it: every event has its status byte
 * @param {{ tick: number, end: number, channel: number, key: number }[]} kept
 */
export function onlyNotes(bytes, kept) {
  const out = bytes.slice();
  // How many of each event to keep: both hands may strike or leave one key together.
  const left = new Map();
  const name = (on, tick, channel, key) => `${on ? "on" : "off"}:${tick}:${channel}:${key}`;
  for (const { tick, end, channel, key } of kept) {
    for (const id of [name(true, tick, channel, key), name(false, end, channel, key)]) left.set(id, (left.get(id) ?? 0) + 1);
  }
  parse(bytes, (on, tick, channel, key, at) => {
    const id = name(on, tick, channel, key);
    const count = left.get(id) ?? 0;
    if (count > 0) left.set(id, count - 1);
    else out.set([0xb0 | channel, 119, 0], at);
  });
  return out;
}

/** `seen` is told each note-on and note-off, and at which byte it begins. */
function parse(bytes, seen = () => {}) {
  const data = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  let at = 0;
  const u8 = () => data.getUint8(at++);
  const u16 = () => ((at += 2), data.getUint16(at - 2));
  const u32 = () => ((at += 4), data.getUint32(at - 4));
  const text = (n) => String.fromCharCode(...bytes.subarray(at, (at += n)));
  const varlen = () => {
    let value = 0;
    for (let i = 0; i < 4; i++) {
      const b = u8();
      value = (value << 7) | (b & 0x7f);
      if (!(b & 0x80)) return value;
    }
    throw new Error("bad variable-length number");
  };

  if (text(4) !== "MThd") throw new Error("not a MIDI file");
  const headerLength = u32();
  const headerEnd = at + headerLength;
  u16(); // format
  const trackCount = u16();
  const division = u16();
  if (division & 0x8000) throw new Error("SMPTE time is not supported");
  at = headerEnd;

  const tempos = []; // { tick, usPerQuarter }
  const raw = []; // { key, velocity, channel, startTick, endTick }
  let fileEndTick = 0; // the latest end-of-track of any track
  for (let t = 0; t < trackCount; t++) {
    if (text(4) !== "MTrk") throw new Error(`track ${t + 1}: missing MTrk`);
    const end = u32() + at;
    let tick = 0;
    let status = 0;
    const open = new Map(); // "channel:key" -> its sounding notes: a key one hand holds can be struck by the other
    while (at < end) {
      tick += varlen();
      let byte = u8();
      if (byte === 0xff) {
        const type = u8();
        const length = varlen();
        if (type === 0x51 && length === 3) {
          tempos.push({ tick, usPerQuarter: (u8() << 16) | (u8() << 8) | u8() });
        } else {
          at += length;
        }
        continue;
      }
      if (byte === 0xf0 || byte === 0xf7) {
        at += varlen();
        continue;
      }
      if (byte & 0x80) {
        status = byte;
        byte = u8();
      } // otherwise running status: `byte` is the first data byte
      const kind = status & 0xf0;
      const channel = status & 0x0f;
      const eventAt = at - 2; // its status byte, when it has one of its own
      const second = kind === 0xc0 || kind === 0xd0 ? null : u8();
      const id = `${channel}:${byte}`;
      if (kind === 0x90 && second > 0) {
        open.set(id, [...(open.get(id) ?? []), { key: byte, velocity: second, channel, startTick: tick }]);
        seen(true, tick, channel, byte, eventAt);
      } else if (kind === 0x80 || (kind === 0x90 && second === 0)) {
        seen(false, tick, channel, byte, eventAt);
        // A MIDI file does not say which note ends: the first struck ends first, as the checks read it.
        const [note, ...rest] = open.get(id) ?? [];
        if (note) {
          raw.push({ ...note, endTick: tick });
          open.set(id, rest);
        }
      }
    }
    fileEndTick = Math.max(fileEndTick, tick);
    at = end;
  }

  // Ticks to seconds through the tempo map (120 bpm until the first tempo event).
  tempos.sort((a, b) => a.tick - b.tick);
  const seconds = (tick) => {
    let time = 0;
    let lastTick = 0;
    let usPerQuarter = 500_000;
    for (const change of tempos) {
      if (change.tick >= tick) break;
      time += ((change.tick - lastTick) * usPerQuarter) / division / 1e6;
      lastTick = change.tick;
      usPerQuarter = change.usPerQuarter;
    }
    return time + ((tick - lastTick) * usPerQuarter) / division / 1e6;
  };

  const notes = raw
    .map((n) => ({ key: n.key, velocity: n.velocity, channel: n.channel, start: seconds(n.startTick), end: seconds(n.endTick) }))
    .sort((a, b) => a.start - b.start || a.key - b.key);
  notes.end = seconds(fileEndTick);
  return notes;
}
