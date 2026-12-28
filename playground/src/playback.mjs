// Playback (F45, contract 0.5 Revision 1, D18): the whole piece is rendered to sound with the
// SoundFont, then the sound is played as one audio buffer. The MIDI file names each part's
// General MIDI instrument, so every part sounds like its instrument.
import { readMidi } from "./midi.mjs";
import { renderSound, ready, SOUNDFONT_MB } from "./sound.mjs";

const FADE = 0.01; // seconds, where the sound begins in the middle of a note
const RING = 0.2; // seconds a part rings on after its last note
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
  #from = 0; // the second of the piece it begins at
  #sounds = []; // the last two files made into sound, newest first: { midi, sound }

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
    const heard = this.#context.currentTime - (this.#context.outputLatency || 0) - this.#startedAt;
    // Bluetooth headphones sound about 0.2 s late. Until then a piece resumed in the middle waits
    // where it was, instead of going back a little.
    return this.#from > 0 ? this.#from + Math.max(0, heard) : heard;
  }

  /** What the Play button says while it waits. */
  get loadingText() {
    return `Loading sounds (${SOUNDFONT_MB} MB)…`;
  }

  /**
   * Plays a MIDI file, or a stretch of it, replacing anything already playing.
   * @param {Uint8Array} midi
   * @param {() => void} onChange called when loading starts, when playing starts, and when it ends
   * @param {{ from?: number, to?: number | null }} stretch in seconds of the piece
   */
  async play(midi, onChange, { from = 0, to = null } = {}) {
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
      sound = await this.#soundOf(midi);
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
    this.#startedAt = ctx.currentTime + LEAD_IN;
    this.#from = from;
    if (from === 0 && to === null) {
      source.connect(ctx.destination);
    } else {
      // It may begin or end in the middle of a note: a short fade, so that nothing clicks.
      const fade = new GainNode(ctx);
      source.connect(fade).connect(ctx.destination);
      const { gain } = fade;
      const { currentTime } = ctx;
      gain.setValueAtTime(from === 0 ? 1 : 0, currentTime);
      gain.setValueAtTime(from === 0 ? 1 : 0, this.#startedAt);
      gain.linearRampToValueAtTime(1, this.#startedAt + FADE);
      if (to !== null) {
        const ends = this.#startedAt + Math.max(to - from, FADE);
        gain.setValueAtTime(1, ends);
        gain.linearRampToValueAtTime(0, ends + RING);
      }
    }
    if (from === 0) source.start(this.#startedAt);
    else source.start(this.#startedAt, from);
    this.#source = source;
    // Stay on until the file ends, not just until the last note: a rest at the end is heard.
    // The browser cuts the release tail that the WAV file of `zy play` keeps.
    const notes = readMidi(midi);
    const last = to ?? notes.reduce((m, n) => Math.max(m, n.end), notes.end ?? 0);
    this.#timer = setTimeout(() => this.stop(), (LEAD_IN + last - from + (to === null ? 0 : RING)) * 1000 + 50);
    onChange?.();
  }

  /** Makes the sound of a MIDI file without playing it. */
  async render(midi) {
    return renderSound(midi);
  }

  /** The same, kept: going on after a pause, or playing a part again, need not wait. */
  async #soundOf(midi) {
    const known = this.#sounds.find((s) => s.midi === midi);
    const sound = known?.sound ?? (await renderSound(midi));
    this.#sounds = [{ midi, sound }, ...this.#sounds.filter((s) => s.midi !== midi)].slice(0, 2);
    return sound;
  }

  /** Stops the sound where it is; the caller keeps `position` to go on from there. */
  pause() {
    this.stop();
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
