// Runs whose printed number is not how long they last (contract 0.12, D2): `run 5/8 { A5 G4 B4 }` prints a 3,
// for 6 in the time of 5. Verovio (6.4.1) can only take the one number for both, so it would play and
// space such a run, and all that follows, too early. It gets the true ratio here, and the printed
// number is put into its drawing.

const CODE = 1000; // no real tuplet is in the time of so many: these say which run a tuplet is
const RUN =
  /<time-modification><actual-notes>(\d+)<\/actual-notes><normal-notes>(\d+)<\/normal-notes>(?:(?!<\/note>)[^])*?<tuplet-actual><tuplet-number>(\d+)<\/tuplet-number><\/tuplet-actual>/g;
const DIGIT = /<g id="(E88\d)-[^"]*">([^]*?)<\/g>/g;

/**
 * Loads a score. The result puts the printed numbers into the drawing, once that is on the page.
 * @returns {(score: Element) => void}
 */
export function loadScore(toolkit, musicxml) {
  const runs = [];
  const coded = musicxml.replace(RUN, (all, actual, normal, shown) => {
    runs.push({ actual, normal, shown });
    return `${all}<tuplet-normal><tuplet-number>${CODE + runs.length - 1}</tuplet-number></tuplet-normal>`;
  });
  toolkit.loadData(coded);
  if (runs.length === 0) return () => {};
  // The digits to print, as Verovio draws them.
  const digits = new Map();
  for (let n = 1; n <= toolkit.getPageCount(); n++) {
    for (const [, name, shape] of toolkit.renderToSVG(n).matchAll(DIGIT)) digits.set(name, shape);
  }
  const shown = new Map(); // by the tuplet's id
  const mei = toolkit.getMEI().replace(/<tuplet\b[^>]*>/g, (tag) => {
    const run = runs[Number(tag.match(/ numbase="(\d+)"/)?.[1]) - CODE];
    if (!run) return tag;
    shown.set(tag.match(/xml:id="([^"]+)"/)[1], run.shown);
    return tag.replace(/ num="\d+"/, ` num="${run.actual}"`).replace(/ numbase="\d+"/, ` numbase="${run.normal}"`);
  });
  toolkit.loadData(mei);
  return (score) => {
    for (const [id, number] of shown) {
      for (const drawn of score.querySelectorAll(`[id="${id}"] .tupletNum`)) printNumber(drawn, number, digits);
    }
  };
}

/** Prints `number` where Verovio drew another one, with the same middle. */
function printNumber(drawn, number, digits) {
  const old = [...drawn.querySelectorAll("use")];
  const place = old[0]?.getAttribute("transform")?.match(/translate\(([-\d.]+), ([-\d.]+)\) scale\(([-\d.]+)/);
  if (!place) return;
  const [x, y, scale] = place.slice(1).map(Number);
  const before = drawn.getBBox();
  const middle = before.x + before.width / 2;
  const glyphs = [...number].map((digit) => {
    const g = document.createElementNS("http://www.w3.org/2000/svg", "g");
    g.dataset.digit = digit;
    g.innerHTML = digits.get(`E88${digit}`) ?? "";
    return g;
  });
  drawn.replaceChildren(...glyphs);
  let at = 0;
  for (const g of glyphs) {
    g.setAttribute("transform", `translate(${x + at}, ${y}) scale(${scale}, ${scale})`);
    const { width } = g.getBBox();
    at += (width + 20) * scale;
  }
  const after = drawn.getBBox();
  drawn.setAttribute("transform", `translate(${middle - after.x - after.width / 2}, 0)`);
}
