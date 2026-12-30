// Spotlight: while the piece plays, the notes sounding now are marked in the source and in the
// score together. The two sides never need matching to each other: the compiler says which text
// sounds when, Verovio says which printed notes sound when, and both follow the audio clock.
import { playedMap } from "./order.mjs";
import { quartersAt } from "./transport.mjs";

const SVG = "http://www.w3.org/2000/svg";
const EPS = 1e-4; // quarter notes; Verovio rounds its times

/** Whether two notes, of the text or the score, are in one voice of one staff. */
export const sameVoice = (a, b) => a.staff === b.staff && a.voice === b.voice;

/** The notes sounding at `now`. A grace note takes its time from the notes beside it in its voice. */
function soundingAt(notes, now) {
  const active = notes.filter((n) => n.start <= now && now < n.end);
  const graces = active.filter((n) => n.grace);
  return active.filter((n) => n.grace || !graces.some((g) => sameVoice(g, n)));
}

/** The printed notes in the order played, { id, start, end, staff, voice, grace, bar }, in quarter notes.
 * A note in a repeated bar is there each time that is played; `bar` is an index into the timeline's bars. */
export function printedNotes(toolkit, timeline) {
  const known = new Map(); // what a note is on every pass
  const about = (id) => {
    if (!known.has(id)) {
      const staff = document.getElementById(id).closest("g.staff");
      const staves = [...staff.parentNode.children].filter((g) => g.classList.contains("staff"));
      const grace = Boolean(toolkit.getElementAttr(id).grace);
      const layer = document.getElementById(id).closest("g.layer");
      known.set(id, { id, staff: staves.indexOf(staff), layer, grace });
    }
    return known.get(id);
  };
  const notes = new Map(); // by the bar played and the id
  for (const { bar, at, on, off } of playedMap(toolkit, timeline)) {
    for (const id of off) if (notes.has(`${bar} ${id}`)) notes.get(`${bar} ${id}`).end = at;
    for (const id of on) notes.set(`${bar} ${id}`, { ...about(id), start: at, end: Infinity, bar });
  }
  const voices = new Map();
  for (const note of notes.values()) {
    if (!voices.has(note.layer)) voices.set(note.layer, voiceOf(note, [...notes.values()], timeline));
    note.voice = voices.get(note.layer);
  }
  // Verovio gives grace notes rough times of its own, on the beat or a little before it, and may
  // start the note after them late. Both take the compiler's times instead.
  const printed = [...notes.values()];
  const graces = timeline.notes.filter((n) => n.grace);
  for (const one of graces.filter((n, i) => graces.findIndex((g) => sameVoice(g, n)) === i)) {
    const words = timeline.notes.filter((n) => sameVoice(n, one));
    let at = -1; // the last grace note's word
    let end = null; // when Verovio ends the grace notes just passed
    for (const note of printed.filter((n) => sameVoice(n, one))) {
      if (note.grace) {
        end = note.end;
        at = words.findIndex((n, i) => i > at && n.grace);
        if (at < 0) break;
        note.start = words[at].start;
        note.end = words[at].end;
      } else if (note.start === end) {
        note.start = words[at + 1]?.start ?? note.start; // each note of a chord
      }
    }
  }
  soundOn(printed, timeline);
  return printed;
}

/** In a free bar the last note of a voice may sound for longer than it is printed, until the barline
 * (contract 0.12, D6): it stays lit as long as its word, when no printed note comes before that. */
function soundOn(printed, timeline) {
  for (const one of printed.filter((n, i) => printed.findIndex((p) => sameVoice(p, n)) === i)) {
    const inVoice = (n) => sameVoice(n, one) && !n.grace;
    const words = timeline.notes.filter(inVoice);
    const notes = printed.filter(inVoice);
    let at = 0;
    for (const [i, note] of notes.entries()) {
      while (at < words.length && words[at].end <= note.start + EPS) at += 1;
      const word = words[at];
      if (!word || word.start > note.start + EPS || word.end <= note.end + EPS) continue;
      const next = notes.slice(i).find((n) => n.start > note.start + EPS);
      if (!next || next.start >= word.end - EPS) note.end = word.end;
    }
  }
}

/** Which voice a layer of a bar is: by its place, or where a voice is not printed in the bar, by what
 * the text has there. */
function voiceOf({ layer, staff }, notes, timeline) {
  const layers = [...layer.parentNode.children].filter((g) => g.classList.contains("layer"));
  if (layers.length > 1) return layers.indexOf(layer);
  const note = notes.find((n) => n.layer === layer && !n.grace);
  const there = (n) => n.staff === staff && !n.grace && n.start - EPS <= note.start && note.start < n.end - EPS;
  return (note && timeline.notes.find(there)?.voice) ?? 0;
}

/** Fills `layer`, which lies over the editor, with the text and a <mark> round each word. */
export function drawOver(layer, text, words) {
  const parts = [];
  let at = 0;
  for (const { from, to } of [...words].sort((a, b) => a.from - b.from)) {
    if (from < at) continue; // the same words, played by two staves
    const mark = document.createElement("mark");
    mark.textContent = text.slice(from, to);
    parts.push(text.slice(at, from), mark);
    at = to;
  }
  layer.replaceChildren(...parts, text.slice(at));
}

export class Spotlight {
  #source;
  #marks;
  #layer;
  #score;
  #toolkit;
  #player;
  #text = null; // the text being played
  #timeline = null;
  #sounding = []; // the words that are played: all, or those of a selected part
  #printed = null; // the score's notes with their times
  #shown = ""; // what is marked now, so that nothing is redrawn without a change
  #lit = [];
  #running = false;
  #on = true;
  #follow;

  constructor({ source, marks, score, toolkit, player, follow }) {
    this.#source = source;
    this.#marks = marks;
    this.#layer = marks.firstElementChild;
    this.#score = score;
    this.#toolkit = toolkit;
    this.#player = player;
    this.#follow = follow;
    source.addEventListener("scroll", () => this.#align());
    new ResizeObserver(() => this.#align()).observe(source);
  }

  /** Whether the notes are marked at all: the person's choice, which can change while it plays. */
  get on() {
    return this.#on;
  }

  set on(on) {
    this.#on = on;
    if (!on) this.#clear();
  }

  /** The text about to be played, its timeline from the compiler, and the words of it that sound. */
  follow(text, timeline, sounding = timeline.notes) {
    this.#text = text;
    this.#sounding = sounding;
    this.#timeline = timeline;
    this.#printed = null;
  }

  /** The score was drawn again: its notes are new elements. */
  scoreChanged() {
    this.#printed = null;
    this.#clear(); // the marks in the source go too: the text may be another tune's
  }

  /** Follows the player until it stops. */
  start() {
    if (this.#running) return;
    this.#running = true;
    const frame = () => {
      if (!this.#player.playing) {
        this.#running = false;
        this.#clear();
        return;
      }
      // First, so that a fault in one text does not end the marks of the next.
      requestAnimationFrame(frame);
      this.#show();
    };
    requestAnimationFrame(frame);
  }

  #show() {
    // After an edit, the sound is still the old text's, so there is nothing true to mark.
    if (!this.#on || !this.#timeline || this.#source.value !== this.#text || this.#score.dataset.state !== "current") {
      this.#clear();
      return;
    }
    const now = quartersAt(this.#timeline.tempos, this.#player.position) + EPS;
    this.#printed ??= this.#printedNotes();
    const words = soundingAt(this.#sounding, now);
    const ids = soundingAt(this.#printed, now).map((n) => n.id);
    const key = JSON.stringify([words.map((n) => [n.start, n.from]), ids]);
    if (key === this.#shown) return;
    this.#clear();
    this.#shown = key;
    this.#markSource(words);
    this.#markScore(ids);
  }

  #printedNotes() {
    const printed = printedNotes(this.#toolkit, this.#timeline);
    if (this.#sounding === this.#timeline.notes) return printed;
    const within = (n) => (w) => sameVoice(w, n) && w.start <= n.start + EPS && n.start + EPS < w.end;
    return printed.filter((n) => this.#sounding.some(within(n)));
  }

  #markSource(words) {
    drawOver(this.#layer, this.#text, words);
    this.#align();
    const first = this.#layer.querySelector("mark");
    if (first) this.#follow.word(first.offsetTop, first.offsetTop + first.offsetHeight);
  }

  #markScore(ids) {
    for (const id of ids) {
      const note = document.getElementById(id);
      if (!note) continue;
      note.classList.add("sounding");
      const head = (note.querySelector(".notehead") ?? note).getBBox();
      const room = head.height * 0.75;
      const halo = document.createElementNS(SVG, "rect");
      halo.setAttribute("class", "halo");
      halo.setAttribute("x", head.x - room);
      halo.setAttribute("y", head.y - room);
      halo.setAttribute("width", head.width + 2 * room);
      halo.setAttribute("height", head.height + 2 * room);
      halo.setAttribute("rx", head.height * 1.3);
      note.prepend(halo);
      this.#lit.push({ note, halo });
    }
  }

  #clear() {
    if (this.#shown === "") return;
    this.#shown = "";
    this.#layer.replaceChildren();
    for (const { note, halo } of this.#lit) {
      note.classList.remove("sounding");
      halo.remove();
    }
    this.#lit = [];
  }

  /** Lays the marks exactly over the editor's text, whatever its size and scroll. */
  #align() {
    const s = this.#source;
    Object.assign(this.#marks.style, {
      left: `${s.offsetLeft + s.clientLeft}px`,
      top: `${s.offsetTop + s.clientTop}px`,
      width: `${s.clientWidth}px`,
      height: `${s.clientHeight}px`,
    });
    this.#layer.style.transform = `translateY(${-s.scrollTop}px)`;
  }
}
