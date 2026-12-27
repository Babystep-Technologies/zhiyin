// Follow: while the music plays, the page and the source box scroll to where it is. The person's
// own scrolling or typing puts it aside, and the switch shows that; it comes back with the switch, or
// when the music stops or starts again.
const SCROLL_KEYS = ["PageUp", "PageDown", "Home", "End", "ArrowUp", "ArrowDown", " "];
const HEAD_ROOM = 24; // pixels kept above a line of the score that is scrolled to

/** Whether this key scrolls the page: not on the slider, and a space on a button presses it. */
function scrollsPage({ key, target }) {
  if (!SCROLL_KEYS.includes(key) || target.closest?.("input, select, textarea, dialog")) return false;
  return key !== " " || target === document.body;
}

/** The part of the window that nothing covers: below the alpha bar, above the player. */
export function clearView() {
  const top = document.querySelector(".alpha")?.offsetHeight ?? 0;
  const player = document.getElementById("player");
  return { top, bottom: window.innerHeight - (player?.offsetHeight ?? 0) };
}

/** Scrolls the page so that this line of the score stands at the top of what is clear. */
export function scrollToLine(line) {
  const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
  const top = line.getBoundingClientRect().top - clearView().top - HEAD_ROOM;
  window.scrollBy({ top, behavior: still ? "auto" : "smooth" });
}

export class Follow {
  #source;
  #wanted = true; // the person's choice
  #aside = false; // put aside by their own scrolling, until the next Play
  #onChange = () => {};

  constructor({ source, player }) {
    this.#source = source;
    const aside = (e) => {
      if (!player.playing) return; // nothing is followed now, so there is nothing to put aside
      const scrolls = e.type === "keydown" && scrollsPage(e);
      if (e.target.closest?.("#player") && !scrolls) return;
      // A click or a key elsewhere, such as on a note, is no wish to look somewhere else.
      if ((e.type === "pointerdown" || e.type === "keydown") && e.target !== source && !scrolls) return;
      this.#set(true);
    };
    for (const move of ["wheel", "touchmove", "pointerdown", "keydown"]) {
      window.addEventListener(move, aside, { passive: true, capture: true });
    }
  }

  /** Called when it is put aside or taken up again, so that the switch can show it. */
  set onChange(f) {
    this.#onChange = f;
  }

  get on() {
    return this.#wanted && !this.#aside;
  }

  set on(on) {
    this.#wanted = on;
    this.#set(false);
  }

  /** The music starts or stops: the person's choice counts again. */
  begin() {
    this.#set(false);
  }

  #set(aside) {
    if (this.#aside === aside) return;
    this.#aside = aside;
    this.#onChange();
  }

  /** Scrolls the source box to a word, given its top and bottom inside the text. */
  word(top, bottom) {
    if (!this.on) return;
    const { scrollTop, clientHeight } = this.#source;
    if (top < scrollTop || bottom > scrollTop + clientHeight) this.#source.scrollTop = top - clientHeight / 3;
  }

  /** Scrolls the page to a line of the score, unless all of it is in view. */
  line(line) {
    if (!this.on) return;
    const { top, bottom } = clearView();
    const box = line.getBoundingClientRect();
    if (box.top < top || box.bottom > bottom) scrollToLine(line);
  }
}
