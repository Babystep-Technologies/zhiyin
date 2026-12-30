// The Highlight switch: what is selected in the source is highlighted in the score, and the other way round.
// In the source that is an ordinary text selection; in the score, a click on a note or a
// rectangle drawn round several. The compiler's timeline joins the two: it says which words
// make the notes that start at a time in a staff.
import { clearView, scrollToLine } from "./follow.mjs";
import { drawOver, printedNotes, sameVoice } from "./spotlight.mjs";

const SVG = "http://www.w3.org/2000/svg";
const EPS = 1e-4; // quarter notes; Verovio rounds its times
const REACH = 12; // pixels: a click this near a notehead means that note
const DRAG = 4; // pixels: a shorter movement is a click
const SETTLED_MS = 250;

export class Link {
  #source;
  #marks;
  #layer;
  #score;
  #toolkit;
  #text = null; // the text the score on screen was made from
  #timeline = null;
  #printed = null; // the score's notes: { id, word }, `word` an index into the timeline's notes
  #picked = new Set(); // the timeline's notes that are highlighted, by index
  #fromScore = false; // whether they were picked in the score
  #seen = ""; // the source's selection as last looked at
  #lit = [];
  #on = true;
  #settling;
  #pressed = false; // the pointer is down in the source: the selection is still growing

  /** Told what is picked in the score: the notes, by index, and whether by a click on one. */
  onPick = () => {};

  constructor({ source, marks, score, toolkit }) {
    this.#source = source;
    this.#marks = marks;
    this.#layer = marks.firstElementChild;
    this.#score = score;
    this.#toolkit = toolkit;
    source.addEventListener("scroll", () => this.#align());
    new ResizeObserver(() => this.#align()).observe(source);
    document.addEventListener("selectionchange", () => this.#readSelection());
    source.addEventListener("select", () => this.#readSelection());
    source.addEventListener("input", () => {
      if (source.value !== this.#text) this.#pick([], false);
    });
    source.addEventListener("pointerdown", () => {
      this.#pressed = true;
      if (this.#fromScore) this.#pick([], false);
    });
    for (const up of ["pointerup", "pointercancel"]) {
      window.addEventListener(up, () => {
        if (this.#pressed) this.#settle();
        this.#pressed = false;
      });
    }
    window.addEventListener("keydown", (e) => {
      if (e.key === "Escape" && this.#fromScore) {
        this.#pick([], false);
        this.onPick([], false);
      }
    });
    score.addEventListener("pointerdown", (e) => this.#press(e));
  }

  /** Whether the two sides are linked: the person's choice. */
  get on() {
    return this.#on;
  }

  set on(on) {
    this.#on = on;
    this.#score.classList.toggle("linked", on);
    this.#source.parentElement.classList.toggle("linked", on);
    this.#seen = "";
    if (on) this.#readSelection();
    else this.#pick([], false);
  }

  /** The score on screen is now the one of this text, with this timeline from the compiler. */
  follow(text, timeline) {
    const same = text === this.#text;
    this.#text = text;
    this.#timeline = timeline;
    this.#printed = null;
    if (same && this.#fromScore) {
      this.#draw();
      return;
    }
    this.#picked.clear();
    this.#fromScore = false;
    this.#seen = "";
    this.#readSelection();
  }

  /** The score was drawn again: its notes are new elements. */
  scoreChanged() {
    this.#printed = null;
    this.#draw();
  }

  /** Takes the highlight away. */
  clear() {
    this.#pick([], false);
  }

  #usable() {
    return this.#on && this.#current();
  }

  /** While the text has an error or waits to compile, the score on screen is another text's. */
  #current() {
    return this.#timeline !== null && this.#source.value === this.#text && this.#score.dataset.state === "current";
  }

  #readSelection() {
    const { selectionStart: from, selectionEnd: to } = this.#source;
    if (!this.#usable() || this.#seen === `${from} ${to}`) return;
    this.#seen = `${from} ${to}`;
    const words = [];
    this.#timeline.notes.forEach((n, i) => {
      if (n.from < to && from < n.to) words.push(i);
    });
    this.#pick(from === to ? [] : words, false);
    if (this.#picked.size > 0 && !this.#pressed) this.#settle();
  }

  /** Highlights these notes of the timeline, and only these. */
  #pick(words, fromScore) {
    this.#fromScore = fromScore;
    if (words.length === this.#picked.size && words.every((i) => this.#picked.has(i))) return;
    this.#picked = new Set(words);
    clearTimeout(this.#settling);
    this.#draw();
  }

  #draw() {
    for (const { note, ring } of this.#lit) {
      note.classList.remove("picked");
      ring.remove();
    }
    this.#lit = [];
    this.#layer.replaceChildren();
    if (this.#picked.size === 0 || !this.#usable()) return;
    for (const { id, word } of this.#notes()) if (this.#picked.has(word)) this.#ring(id);
    // The source shows its own selection; only what was picked in the score needs marks there.
    if (this.#fromScore) {
      drawOver(this.#layer, this.#text, [...this.#picked].map((i) => this.#timeline.notes[i]));
      this.#align();
    }
  }

  #ring(id) {
    const note = document.getElementById(id);
    if (!note) return;
    note.classList.add("picked");
    const head = (note.querySelector(".notehead") ?? note).getBBox();
    const room = head.height * 0.5;
    const ring = document.createElementNS(SVG, "rect");
    ring.setAttribute("class", "ring");
    ring.setAttribute("x", head.x - room);
    ring.setAttribute("y", head.y - room);
    ring.setAttribute("width", head.width + 2 * room);
    ring.setAttribute("height", head.height + 2 * room);
    ring.setAttribute("rx", head.height * 0.5);
    note.prepend(ring);
    this.#lit.push({ note, ring });
  }

  /** The printed notes with the words that made them, as they are the first time they are played. */
  #notes() {
    const { bars } = this.#timeline;
    const first = () => printedNotes(this.#toolkit, this.#timeline).filter((n) => bars[n.bar].pass === 1);
    this.#printed ??= first().map(({ id, start, staff, voice, grace }) => ({
      id,
      word: this.#timeline.notes.findIndex(
        (n) => sameVoice(n, { staff, voice }) && n.grace === grace && n.start - EPS <= start && start < n.end - EPS,
      ),
    }));
    return this.#printed;
  }

  /** The noteheads' places, measured from the score's own corner. */
  #heads() {
    const corner = this.#score.getBoundingClientRect();
    return this.#notes().flatMap(({ id, word }) => {
      const note = document.getElementById(id);
      if (!note || word < 0) return [];
      const box = (note.querySelector(".notehead") ?? note).getBoundingClientRect();
      const [left, top] = [box.left - corner.left, box.top - corner.top];
      return [{ word, left, top, right: left + box.width, bottom: top + box.height }];
    });
  }

  /** A click on a note, or a rectangle drawn with the mouse. A finger's drag scrolls instead. */
  #press(event) {
    if (!this.#current() || event.button !== 0) return;
    const heads = this.#heads();
    const place = (e) => {
      const corner = this.#score.getBoundingClientRect();
      return { x: e.clientX - corner.left, y: e.clientY - corner.top };
    };
    const from = place(event);
    const timeline = this.#timeline;
    let frame = null;
    let words = []; // in the frame; with Highlight off they are still a part to play
    const move = (e) => {
      if (e.pointerId !== event.pointerId || e.pointerType === "touch") return;
      if (this.#timeline !== timeline) {
        stop(); // the score is another one now: these places are the old one's
        return;
      }
      const to = place(e);
      if (!frame) {
        if (Math.hypot(to.x - from.x, to.y - from.y) < DRAG) return;
        frame = document.createElement("div");
        frame.className = "pick-frame";
        document.body.append(frame);
      }
      const [left, right] = [Math.min(from.x, to.x), Math.max(from.x, to.x)];
      const [top, bottom] = [Math.min(from.y, to.y), Math.max(from.y, to.y)];
      const corner = this.#score.getBoundingClientRect();
      Object.assign(frame.style, {
        left: `${corner.left + left}px`,
        top: `${corner.top + top}px`,
        width: `${right - left}px`,
        height: `${bottom - top}px`,
      });
      const inside = heads.filter((h) => h.left < right && left < h.right && h.top < bottom && top < h.bottom);
      words = [...new Set(inside.map((h) => h.word))];
      this.#pickInScore(words, false);
    };
    const stop = () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", end);
      window.removeEventListener("pointercancel", end);
      frame?.remove();
    };
    const end = (e) => {
      if (e.pointerId !== event.pointerId) return;
      stop();
      if (this.#timeline !== timeline) return;
      if (frame) {
        this.#showSource();
        this.onPick(words, false);
      } else if (e.type === "pointerup") {
        words = this.#at(heads, from, event.target);
        this.#pickInScore(words, true);
        this.onPick(words, true);
      }
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", end);
    window.addEventListener("pointercancel", end);
  }

  /** The note at a point: the nearest head, or else the note whose stem or flag is there. */
  #at(heads, { x, y }, target) {
    let best = null;
    for (const h of heads) {
      const far = Math.hypot(Math.max(h.left - x, 0, x - h.right), Math.max(h.top - y, 0, y - h.bottom));
      if (far <= REACH && (best === null || far < best.far)) best = { far, word: h.word };
    }
    if (best) return [best.word];
    const drawn = target.closest?.("g.note, g.chord");
    const id = drawn?.matches("g.chord") ? drawn.querySelector("g.note")?.id : drawn?.id;
    const word = this.#notes().find((n) => n.id === id)?.word ?? -1;
    return word < 0 ? [] : [word];
  }

  #pickInScore(words, done) {
    if (!this.#usable()) return;
    const picked = [...new Set(words)];
    // The cursor goes to the first word, so that typing goes on there; any selection ends.
    const at = picked.length > 0 ? Math.min(...picked.map((i) => this.#timeline.notes[i].from)) : this.#source.selectionStart;
    this.#source.setSelectionRange(at, at);
    this.#seen = `${at} ${at}`;
    if (!this.#fromScore) this.#picked.clear(); // the source has no marks yet, even for the same notes
    this.#pick(picked, true);
    if (picked.length === 0) this.#draw();
    if (done) this.#showSource();
  }

  /** Scrolls the source to the first marked word, if it is out of view. */
  #showSource() {
    const first = this.#layer.querySelector("mark");
    if (!first) return;
    const { scrollTop, clientHeight } = this.#source;
    if (first.offsetTop < scrollTop || first.offsetTop + first.offsetHeight > scrollTop + clientHeight) {
      this.#source.scrollTop = first.offsetTop - clientHeight / 3;
    }
  }

  /** Once the selection rests, brings the score's first highlighted line into view if none is.
      Only beside the source: on a narrow page that would carry the source away. */
  #settle() {
    clearTimeout(this.#settling);
    this.#settling = setTimeout(() => {
      if (this.#fromScore || this.#lit.length === 0 || !matchMedia("(min-width: 761px)").matches) return;
      const clear = clearView();
      const seen = ({ note }) => {
        const box = note.getBoundingClientRect();
        return box.top >= clear.top && box.bottom <= clear.bottom;
      };
      if (this.#lit.some(seen)) return;
      scrollToLine(this.#lit[0].note.closest("g.system") ?? this.#lit[0].note);
    }, SETTLED_MS);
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
