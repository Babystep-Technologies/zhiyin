// The player along the bottom (contract 0.11, D9): Play and Pause, back to the start, the bar the
// music is at and a slider over all bars; and the line that shows the same place in the score.
//
// Every place here is in quarter notes from the start, as written. The compiler's tempo list turns it
// into seconds of the performance and back, so a rit. or a fermata moves the line as it is heard.
import { onlyNotes } from "./midi.mjs";
import { printedNotes } from "./spotlight.mjs";

const EPS = 1e-6; // quarter notes
const TICKS = 960; // of the MIDI file, in a quarter note
const LABELS = 12; // at most this many bar numbers over the slider

/** From quarter notes to the seconds of the performance. */
export function secondsAt(tempos, quarters) {
  const t = tempos.findLast((t) => t.start <= quarters + EPS) ?? tempos[0];
  return t.seconds + (quarters - t.start) * t.quarter;
}

/** Where the music is after `seconds`, in quarter notes, through every tempo of the piece. */
export function quartersAt(tempos, seconds) {
  const { start, seconds: from, quarter } = tempos.findLast((t) => t.seconds <= seconds) ?? tempos[0];
  return start + (seconds - from) / quarter;
}

export class Transport {
  #source;
  #score;
  #lines;
  #toolkit;
  #player;
  #follow;
  #clearPicked;
  #ui;
  /** Called whenever the sound starts, stops or loads. */
  onChange = () => {};
  /** Called before each start, with the text, its timeline and the words that will sound. */
  onPlay = () => {};
  running = false;
  #cursor = document.createElement("div");
  #flag = document.createElement("div");

  #text = null; // the text the score on screen was made from
  #timeline = null;
  #midi = null; // its performance
  #bars = []; // where each bar starts
  #end = 0;
  #points = null; // places in the score, in time order: { at, x, line }

  #place = 0; // where Play starts when nothing is selected
  #part = null; // what is selected: { words, from, to, side }
  #held = null; // where Pause stopped
  #moved = false; // another place or part was chosen while the music played
  #dragging = null; // where the slider is held
  #playing = null; // what sounds now: { text, tempos, to }
  #seen = {}; // the word and the line last followed
  #partMidi = null; // { key, midi } of the last part, so that playing it again is quick

  constructor({ source, score, lines, toolkit, player, follow, clearPicked, ui }) {
    this.#source = source;
    this.#score = score;
    this.#lines = lines;
    this.#toolkit = toolkit;
    this.#player = player;
    this.#follow = follow;
    this.#clearPicked = clearPicked;
    this.#ui = ui;
    this.#cursor.className = "play-line";
    this.#flag.className = "play-line start";
    this.#cursor.hidden = this.#flag.hidden = true;

    document.addEventListener("selectionchange", () => this.#readSelection());
    source.addEventListener("select", () => this.#readSelection());
    // A click selects nothing: it says where to start. The browser moves the cursor before `click`.
    source.addEventListener("click", () => setTimeout(() => this.#readClick()));
    source.addEventListener("input", () => {
      if (source.value !== this.#text) this.#forget();
    });
    window.addEventListener("keydown", (e) => {
      if (e.key === "Escape" && this.#part && !document.querySelector("dialog[open]")) this.#dropPart();
    });

    ui.start.addEventListener("click", () => this.#toStart());
    ui.clear.addEventListener("click", () => this.#dropPart());
    ui.slider.addEventListener("input", () => {
      this.#dragging = Math.min(Number(ui.slider.value), this.#end);
      this.show();
    });
    ui.slider.addEventListener("change", () => {
      const to = this.#dragging ?? Number(ui.slider.value);
      this.#dragging = null;
      this.#seek(to);
    });
  }

  /** An edit forgets the place, the part and the pause, whether or not the new text compiles. */
  #forget() {
    this.#place = 0;
    this.#part = null;
    this.#newPlan();
  }

  /** The score on screen was drawn, from this text (or the same one again, at another width). */
  scoreChanged(text, timeline, midi) {
    if (text !== this.#text) {
      this.#place = 0;
      this.#part = null;
      this.#held = null;
      this.#moved = true;
      this.#text = text;
      this.#partMidi = null;
    }
    this.#timeline = timeline;
    this.#midi = midi;
    this.#points = null;
    this.#seen = {};
    const map = this.#toolkit.renderToTimemap({ includeMeasures: true });
    this.#bars = map.filter((m) => m.measureOn).map((m) => m.qstamp);
    this.#end = map.at(-1)?.qstamp ?? 0;
    this.#score.append(this.#flag, this.#cursor);
    this.#drawBars();
    this.show();
  }

  /** There is no score, so nothing to play. */
  clear() {
    this.#text = this.#timeline = this.#midi = null;
    this.#bars = [];
    this.#place = this.#end = 0;
    this.#part = this.#held = null;
    this.#drawBars();
    this.show();
  }

  /** While the text has an error or waits to compile, the score on screen is another text's. */
  #usable() {
    return this.#timeline !== null && this.#source.value === this.#text && this.#score.dataset.state === "current";
  }

  // ---- choosing what to play ----

  /** These notes were picked in the score: a click is a place, a rectangle a part. */
  picked(words, isPlace) {
    if (!this.#usable()) return;
    if (isPlace && words.length > 0) this.#goTo(this.#timeline.notes[words[0]].start);
    else this.#choose(isPlace ? [] : words, "score");
  }

  #readSelection() {
    if (!this.#usable()) return;
    const { selectionStart: from, selectionEnd: to } = this.#source;
    if (from === to) {
      if (this.#part?.side === "source") this.#choose([], "source");
      return;
    }
    const words = [];
    this.#timeline.notes.forEach((n, i) => {
      if (n.from < to && from < n.to) words.push(i);
    });
    this.#choose(words, "source");
  }

  #readClick() {
    const { selectionStart: at, selectionEnd: to } = this.#source;
    if (at !== to || !this.#usable()) return;
    const { notes } = this.#timeline;
    // The word clicked, or else the next one on that line of the text.
    const next = notes.filter((n) => n.to >= at && !this.#text.slice(at, n.from).includes("\n"));
    if (next.length > 0) this.#goTo(next.reduce((a, b) => (b.from < a.from ? b : a)).start);
  }

  #goTo(place) {
    this.#part = null;
    this.#place = place;
    this.#newPlan();
  }

  #choose(words, side) {
    if (words.length === 0 && this.#part === null) return;
    if (words.join() === this.#part?.words.join()) return;
    const notes = words.map((i) => this.#timeline.notes[i]);
    this.#part = words.length === 0 ? null : {
      words,
      side,
      from: Math.min(...notes.map((n) => n.start)),
      to: this.#endOf(words),
    };
    this.#newPlan();
  }

  /** Where the last of these words ends: a tied note sounds to the end of its last word. */
  #endOf(words) {
    const { notes, struck } = this.#timeline;
    const chosen = new Set(words);
    const sounding = struck.filter((n) => n.words.some((w) => chosen.has(w))).flatMap((n) => n.words);
    return Math.max(...[...words, ...sounding].map((w) => notes[w].end));
  }

  /** What plays now goes on; the next Play starts from what was chosen. */
  #newPlan() {
    this.#held = null;
    this.#moved = true;
    this.show();
  }

  #dropPart() {
    if (this.#part?.side === "source") {
      const at = this.#source.selectionStart;
      this.#source.setSelectionRange(at, at);
    }
    this.#part = null;
    this.#clearPicked();
    this.#newPlan();
  }

  #toStart() {
    if (this.#part === null) this.#place = 0;
    this.#held = null;
    if (this.#player.playing) this.play();
    this.show();
    this.#scroll(this.#shown());
  }

  #seek(place) {
    if (this.#part) this.#dropPart();
    // At the very end there is nothing left to hear.
    this.#place = Math.max(0, Math.min(place, this.#end - EPS));
    this.#held = null;
    if (this.#player.playing) this.play();
    this.show();
    this.#scroll(this.#shown());
  }

  // ---- playing ----

  pause() {
    // After an edit, or once another place was chosen, there is no going on from here.
    this.#held = this.#moved ? null : this.#now();
    this.#player.pause();
    this.show();
  }

  /** Plays from where it was paused, the part selected, or the place chosen. */
  async play() {
    // While the text has an error this is the last good score, which the slider moves in too.
    const tempos = this.#timeline.tempos;
    const part = this.#part;
    const from = this.#held ?? part?.from ?? this.#place;
    const resumed = this.#held !== null;
    this.#held = null;
    this.#moved = false;
    this.#seen = {};
    const words = part && new Set(part.words);
    const struck = this.#timeline.struck.filter((n) => !part || n.words.some((w) => words.has(w)));
    const notes = part ? this.#timeline.notes.filter((_, i) => words.has(i)) : this.#timeline.notes;
    this.#playing = { text: this.#text, tempos, notes, from, to: part?.to ?? null };
    this.#follow.begin();
    this.onPlay(this.#text, this.#timeline, notes);
    // A small note or a tie may be struck before the place itself: begin early enough to hear it.
    const early = resumed ? from : struck.reduce((first, n) => {
      const here = part || n.words.every((w) => this.#timeline.notes[w].start >= from - EPS);
      return here ? Math.min(first, n.tick / TICKS) : first;
    }, from);
    await this.#player.play(part ? this.#only(part.words, struck) : this.#midi, () => this.#played(), {
      from: early <= EPS ? 0 : secondsAt(tempos, early),
      to: part ? secondsAt(tempos, part.to) : null,
    });
  }

  #played() {
    if (this.#player.playing) this.run();
    else this.#follow.begin();
    this.onChange();
    this.show();
  }

  /** The performance with only the notes of these words left in it. */
  #only(words, struck) {
    const key = words.join();
    if (this.#partMidi?.key !== key) {
      this.#partMidi = { key, midi: onlyNotes(this.#midi, struck) };
    }
    return this.#partMidi.midi;
  }

  /** Moves with the music until it stops. */
  run() {
    if (this.running) return;
    this.running = true;
    const frame = () => {
      this.running = this.#player.playing;
      // First, so that a fault in one text does not stop the line in the next.
      if (this.running) requestAnimationFrame(frame);
      this.show();
      if (this.running) this.#scroll(this.#shown());
    };
    requestAnimationFrame(frame);
  }

  /** Where the sound is, in quarter notes. */
  #now() {
    const { tempos, from, to } = this.#playing ?? { tempos: this.#timeline.tempos, from: 0, to: null };
    return Math.max(from, Math.min(quartersAt(tempos, Math.max(0, this.#player.position)), to ?? this.#end));
  }

  // ---- showing it ----

  /** The place the player shows: the slider's while it is held, the music's, or the next start. */
  #shown() {
    if (this.#dragging !== null) return this.#dragging;
    if (this.#player.playing && this.#timeline) return this.#now();
    return this.#held ?? this.#part?.from ?? this.#place;
  }

  show() {
    const { button, slider, where, part, clear } = this.#ui;
    const at = this.#shown();
    const moving = this.#player.playing || this.#held !== null || this.#dragging !== null;
    const bar = Math.max(1, this.#bars.filter((b) => b <= at + 1e-4).length);
    const text = this.#bars.length === 0 ? "" : `Bar ${bar} of ${this.#bars.length}`;
    if (where.textContent !== text) where.textContent = text;
    slider.disabled = this.#bars.length === 0;
    if (this.#dragging === null) slider.value = at;
    slider.setAttribute("aria-valuetext", text);
    slider.style.setProperty("--done", `${this.#end ? (at / this.#end) * 100 : 0}%`);
    clear.hidden = part.hidden = this.#part === null;
    if (this.#part) {
      part.style.left = `${(this.#part.from / this.#end) * 100}%`;
      part.style.width = `${((this.#part.to - this.#part.from) / this.#end) * 100}%`;
    }
    const loading = this.#player.loading;
    button.dataset.paused = String(this.#held !== null);
    if (!loading) {
      button.textContent = this.#player.playing ? "❚❚ Pause" : this.#held !== null ? "▶ Resume" : this.#part ? "▶ Play part" : "▶ Play";
      const label = this.#held !== null ? "Go on playing" : this.#part ? "Play the selected part" : at > 0 ? `Play from bar ${bar}` : "Play the score";
      button.setAttribute("aria-label", this.#player.playing ? "Pause" : label);
    }
    const usable = this.#usable() && (!this.#player.playing || (this.#playing?.text ?? this.#text) === this.#text);
    this.#draw(this.#cursor, usable && moving ? at : null);
    this.#draw(this.#flag, usable && !moving && this.#part === null && this.#place > 0 ? this.#place : null);
  }

  #draw(line, at) {
    const spot = at === null ? null : this.#spot(at);
    line.hidden = spot === null;
    if (spot === null) return;
    line.style.transform = `translate(${spot.x}px, ${spot.line.top}px)`;
    line.style.height = `${spot.line.height}px`;
  }

  /** Where a time is in the score: on the way from the note before it to the next. */
  #spot(at) {
    this.#points ??= this.#measure();
    const i = Math.max(0, this.#points.findLastIndex((p) => p.at <= at + EPS));
    const from = this.#points[i];
    if (!from) return null;
    const next = this.#points[i + 1];
    const same = next?.line === from.line;
    const [x, end] = same ? [next.x, next.at] : [from.line.right, next?.at ?? this.#end];
    const done = end > from.at ? Math.min(1, Math.max(0, (at - from.at) / (end - from.at))) : 0;
    return { x: from.x + (x - from.x) * done, line: from.line };
  }

  /** Every time at which a note, a rest or a bar starts, and where that is on the screen. */
  #measure() {
    const corner = this.#score.getBoundingClientRect();
    const left = corner.left - this.#score.scrollLeft;
    const lines = new Map(); // each line of the score: a g.system
    const lineOf = (el) => {
      const system = el.closest("g.system");
      if (system && !lines.has(system)) {
        const staves = [...system.querySelectorAll("g.staff")].map((s) => s.getBoundingClientRect());
        const top = Math.min(...staves.map((b) => b.top)) - corner.top;
        const height = Math.max(...staves.map((b) => b.bottom)) - corner.top - top;
        lines.set(system, { system, top: top - 6, height: height + 12, right: Math.max(...staves.map((b) => b.right)) - left - 3 });
      }
      return lines.get(system);
    };
    const times = []; // { at, ids, bar }: what starts at each time
    const timeOf = (at) => {
      let time = times.find((t) => Math.abs(t.at - at) < EPS);
      if (!time) times.push((time = { at, ids: [], bar: null }));
      return time;
    };
    for (const { qstamp, restsOn = [], measureOn } of this.#toolkit.renderToTimemap({ includeMeasures: true, includeRests: true })) {
      if (restsOn.length > 0) timeOf(qstamp).ids.push(...restsOn);
      if (measureOn) timeOf(qstamp).bar = measureOn;
    }
    // Verovio's own time for a note after small notes is late, and a small note has no place in time.
    for (const n of printedNotes(this.#toolkit, this.#timeline)) if (!n.grace) timeOf(n.start).ids.push(n.id);
    const points = [];
    for (const { at, ids, bar: measureOn } of times.sort((a, b) => a.at - b.at)) {
      // A rest for the whole bar stands in its middle.
      const drawn = ids.map((id) => document.getElementById(id)).filter((el) => el && !el.matches(".mRest"));
      const boxes = drawn.map((el) => (el.querySelector(".notehead") ?? el).getBoundingClientRect());
      const bar = measureOn && document.getElementById(measureOn);
      const el = drawn[0] ?? bar;
      const line = el && lineOf(el);
      if (!line) continue;
      const x = drawn.length > 0 ? Math.min(...boxes.map((b) => b.left + b.width / 2)) : bar.getBoundingClientRect().left + 8;
      points.push({ at, x: x - left, line });
    }
    return points;
  }

  /** The page and the source go along, when the music comes to another line or word. */
  #scroll(at) {
    if (!this.#follow.on || !this.#usable()) {
      this.#seen = {}; // once it is on again, it goes to the music at once
      return;
    }
    if (this.#player.playing && this.#playing && this.#playing.text !== this.#text) return;
    const line = this.#spot(at)?.line.system;
    if (line && line !== this.#seen.line) {
      this.#seen.line = line;
      this.#follow.line(line);
    }
    // Of the words that sound, the first in the text, as Spotlight does.
    const word = (this.#player.playing && this.#playing ? this.#playing.notes : this.#timeline.notes)
      .filter((n) => n.start <= at + EPS && at + EPS < n.end)
      .reduce((a, b) => (a && a.from <= b.from ? a : b), null);
    if (word && word !== this.#seen.word) {
      this.#seen.word = word;
      const { top, bottom } = this.#lines.placeOf(word.from, word.to);
      this.#follow.word(top, bottom);
    }
  }

  #drawBars() {
    const { slider, ticks } = this.#ui;
    slider.max = this.#end;
    const count = this.#bars.length;
    const every = [1, 2, 4, 5, 8, 10, 16, 20, 25, 50, 100, 200, 500].find((n) => count / n <= LABELS) ?? 1000;
    ticks.replaceChildren(
      ...this.#bars.flatMap((at, i) => {
        // 1, then every fifth or tenth bar by its own number.
        if (i !== 0 && (every === 1 ? false : (i + 1) % every !== 0)) return [];
        const label = document.createElement("span");
        label.textContent = i + 1;
        label.style.left = `${(at / this.#end) * 100}%`;
        return [label];
      }),
    );
  }
}
