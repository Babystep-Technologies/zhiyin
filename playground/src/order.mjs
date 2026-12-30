// The order played (contract 0.13, D5): the page has each bar once, the sound as often as it is played.
// Verovio only says when things are printed, bar by bar; the compiler says which bars are played when.
// Every time that comes out of here is one of the sound.

/**
 * What is printed in each bar, for each time the bar is played, in the order of the sound.
 * @returns {{ bar: number, id: string, at: number, on: string[], rests: string[], off: string[] }[]}
 *   `bar` is an index into the timeline's `bars`, `id` the printed bar; what starts and ends at `at`
 */
export function playedMap(toolkit, timeline) {
  const map = toolkit.renderToTimemap({ includeMeasures: true, includeRests: true });
  const measures = map.filter((m) => m.measureOn).map(({ measureOn, qstamp }) => ({ id: measureOn, qstamp, times: [] }));
  const byId = new Map(measures.map((m) => [m.id, m]));
  const homes = new Map(); // the bar each thing is printed in: it may end with the next one's start
  const homeOf = (id) => {
    if (!homes.has(id)) homes.set(id, byId.get(document.getElementById(id)?.closest("g.measure")?.id));
    return homes.get(id);
  };
  for (const { qstamp, on = [], off = [], restsOn = [] } of map) {
    for (const [kind, ids] of [["off", off], ["on", on], ["rests", restsOn]]) {
      for (const id of ids) {
        const { times } = homeOf(id) ?? {};
        if (!times) continue;
        if (times.at(-1)?.qstamp !== qstamp) times.push({ qstamp, on: [], rests: [], off: [] });
        times.at(-1)[kind].push(id);
      }
    }
  }
  return timeline.bars.flatMap(({ start, printed }, bar) => {
    const measure = measures[printed];
    if (!measure) return [];
    const { id, qstamp: from, times } = measure;
    const whole = times[0]?.qstamp === from ? times : [{ qstamp: from, on: [], rests: [], off: [] }, ...times];
    return whole.map(({ qstamp, ...what }) => ({ bar, id, at: start + (qstamp - from), ...what }));
  });
}

/** The bar that is played at `at`: an index into the timeline's `bars`. */
export function barAt(bars, at) {
  return Math.max(0, bars.findLastIndex((b) => b.start <= at + 1e-4));
}

/**
 * What to play of a part that is selected, so that each printed bar of it sounds once: from its last bar
 * back, the pass that goes on into the bar after it, or else the first. So a part that leaves a repeated
 * section has its last pass, and one inside it its first.
 * @param {number[]} words the words selected, by index, on whichever pass
 * @returns {{ words: number[], stretches: { from: number, to: number }[] }} the words of those passes, and
 *   the bars they are in, without what is played between them
 */
export function onceEach({ notes, bars }, words) {
  const printed = (i) => bars[notes[i].bar].printed;
  const nths = words.map(printed);
  const pass = new Map();
  let after = null;
  for (let nth = Math.max(...nths); nth >= Math.min(...nths); nth--) {
    const goesOn = after !== null && bars[after - 1]?.printed === nth;
    after = goesOn ? after - 1 : bars.findIndex((b) => b.printed === nth);
    pass.set(nth, after);
  }
  const name = (i) => [printed(i), notes[i].staff, notes[i].voice, notes[i].from].join();
  const chosen = new Set(words.map(name));
  const once = notes.flatMap((n, i) => (pass.get(printed(i)) === n.bar && chosen.has(name(i)) ? [i] : []));
  const stretches = [];
  for (const bar of [...pass.values()].reverse()) {
    const { start, end } = bars[bar];
    if (stretches.at(-1)?.last === bar - 1) Object.assign(stretches.at(-1), { to: end, last: bar });
    else stretches.push({ from: start, to: end, last: bar });
  }
  return { words: once, stretches: stretches.map(({ from, to }) => ({ from, to })) };
}
