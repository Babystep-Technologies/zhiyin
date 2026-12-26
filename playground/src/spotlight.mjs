// Spotlight: while the piece plays, the notes sounding now are marked in the source and in the
// score together. The two sides never need matching to each other: the compiler says which text
// sounds when, Verovio says which printed notes sound when, and both follow the audio clock.
const SVG = "http://www.w3.org/2000/svg";
const EPS = 1e-4; // quarter notes; Verovio rounds its times
const USER_MOVES = ["wheel", "touchmove", "pointerdown", "keydown"];

/** Where the music is after `seconds`, in quarter notes, through every tempo of the piece. */
function quartersAt(tempos, seconds) {
  const { start, seconds: from, quarter } = tempos.findLast((t) => t.seconds <= seconds) ?? tempos[0];
  return start + (seconds - from) / quarter;
}

/** The notes sounding at `now`. A grace note takes its time from the notes beside it. */
function soundingAt(notes, now) {
  const active = notes.filter((n) => n.start <= now && now < n.end);
  const graced = new Set(active.filter((n) => n.grace).map((n) => n.staff));
  return active.filter((n) => n.grace || !graced.has(n.staff));
}

/** The printed notes in time order: { id, start, end, staff, grace }, in quarter notes. */
export function printedNotes(toolkit, timeline) {
  const notes = new Map();
  for (const { qstamp, on = [], off = [] } of toolkit.renderToTimemap()) {
    for (const id of off) if (notes.has(id)) notes.get(id).end = qstamp;
    for (const id of on) {
      const staff = document.getElementById(id)?.closest("g.staff");
      if (!staff) continue;
      const staves = [...staff.parentNode.children].filter((g) => g.classList.contains("staff"));
      const grace = Boolean(toolkit.getElementAttr(id).grace);
      notes.set(id, { id, start: qstamp, end: Infinity, staff: staves.indexOf(staff), grace });
    }
  }
  // Verovio gives grace notes rough times of its own, from the beat on, and starts the note
  // after them late. They take the compiler's times instead, and that note its written one.
  const printed = [...notes.values()];
  const graces = timeline.notes.filter((n) => n.grace);
  for (const staff of new Set(graces.map((n) => n.staff))) {
    const real = graces.filter((n) => n.staff === staff);
    let run = null; // the grace notes just passed: where they began and ended for Verovio
    for (const note of printed.filter((n) => n.staff === staff)) {
      if (note.grace) {
        run = { start: run && !run.passed ? run.start : note.start, end: note.end, passed: false };
        const { start, end } = real.shift() ?? note;
        Object.assign(note, { start, end });
      } else if (run && note.start === run.end) {
        note.start = run.start; // each note of a chord
        run.passed = true;
      }
    }
  }
  return printed;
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
  #printed = null; // the score's notes with their times
  #shown = ""; // what is marked now, so that nothing is redrawn without a change
  #lit = [];
  #running = false;
  #on = true;
  #following = false; // scroll to the music, until the person scrolls or types

  constructor({ source, marks, score, toolkit, player }) {
    this.#source = source;
    this.#marks = marks;
    this.#layer = marks.firstElementChild;
    this.#score = score;
    this.#toolkit = toolkit;
    this.#player = player;
    source.addEventListener("scroll", () => this.#align());
    new ResizeObserver(() => this.#align()).observe(source);
    for (const move of USER_MOVES) {
      window.addEventListener(move, () => (this.#following = false), { passive: true, capture: true });
    }
  }

  /** Whether the notes are marked at all: the person's choice, which can change while it plays. */
  get on() {
    return this.#on;
  }

  set on(on) {
    this.#on = on;
    if (!on) this.#clear();
  }

  /** The text about to be played, and its timeline from the compiler. */
  follow(text, timeline) {
    this.#text = text;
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
    this.#following = true;
    const frame = () => {
      if (!this.#player.playing) {
        this.#running = false;
        this.#clear();
        return;
      }
      this.#show();
      requestAnimationFrame(frame);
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
    this.#printed ??= printedNotes(this.#toolkit, this.#timeline);
    const words = soundingAt(this.#timeline.notes, now);
    const ids = soundingAt(this.#printed, now).map((n) => n.id);
    const key = JSON.stringify([words.map((n) => [n.start, n.from]), ids]);
    if (key === this.#shown) return;
    this.#clear();
    this.#shown = key;
    this.#markSource(words);
    this.#markScore(ids);
  }

  #markSource(words) {
    drawOver(this.#layer, this.#text, words);
    this.#align();
    const first = this.#layer.querySelector("mark");
    if (!first || !this.#following) return;
    const top = first.offsetTop;
    const bottom = top + first.offsetHeight;
    const { scrollTop, clientHeight } = this.#source;
    if (top < scrollTop || bottom > scrollTop + clientHeight) this.#source.scrollTop = top - clientHeight / 3;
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
    if (!this.#following || this.#lit.length === 0) return;
    const line = this.#lit[0].note.closest("g.system") ?? this.#lit[0].note;
    const box = line.getBoundingClientRect();
    const bar = document.querySelector(".alpha")?.offsetHeight ?? 0;
    if (box.top >= bar && box.bottom <= window.innerHeight) return;
    const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
    window.scrollBy({ top: box.top - bar - 24, behavior: still ? "auto" : "smooth" });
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
