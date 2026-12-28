// The small signs at mordents and pralls, `!mordent[F#]` (contract 0.12, D11). They are in the MusicXML, and
// Verovio can draw them, but its MusicXML reader (6.4.1) keeps them only for trills and turns. So they are
// given to it after it has read the score. `zy render` does the same (crates/zy-cli/src/mordents.rs).

const SIGNS = { sharp: "s", flat: "f", natural: "n", "double-sharp": "x", "flat-flat": "ff" };

/** Adds to the score `toolkit` has loaded the signs at its mordents that it left out. */
export function signMordents(toolkit, musicxml) {
  if (!/mordent [^>]*><accidental-mark/.test(musicxml)) return;
  // In Verovio's order: bar by bar, and in a bar part by part.
  const bars = [];
  const score = new DOMParser().parseFromString(musicxml, "application/xml");
  for (const part of score.querySelectorAll("part")) {
    [...part.querySelectorAll("measure")].forEach((bar, n) => (bars[n] ??= []).push(...bar.querySelectorAll("mordent, inverted-mordent")));
  }
  const mordents = bars.flat();
  const ids = [...toolkit.getMEI().matchAll(/<mordent\b[^>]*?xml:id="([^"]+)"/g)].map((m) => m[1]);
  if (ids.length !== mordents.length) return; // not the order we know: a missing sign is better than a wrong one
  mordents.forEach((mordent, i) => {
    const small = mordent.parentElement.querySelector("accidental-mark");
    if (!small) return;
    const attribute = small.getAttribute("placement") === "above" ? "accidupper" : "accidlower";
    toolkit.edit({ action: "set", param: { elementId: ids[i], attribute, value: SIGNS[small.textContent] } });
  });
  toolkit.redoLayout();
}
