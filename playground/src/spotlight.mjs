// Spotlight: while the piece plays, the notes sounding now are marked in the source and in the
// score together. The two sides never need matching to each other: the compiler says which text
// sounds when, Verovio says which printed notes sound when, and both follow the audio clock.
const SVG = "http://www.w3.org/2000/svg";
const EPS = 1e-4; // quarter notes; Verovio rounds its times
const USER_MOVES = ["wheel", "touchmove", "pointerdown", "keydown"];

export class Spotlight {
  #source;
  #marks;
  #layer;
  #score;
  #toolkit;
  #player;
  #text = null; // the text being played
  #timeline = null;
  #printed = null; // the score's changes: [{ at, ids }], the notes sounding from `at` on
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
  }

  /** The score was drawn again: its notes are new elements. */
  scoreChanged() {
    this.#printed = null;
    this.#shown = "";
    this.#lit = [];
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
    const now = this.#player.position / this.#timeline.quarter + EPS;
    const words = this.#timeline.notes.filter((n) => n.start <= now && now < n.end);
    this.#printed ??= this.#readScore();
    const ids = this.#printed.findLast((change) => change.at <= now)?.ids ?? [];
    const key = JSON.stringify([words.map((n) => [n.start, n.from]), ids]);
    if (key === this.#shown) return;
    this.#clear();
    this.#shown = key;
    this.#markSource(words);
    this.#markScore(ids);
  }

  /** The printed notes that sound, as a list of changes in time order. */
  #readScore() {
    const sounding = new Set();
    return this.#toolkit.renderToTimemap().map((entry) => {
      for (const id of entry.off ?? []) sounding.delete(id);
      for (const id of entry.on ?? []) sounding.add(id);
      return { at: entry.qstamp, ids: [...sounding] };
    });
  }

  #markSource(words) {
    const text = this.#text;
    const parts = [];
    let at = 0;
    for (const { from, to } of [...words].sort((a, b) => a.from - b.from)) {
      if (from < at) continue; // the same words, played by two staves
      const mark = document.createElement("mark");
      mark.textContent = text.slice(from, to);
      parts.push(text.slice(at, from), mark);
      at = to;
    }
    this.#layer.replaceChildren(...parts, text.slice(at));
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
