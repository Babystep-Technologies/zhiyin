// Syntax highlighting for the playground's source box. It is a reader for colours only: it never
// decides what a piece means (the compiler does), so a word it colours wrongly is still compiled
// correctly. It lies over the textarea in the same type, as Spotlight's marks do, so no editor
// library is needed.
//
// `tokens(text)` splits the text into runs that together give back the text exactly, each with a
// class (or null for plain text). `Highlighter` draws them.

const HEADERS = new Set(["title", "key", "time", "tempo", "part", "let", "block", "form", "use", "chord-symbols", "ornaments", "final-rit", "style"]);
const WORDS = new Set([
  "major", "minor", "on", "off", "baroque", "modern",
  "piano", "violin", "cello", "flute", "guitar",
  "acciaccatura", "appoggiatura", "a-tempo", "ped",
  "triplet", "tuplet", "run",
  "upbeat", "ending", "segno", "coda", "to-coda", "fine", "dc", "ds", "dc-al-fine", "dc-al-coda", "ds-al-fine", "ds-al-coda",
  "cresc", "crescendo", "cres", "dim", "diminuendo", "decrescendo", "decresc", "decres",
  "rit", "ritard", "ritardando", "ritenuto", "rall", "rallentando", "accel", "accelerando",
]);
const DYNAMICS = new Set(["ppp", "pp", "p", "mp", "mf", "f", "ff", "fff", "fp", "sfz"]);

// In the order tried at each position; the first that matches there wins.
const RULES = [
  ["comment", /\/\/[^\n]*/y],
  ["string", /"[^"\n]*"?/y],
  // A line's label: `melody:`, `pno.rh:` or, for one of two voices, `pno.lh.1:`.
  ["label", /[a-z][A-Za-z0-9_-]*(?:\.[a-z]+)?(?:\.\d+)?(?=:)/y],
  ["mark", /!(?:tr|mordent|prall|turn)\[[^\]\n|{}]*\]/y], // !turn[Db B=]: its notes belong to the sign
  ["mark", /![a-z]+/y], // !tr, !accent, !sym
  ["mark", /\^\d/y], // a finger
  // A note: letter, sign, octave. A flat `b` is only a sign after a capital letter, so `Bb4` is one
  // note and a name such as `bass` is not.
  ["note", /[A-G](?:##|bb|#|b|=)?\d?(?![A-Za-z0-9_-])/y],
  ["length", /\/\d+\.{0,2}/y],
  ["rest", /[rRq_](?![A-Za-z0-9_-])/y],
  ["free", /(?:free|small|trill-end)(?=\s*\{)/y], // `block 32 free {`, `small { C5/8 D }`, `trill-end { E5 F }`
  ["octave", /8v[ab](?=\s*\{)/y], // `8va { C7/4 }`
  ["clef", /clef[ \t]+(?:treble|bass)(?![A-Za-z0-9_-])/y],
  ["word", /[a-z][A-Za-z0-9_-]*/y],
  ["number", /\d+(?:\/\d+|\.\.\d+)?/y],
  ["star", /\*/y], // the pedal comes up
  ["bar", /:?\|:?/y], // and the repeat signs
  ["brace", /[[\](){}]/y],
  ["tie", /[~'-]/y],
];

function classify(kind, text) {
  if (["star", "free", "octave", "clef"].includes(kind)) return "key";
  if (kind !== "word") return kind;
  if (HEADERS.has(text)) return "key";
  if (WORDS.has(text)) return "key";
  if (DYNAMICS.has(text)) return "mark";
  return null; // a name the person made up: plain
}

/** The runs of `text`: [{ text, cls }] where cls is a class name or null. Joined, they are `text`. */
export function tokens(text) {
  const runs = [];
  let plain = "";
  const flush = () => {
    if (plain) runs.push({ text: plain, cls: null });
    plain = "";
  };
  let i = 0;
  scan: while (i < text.length) {
    for (const [kind, re] of RULES) {
      re.lastIndex = i;
      const m = re.exec(text);
      if (!m) continue;
      const cls = classify(kind, m[0]);
      if (cls === null) plain += m[0];
      else {
        flush();
        runs.push({ text: m[0], cls });
      }
      i += m[0].length;
      continue scan;
    }
    plain += text[i];
    i += 1;
  }
  flush();
  return runs;
}

/** Draws the runs of a textarea's text behind a layer that lies exactly over it. */
export class Highlighter {
  #source;
  #box;
  #layer;
  #inner;

  /** `layer` is an element holding one empty div; `source` is the textarea. */
  constructor({ source, layer }) {
    this.#source = source;
    this.#layer = layer;
    this.#inner = layer.firstElementChild;
    this.#box = source.parentElement;
    source.addEventListener("scroll", () => this.#align());
    new ResizeObserver(() => this.#align()).observe(source);
    this.refresh();
  }

  /** Redraws for the textarea's text now. Plain text stays visible if drawing fails. */
  refresh() {
    try {
      const frag = document.createDocumentFragment();
      for (const run of tokens(this.#source.value)) {
        if (run.cls === null) frag.append(run.text);
        else {
          const span = document.createElement("span");
          span.className = `hl-${run.cls}`;
          span.textContent = run.text;
          frag.append(span);
        }
      }
      frag.append("\n"); // a final empty line still has its height
      this.#inner.replaceChildren(frag);
      this.#box.classList.add("highlighted");
      this.#align();
    } catch {
      this.#box.classList.remove("highlighted");
    }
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
