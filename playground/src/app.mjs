// The Zhiyin playground (F13): editor, live score, error panel.
//
// Compiles 150 ms after the last keystroke with the same compile() as `zy build`
// (zy-wasm), and draws the MusicXML with Verovio. While the text has errors, the
// last good score stays on screen, dimmed, and the problems panel lists every
// diagnostic with its code, position, message and help.
import { load } from "./zhiyin.mjs";
import createVerovioModule from "./verovio/verovio-module.mjs";
import { VerovioToolkit } from "./verovio/verovio.mjs";
import { Player } from "./playback.mjs";

const DEBOUNCE_MS = 150;
const SCALE = 40;

const source = document.getElementById("source");
const score = document.getElementById("score");
const scoreNote = document.getElementById("score-note");
const panel = document.getElementById("diagnostics");
const playButton = document.getElementById("play");

const [zy, verovioModule] = await Promise.all([
  load(new URL("./zy_wasm.wasm", import.meta.url)),
  createVerovioModule(),
]);
const toolkit = new VerovioToolkit(verovioModule);

let lastGood = null; // the MusicXML of the last score that compiled
let lastGoodMidi = null; // and its MIDI file, which Play sounds
const player = new Player();

function showPlayState() {
  playButton.disabled = lastGoodMidi === null && !player.playing;
  playButton.textContent = player.playing ? "■ Stop" : "▶ Play";
  playButton.setAttribute("aria-label", player.playing ? "Stop playback" : "Play the score");
}

playButton.addEventListener("click", async () => {
  if (player.playing) {
    player.stop();
  } else if (lastGoodMidi !== null) {
    await player.play(lastGoodMidi, showPlayState);
  }
  showPlayState();
});

function render(musicxml) {
  const width = Math.max(score.clientWidth, 300);
  toolkit.setOptions({
    scale: SCALE,
    pageWidth: Math.round((width * 100) / SCALE),
    adjustPageHeight: true,
    breaks: "auto",
    footer: "none",
    svgViewBox: true,
  });
  toolkit.loadData(musicxml);
  const pages = [];
  for (let n = 1; n <= toolkit.getPageCount(); n++) pages.push(toolkit.renderToSVG(n));
  score.innerHTML = pages.join("");
}

function showEmpty(text) {
  score.innerHTML = "";
  const p = document.createElement("p");
  p.className = "empty";
  p.textContent = text;
  score.append(p);
}

function showDiagnostics(diagnostics) {
  panel.replaceChildren(
    ...diagnostics.map((d) => {
      const li = document.createElement("li");
      li.dataset.code = d.code;
      li.dataset.severity = d.severity;
      li.dataset.line = d.line;
      li.dataset.column = d.column;
      li.title = "Go to this position";
      const head = document.createElement("div");
      const code = document.createElement("span");
      code.className = "code";
      code.textContent = d.code;
      const where = document.createElement("span");
      where.className = "where";
      where.textContent = `line ${d.line}, column ${d.column}`;
      head.append(code, where, document.createTextNode(` ${d.message}`));
      li.append(head);
      if (d.help) {
        const help = document.createElement("div");
        help.className = "help";
        help.textContent = d.help;
        li.append(help);
      }
      li.addEventListener("click", () => goTo(d.line, d.column));
      return li;
    }),
  );
}

// Moves the cursor to a diagnostic's line and column (both start at 1).
function goTo(line, column) {
  const lines = source.value.split("\n");
  let at = 0;
  for (let i = 0; i < line - 1 && i < lines.length; i++) at += lines[i].length + 1;
  at += Math.max(0, column - 1);
  source.focus();
  source.setSelectionRange(at, at);
}

function update() {
  const out = zy.compile(source.value);
  showDiagnostics(out.diagnostics);
  if (out.musicxml !== null) {
    lastGood = out.musicxml;
    lastGoodMidi = out.midi;
    render(out.musicxml);
    score.dataset.state = "current";
    scoreNote.textContent = "";
  } else if (out.diagnostics.some((d) => d.severity === "error")) {
    // Keep the last good score on screen while the text is broken.
    score.dataset.state = lastGood === null ? "empty" : "stale";
    scoreNote.textContent = lastGood === null ? "" : "(last good score; fix the problems to update it)";
    if (lastGood === null) showEmpty("The score appears here once the text compiles.");
  } else {
    // No music yet (an empty file, or header lines only).
    lastGood = null;
    lastGoodMidi = null;
    score.dataset.state = "empty";
    scoreNote.textContent = "";
    showEmpty("Type a melody, such as  melody: C4/4 D E F");
  }
  showPlayState();
}

let timer;
source.addEventListener("input", () => {
  clearTimeout(timer);
  timer = setTimeout(update, DEBOUNCE_MS);
});

let resizeTimer;
window.addEventListener("resize", () => {
  clearTimeout(resizeTimer);
  resizeTimer = setTimeout(() => {
    if (lastGood !== null) {
      render(lastGood);
      // Re-rendering the same score keeps its state: stale stays stale.
    }
  }, DEBOUNCE_MS);
});

// For the browser tests and for curious users in the console.
window.zhiyinPlayground = { toolkit, compile: zy.compile, player };

update();
document.body.dataset.ready = "true";
