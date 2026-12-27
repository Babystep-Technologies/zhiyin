// Line numbers for the playground's source box. Each line of the text is laid out again, invisibly,
// over the editor in the same type, with its number beside it. So a line that wraps has one number,
// at its first row, and no editor library is needed.
//
// The numbers are drawn by the style sheet, so they are never part of the text and a screen reader
// does not read them out: the problems below the editor say their line in words.

export class LineNumbers {
  #source;
  #layer;
  #inner;

  /** `layer` is an element holding one empty div; `source` is the textarea. */
  constructor({ source, layer }) {
    this.#source = source;
    this.#layer = layer;
    this.#inner = layer.firstElementChild;
    source.addEventListener("scroll", () => this.#align());
    new ResizeObserver(() => this.#align()).observe(source);
    this.refresh();
  }

  /** Numbers the lines of the textarea's text now. */
  refresh() {
    const lines = this.#source.value.split("\n");
    this.#inner.replaceChildren(
      ...lines.map((line) => {
        const row = document.createElement("div");
        row.textContent = `${line}\n`; // an empty line still has its height
        return row;
      }),
    );
    // Room for two digits, or as many as the last number has.
    this.#source.parentElement.style.setProperty("--digits", Math.max(2, String(lines.length).length));
    this.#align();
  }

  /** Where the text from one place to another stands: its top and bottom, from the top of the text. */
  placeOf(from, to) {
    const before = this.#source.value.slice(0, from).split("\n");
    const text = this.#inner.children[before.length - 1]?.firstChild;
    const top = this.#inner.getBoundingClientRect().top;
    if (!text) return { top: 0, bottom: 0 };
    const range = document.createRange();
    const at = before.at(-1).length;
    range.setStart(text, Math.min(at, text.length));
    range.setEnd(text, Math.min(at + to - from, text.length));
    const box = range.getBoundingClientRect();
    return { top: box.top - top, bottom: box.bottom - top };
  }

  #align() {
    const s = this.#source;
    Object.assign(this.#layer.style, {
      left: `${s.offsetLeft + s.clientLeft}px`,
      top: `${s.offsetTop + s.clientTop}px`,
      width: `${s.clientWidth}px`,
      height: `${s.clientHeight}px`,
    });
    this.#inner.style.transform = `translateY(${-s.scrollTop}px)`;
  }
}
