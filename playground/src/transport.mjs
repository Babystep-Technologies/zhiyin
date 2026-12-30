// The player along the bottom (contract 0.11, D9): Play and Pause, back to the start, the bar the
// music is at and a slider over all bars; and the line that shows the same place in the score.
//
// Every place here is in quarter notes from the start of the sound, in which a repeated bar comes twice
// (contract 0.13, D12). The compiler's tempo list turns it into seconds of the performance and back, so
// a rit. or a fermata moves the line as it is heard.
import { onlyNotes } from "./midi.mjs";
import { barAt, onceEach, playedMap } from "./order.mjs";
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

/** "Bar 5 of 28", and from the second time on, which time it is. */
function nameOf({ number, pass }, count) {
  const nth = new Intl.PluralRules("en", { type: "ordinal" }).select(pass);
  const time = pass === 1 ? "" : `, ${pass}${{ one: "st", two: "nd", few: "rd" }[nth] ?? "th"} time`;
  return `${number === 0 ? "Upbeat" : `Bar ${number} of ${count}`}${time}`;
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
  #bars = []; // the bars in the order played, from the timeline
  #end = 0;
  #points = null; // places in the score, in time order: { at, x, line, bar, end }

  #place = 0; // where Play starts when nothing is selected
  #part = null; // what is selected: { words, from, to, stretches, side }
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
    this.#bars = timeline.bars;
    this.#end = this.#bars.at(-1)?.end ?? 0;
    // Room for "2nd time", so that the slider does not move when it comes.
    this.#ui.where.classList.toggle("passes", this.#bars.some((b) => b.pass > 1));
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

  #choose(selected, side) {
    if (selected.length === 0 && this.#part === null) return;
    const { words, stretches } = selected.length > 0 ? onceEach(this.#timeline, selected) : { words: [] };
    if (words.join() === this.#part?.words.join()) return;
    this.#part = null;
    if (words.length > 0) {
      const { notes } = this.#timeline;
      // From the first word to the end of the last, and in between by whole bars.
      const last = stretches.at(-1);
      stretches[0].from = Math.min(...words.map((i) => notes[i].start));
      last.to = this.#endOf(words.filter((i) => this.#bars[notes[i].bar].start >= last.from - EPS || stretches.length === 1));
      this.#part = { words, side, stretches, from: stretches[0].from, to: last.to };
    }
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
    // What is played between two bars of the part that stand beside each other on the page.
    const skips = part ? part.stretches.slice(1).map((s, i) => ({ at: part.stretches[i].to, to: s.from })) : [];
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
      skips: skips.filter((s) => s.at > from).map(({ at, to }) => ({ at: secondsAt(tempos, at), to: secondsAt(tempos, to) })),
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
    const bar = this.#bars[barAt(this.#bars, at)];
    const text = bar ? nameOf(bar, Math.max(...this.#bars.map((b) => b.number))) : "";
    if (where.textContent !== text) where.textContent = text;
    slider.disabled = this.#bars.length === 0;
    if (this.#dragging === null) slider.value = at;
    slider.setAttribute("aria-valuetext", text);
    slider.style.setProperty("--done", `${this.#end ? (at / this.#end) * 100 : 0}%`);
    clear.hidden = part.hidden = this.#part === null;
    if (this.#part) {
      part.style.left = `${(this.#part.from / this.#end) * 100}%`;
      part.style.width = `${((this.#part.to - this.#part.from) / this.#end) * 100}%`;
      part.style.maskImage = this.#gaps();
    }
    const loading = this.#player.loading;
    button.dataset.paused = String(this.#held !== null);
    if (!loading) {
      button.textContent = this.#player.playing ? "❚❚ Pause" : this.#held !== null ? "▶ Resume" : this.#part ? "▶ Play part" : "▶ Play";
      const label = this.#held !== null ? "Go on playing" : this.#part ? "Play the selected part" : at > 0 && bar ? `Play from ${text[0].toLowerCase()}${text.slice(1).replace(/ of \d+/, "")}` : "Play the score";
      button.setAttribute("aria-label", this.#player.playing ? "Pause" : label);
    }
    const usable = this.#usable() && (!this.#player.playing || (this.#playing?.text ?? this.#text) === this.#text);
    this.#draw(this.#cursor, usable && moving ? at : null);
    this.#draw(this.#flag, usable && !moving && this.#part === null && this.#place > 0 ? this.#place : null);
  }

  /** The part on the slider has a gap where what is played there is passed over. */
  #gaps() {
    const { stretches, from, to } = this.#part;
    if (stretches.length === 1) return "none";
    const place = (at) => `${((at - from) / (to - from)) * 100}%`;
    const stops = stretches.flatMap((s, i) => [
      `#000 ${place(s.from)} ${place(s.to)}`,
      ...(stretches[i + 1] ? [`transparent ${place(s.to)} ${place(stretches[i + 1].from)}`] : []),
    ]);
    return `linear-gradient(to right, ${stops.join(", ")})`;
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
    // Where the music goes on somewhere else on the page, the line goes to the end of this bar first.
    const goesOn = next?.line === from.line && this.#bars[next.bar].printed - this.#bars[from.bar].printed === next.bar - from.bar;
    const [x, end] = goesOn ? [next.x, next.at] : [from.end, next?.at ?? this.#end];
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
    // Verovio's own time for a note after small notes is late, and a small note has no place in time.
    const inBars = (all) => {
      const bars = this.#bars.map(() => []);
      for (const one of all) bars[one.bar].push(one);
      return bars;
    };
    const notes = inBars(printedNotes(this.#toolkit, this.#timeline).filter((n) => !n.grace));
    const points = [];
    for (const [bar, map] of inBars(playedMap(this.#toolkit, this.#timeline)).entries()) {
      if (map.length === 0) continue;
      const measure = document.getElementById(map[0].id);
      if (!measure) continue;
      const box = measure.getBoundingClientRect();
      const end = Math.max(...[...measure.querySelectorAll("g.staff")].map((s) => s.getBoundingClientRect().right)) - left - 3;
      const times = [{ at: map[0].at, ids: [] }]; // what starts at each time, and the bar itself
      const timeOf = (at) => {
        let time = times.find((t) => Math.abs(t.at - at) < EPS);
        if (!time) times.push((time = { at, ids: [] }));
        return time;
      };
      for (const { at, rests } of map) if (rests.length > 0) timeOf(at).ids.push(...rests);
      for (const n of notes[bar]) timeOf(n.start).ids.push(n.id);
      for (const { at, ids } of times.sort((a, b) => a.at - b.at)) {
        // A rest for the whole bar stands in its middle.
        const drawn = ids.map((id) => document.getElementById(id)).filter((el) => el && !el.matches(".mRest"));
        const boxes = drawn.map((el) => (el.querySelector(".notehead") ?? el).getBoundingClientRect());
        const line = lineOf(measure);
        if (!line) continue;
        const x = drawn.length > 0 ? Math.min(...boxes.map((b) => b.left + b.width / 2)) : box.left + 8;
        points.push({ at, x: x - left, line, bar, end });
      }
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
    const every = [1, 2, 4, 5, 8, 10, 16, 20, 25, 50, 100, 200, 500].find((n) => this.#bars.length / n <= LABELS) ?? 1000;
    // Where the music starts and where it goes back, then every fifth or tenth bar by its own number.
    const goesBack = (i) => i === 0 || this.#bars[i].printed <= this.#bars[i - 1].printed;
    const starts = this.#bars.flatMap((_, i) => (goesBack(i) ? [i] : []));
    const labelled = this.#bars.filter(({ number, printed }, i) => {
      if (number === 0 || (i > 0 && this.#bars[i - 1].number === number && this.#bars[i - 1].printed < printed)) return false;
      if (goesBack(i) || this.#bars[i - 1].number === 0) return true;
      return number % every === 0 && !starts.some((s) => i < s ? s - i < every / 2 : i - s < every / 2);
    });
    ticks.replaceChildren(
      ...labelled.map(({ number, start }) => {
        const label = document.createElement("span");
        label.textContent = number;
        label.style.left = `${(start / this.#end) * 100}%`;
        return label;
      }),
    );
  }
}
