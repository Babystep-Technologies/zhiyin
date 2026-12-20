// Simple playback (F14, decision D7): a plain Web Audio tone for every part.
// Each part's own instrument sound arrives with SoundFont playback in 0.5; the
// MIDI file already names each part's General MIDI instrument.
import { readMidi } from "./midi.mjs";

const LEAD_IN = 0.05; // seconds between pressing Play and the first note
const FADE = 0.01; // seconds of fade in and out, so notes do not click
const LEVEL = 0.18; // per-note gain; leaves headroom when parts overlap

const frequency = (key) => 440 * 2 ** ((key - 69) / 12);

export class Player {
  #context = null;
  #voices = [];
  #timer = 0;

  /** True while notes are scheduled or sounding. */
  get playing() {
    return this.#voices.length > 0;
  }

  /**
   * Plays a MIDI file from the start, replacing anything already playing.
   * @param {Uint8Array} midi
   * @param {() => void} onEnd called when the file has ended, or on stop
   */
  async play(midi, onEnd) {
    this.stop();
    this.#context ??= new AudioContext();
    const ctx = this.#context;
    if (ctx.state === "suspended") await ctx.resume();

    const notes = readMidi(midi);
    const t0 = ctx.currentTime + LEAD_IN;
    for (const note of notes) {
      const start = t0 + note.start;
      const end = t0 + note.end;
      const osc = ctx.createOscillator();
      osc.type = "triangle";
      osc.frequency.value = frequency(note.key);
      const gain = ctx.createGain();
      const peak = LEVEL * (note.velocity / 127);
      gain.gain.setValueAtTime(0, start);
      gain.gain.linearRampToValueAtTime(peak, start + FADE);
      gain.gain.setValueAtTime(peak, Math.max(start + FADE, end - FADE));
      gain.gain.linearRampToValueAtTime(0, end);
      osc.connect(gain).connect(ctx.destination);
      osc.start(start);
      osc.stop(end);
      this.#voices.push(osc);
    }
    // Stay on until the file ends, not just until the last note: a rest at the end is heard.
    const last = notes.reduce((m, n) => Math.max(m, n.end), notes.end ?? 0);
    this.#onEnd = onEnd;
    this.#timer = setTimeout(() => this.stop(), (LEAD_IN + last) * 1000 + 50);
  }

  #onEnd = null;

  /** Stops every note at once. */
  stop() {
    clearTimeout(this.#timer);
    for (const osc of this.#voices) {
      try {
        osc.stop();
      } catch {
        // already stopped
      }
      osc.disconnect();
    }
    this.#voices = [];
    const onEnd = this.#onEnd;
    this.#onEnd = null;
    onEnd?.();
  }
}
