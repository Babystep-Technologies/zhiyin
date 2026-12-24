// Playback (F45, contract 0.5 Revision 1, D18): the whole piece is rendered to sound with the
// SoundFont, then the sound is played as one audio buffer. The MIDI file names each part's
// General MIDI instrument, so every part sounds like its instrument.
import { readMidi } from "./midi.mjs";
import { renderSound, ready, SOUNDFONT_MB } from "./sound.mjs";

const LEAD_IN = 0.05; // seconds between pressing Play and the first sound

export class Player {
  #context = null;
  #source = null;
  #timer = 0;
  #onChange = null;
  #token = 0;
  #loading = false;
  #soundsHere = false;
  #busy = false;
  #startedAt = 0; // the audio clock when the sound begins

  /** True while the sounds download (the first Play only). */
  get loading() {
    return this.#loading;
  }

  /** True from pressing Play until the sound starts: a second press must wait. */
  get busy() {
    return this.#busy;
  }

  /** True while the sound is playing. */
  get playing() {
    return this.#source !== null;
  }

  /** Seconds of the piece heard so far, by the audio clock (below 0 just before it begins). */
  get position() {
    if (!this.#source) return 0;
    return this.#context.currentTime - (this.#context.outputLatency || 0) - this.#startedAt;
  }

  /** What the Play button says while it waits. */
  get loadingText() {
    return `Loading sounds (${SOUNDFONT_MB} MB)…`;
  }

  /**
   * Plays a MIDI file from the start, replacing anything already playing.
   * @param {Uint8Array} midi
   * @param {() => void} onChange called when loading starts, when playing starts, and when it ends
   */
  async play(midi, onChange) {
    this.stop();
    this.#onChange = onChange;
    const token = ++this.#token;
    this.#context ??= new AudioContext();
    const ctx = this.#context;
    if (ctx.state === "suspended") await ctx.resume();

    // Only the first Play waits for a download; after that the sound takes a moment to make.
    this.#loading = !this.#soundsHere;
    this.#busy = true;
    onChange?.();
    let sound;
    try {
      sound = await renderSound(midi);
      this.#soundsHere = true;
    } catch (e) {
      this.#loading = false;
      this.#busy = false;
      onChange?.();
      throw e;
    }
    this.#loading = false;
    this.#busy = false;
    if (token !== this.#token) return; // stopped while loading

    const buffer = ctx.createBuffer(2, sound.left.length, sound.rate);
    buffer.copyToChannel(sound.left, 0);
    buffer.copyToChannel(sound.right, 1);
    const source = ctx.createBufferSource();
    source.buffer = buffer;
    source.connect(ctx.destination);
    this.#startedAt = ctx.currentTime + LEAD_IN;
    source.start(this.#startedAt);
    this.#source = source;
    // Stay on until the file ends, not just until the last note: a rest at the end is heard.
    // The browser cuts the release tail that the WAV file of `zy play` keeps.
    const notes = readMidi(midi);
    const last = notes.reduce((m, n) => Math.max(m, n.end), notes.end ?? 0);
    this.#timer = setTimeout(() => this.stop(), (LEAD_IN + last) * 1000 + 50);
    onChange?.();
  }

  /** Makes the sound of a MIDI file without playing it. */
  async render(midi) {
    return renderSound(midi);
  }

  /** Stops the sound at once. */
  stop() {
    clearTimeout(this.#timer);
    this.#token++;
    const source = this.#source;
    this.#source = null;
    if (source) {
      try {
        source.stop();
      } catch {
        // already stopped
      }
      source.disconnect();
    }
    const had = source !== null || this.#loading;
    this.#loading = false;
    this.#busy = false;
    if (had) this.#onChange?.();
  }
}

export { ready };
