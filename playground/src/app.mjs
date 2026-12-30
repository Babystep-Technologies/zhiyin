// The zhiyin playground (F13): editor, live score, error panel.
//
// Compiles 150 ms after the last keystroke with the same compile() as `zy build`
// (zy-wasm), and draws the MusicXML with Verovio. While the text has errors, the
// last good score stays on screen, dimmed, and the problems panel lists every
// diagnostic with its code, position, message and help.
import { load } from "./zhiyin.mjs";
import createVerovioModule from "./verovio/verovio-module.mjs";
import { VerovioToolkit } from "./verovio/verovio.mjs";
import { signMordents } from "./mordents.mjs";
import { Player } from "./playback.mjs";
import { Highlighter } from "./highlight.mjs";
import { LineNumbers } from "./lines.mjs";
import { Link } from "./link.mjs";
import { indentWithTab } from "./tab.mjs";
import { Follow } from "./follow.mjs";
import { loadScore } from "./runs.mjs";
import { Spotlight } from "./spotlight.mjs";
import { Transport } from "./transport.mjs";
import { decodeSource, shareLink } from "./share.mjs";
import { WHATS_NEW } from "./whatsnew.mjs";
import { TUNES } from "./tunes.mjs";

const DEBOUNCE_MS = 150;
const SCALE = 40;

const source = document.getElementById("source");
const score = document.getElementById("score");
const scoreNote = document.getElementById("score-note");
const panel = document.getElementById("diagnostics");
const playButton = document.getElementById("play");
const shareButton = document.getElementById("share");
const shareStatus = document.getElementById("share-status");
const whatsNew = document.getElementById("whats-new");

const [zy, verovioModule] = await Promise.all([
  load(new URL("./zy_wasm.wasm", import.meta.url)),
  createVerovioModule(),
]);
const toolkit = new VerovioToolkit(verovioModule);

let timer; // the compile waiting for a pause in typing
let lastGood = null; // the MusicXML of the last score that compiled
let lastGoodMidi = null; // and its performance, a MIDI file, which Play sounds
let lastGoodText = null; // and the text and timeline they came from
let lastTimeline = null;
const player = new Player();
const lineNumbers = new LineNumbers({ source, layer: document.getElementById("source-lines") });
const highlighter = new Highlighter({ source, layer: document.getElementById("source-highlight") });
const follow = new Follow({ source, player });
const spotlight = new Spotlight({ source, marks: document.getElementById("source-marks"), score, toolkit, player, follow });

indentWithTab(source);
const link = new Link({ source, marks: document.getElementById("source-links"), score, toolkit });
const transport = new Transport({
  source,
  score,
  lines: lineNumbers,
  toolkit,
  player,
  follow,
  clearPicked: () => link.clear(),
  ui: {
    button: playButton,
    start: document.getElementById("to-start"),
    where: document.getElementById("play-where"),
    slider: document.getElementById("play-slider"),
    ticks: document.getElementById("play-bars"),
    part: document.getElementById("play-part"),
    clear: document.getElementById("play-clear"),
  },
});
transport.onChange = showPlayState;
transport.onPlay = (text, timeline, notes) => spotlight.follow(text, timeline, notes);
link.onPick = (words, isPlace) => transport.picked(words, isPlace);

// The switches: on unless the person turned them off, which this browser remembers.
function connectSwitch(id, feature) {
  const key = `zhiyin-${id}`;
  const button = document.getElementById(id);
  const set = (on) => {
    feature.on = on;
    button.setAttribute("aria-checked", String(on));
  };
  let on = true;
  try { on = localStorage.getItem(key) !== "off"; } catch {}
  set(on);
  button.addEventListener("click", () => {
    set(!feature.on);
    try { localStorage.setItem(key, feature.on ? "on" : "off"); } catch {}
  });
}
connectSwitch("highlight", link);
connectSwitch("spotlight", spotlight);
connectSwitch("follow", follow);
follow.onChange = () => document.getElementById("follow").setAttribute("aria-checked", String(follow.on));

function showPlayState() {
  if (player.playing) spotlight.start();
  const state = player.loading ? "loading" : player.playing ? "playing" : "idle";
  playButton.dataset.state = state;
  playButton.disabled = lastGoodMidi === null && state === "idle";
  playButton.setAttribute("aria-busy", String(state === "loading"));
  if (state === "loading") {
    playButton.textContent = player.loadingText;
    playButton.setAttribute("aria-label", "Loading the sound");
  }
}

playButton.addEventListener("click", async () => {
  if (player.busy) return;
  if (timer !== undefined) update(); // Play sounds the text on screen, not the one before the last edit
  if (player.playing) {
    transport.pause();
  } else if (lastGoodMidi !== null) {
    try {
      await transport.play();
    } catch {
      say("The sound could not be loaded; press Play to try again");
    }
  }
  showPlayState();
  transport.show();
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
    expandNever: true, // the times of the page as printed; the compiler says what is played when
  });
  const printNumbers = loadScore(toolkit, musicxml);
  signMordents(toolkit, musicxml);
  const pages = [];
  for (let n = 1; n <= toolkit.getPageCount(); n++) pages.push(toolkit.renderToSVG(n));
  score.innerHTML = pages.join("");
  printNumbers(score);
  spotlight.scoreChanged();
  link.scoreChanged();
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
// Columns count characters (code points), like the compiler; the textarea
// counts UTF-16 units, so an emoji before the column takes two (Q10, E11).
function goTo(line, column) {
  const lines = source.value.split("\n");
  let at = 0;
  for (let i = 0; i < line - 1 && i < lines.length; i++) at += lines[i].length + 1;
  at += Array.from(lines[line - 1] ?? "").slice(0, Math.max(0, column - 1)).join("").length;
  source.focus();
  source.setSelectionRange(at, at);
}

function update() {
  // The text may have been set by code, which fires no input event.
  lineNumbers.refresh();
  highlighter.refresh();
  clearTimeout(timer);
  timer = undefined;
  const out = zy.compile(source.value);
  showDiagnostics(out.diagnostics);
  if (out.musicxml !== null) {
    lastGood = out.musicxml;
    lastGoodMidi = out.performance;
    lastGoodText = source.value;
    lastTimeline = out.timeline;
    render(out.musicxml);
    score.dataset.state = "current";
    transport.scoreChanged(lastGoodText, lastTimeline, lastGoodMidi);
    link.follow(source.value, out.timeline);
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
    transport.clear();
    scoreNote.textContent = "";
    showEmpty("Type a melody, such as  melody: C4/4 D E F");
  }
  showPlayState();
  followShare();
}

// Share: put the link in the address bar and on the clipboard.
let statusTimer;
function say(text) {
  shareStatus.textContent = text;
  clearTimeout(statusTimer);
  statusTimer = setTimeout(() => (shareStatus.textContent = ""), 4000);
}

// After Share, the address bar keeps following the text, so reloading the tab
// never brings back an older version (Q10, E21).
let shared = false;

shareButton.addEventListener("click", async () => {
  const text = source.value;
  const link = await shareLink(text);
  shared = true;
  history.replaceState(null, "", link);
  try {
    await navigator.clipboard.writeText(link);
    say("Link copied");
  } catch {
    say("Link is in the address bar");
  }
});

// After Share, every edit moves the address bar to a link for the text on screen.
let followVersion = 0;
async function followShare() {
  if (!shared) return;
  const mine = ++followVersion;
  const link = await shareLink(source.value);
  if (mine !== followVersion) return; // a newer edit has its own link coming
  history.replaceState(null, "", link);
}

// What's new: each version's syntax with an example to try.
function buildWhatsNew() {
  const body = document.getElementById("whats-new-body");
  for (const release of WHATS_NEW) {
    const h = document.createElement("h3");
    const v = document.createElement("span");
    v.className = "version";
    v.textContent = release.version;
    h.append(v, document.createTextNode("New in this version"));
    const summary = document.createElement("p");
    summary.textContent = release.summary;
    const list = document.createElement("ul");
    for (const item of release.items) {
      const li = document.createElement("li");
      li.dataset.topic = item.topic;
      const name = document.createElement("div");
      name.className = "name";
      name.textContent = item.name;
      const text = document.createElement("p");
      text.className = "text";
      text.textContent = item.text;
      const pre = document.createElement("pre");
      const code = document.createElement("code");
      code.className = "example";
      code.textContent = item.example;
      pre.append(code);
      const tryIt = document.createElement("button");
      tryIt.type = "button";
      tryIt.className = "try";
      tryIt.textContent = "Try it";
      tryIt.addEventListener("click", () => {
        keepMine();
        source.value = item.example;
        whatsNew.close();
        showTune();
        update();
        source.focus();
      });
      const row = document.createElement("div");
      row.className = "row";
      row.append(pre, tryIt);
      li.append(name, text, row);
      list.append(li);
    }
    body.append(h, summary, list);
  }
}
document.getElementById("whats-new-button").addEventListener("click", () => whatsNew.showModal());
whatsNew.querySelector(".close").addEventListener("click", () => whatsNew.close());
whatsNew.addEventListener("click", (e) => {
  if (e.target === whatsNew) whatsNew.close(); // a click on the backdrop
});

// Try this music: the arrows step through the tunes. Text the person wrote is kept
// when a tune or an example replaces it, and "Back to your version" brings it back.
let tuneAt = 0; // the tune the arrows count from
let mine = null; // the person's own text, while something else is in the editor
// Leaving the page (the logo links to the homepage) keeps that text for this tab.
const MINE_KEY = "zhiyin-mine";
try { mine = sessionStorage.getItem(MINE_KEY); } catch {}
window.addEventListener("pagehide", () => {
  keepMine();
  try {
    if (mine === null) sessionStorage.removeItem(MINE_KEY);
    else sessionStorage.setItem(MINE_KEY, mine);
  } catch {}
});
const isOurs = (text) =>
  text.trim() === "" || TUNES.some((t) => t.text === text) || WHATS_NEW.some((r) => r.items.some((i) => i.example === text));

function keepMine() {
  if (!isOurs(source.value)) mine = source.value;
}

function showTune() {
  const tune = TUNES.find((t) => t.text === source.value);
  document.getElementById("tune-count").textContent = tune ? `Try this music · ${tuneAt + 1} of ${TUNES.length}` : "Try this music";
  document.getElementById("tune-name").textContent = tune ? tune.name : isOurs(source.value) ? "Pick a tune" : "Your version";
  document.getElementById("tune-about").textContent = tune ? `${tune.by} · ${tune.shows}` : "Use the arrows for a tune";
  document.getElementById("tune-mine").hidden = mine === null || mine === source.value;
}

function replaceText(text) {
  player.stop(); // also while the sounds load, or the sound is made
  source.value = text;
  source.scrollTop = 0;
  showTune();
  update();
}

function openTune(i) {
  keepMine();
  tuneAt = (i + TUNES.length) % TUNES.length;
  replaceText(TUNES[tuneAt].text);
}
document.getElementById("tune-prev").addEventListener("click", () => openTune(tuneAt - 1));
document.getElementById("tune-next").addEventListener("click", () => openTune(tuneAt + 1));
document.getElementById("tune-mine").addEventListener("click", () => replaceText(mine));

// A program that inserts a long text line by line fires an input event for each: one redraw
// before the next frame is enough, and what is typed never shows without its colours.
let redraw;
source.addEventListener("input", () => {
  cancelAnimationFrame(redraw);
  redraw = requestAnimationFrame(() => {
    lineNumbers.refresh();
    highlighter.refresh();
  });
  if (!isOurs(source.value)) mine = null; // what is on screen is now the person's version
  showTune();
  score.dataset.state = "pending"; // the score on screen is not this text's yet
  clearTimeout(timer);
  timer = setTimeout(update, DEBOUNCE_MS);
});

let resizeTimer;
window.addEventListener("resize", () => {
  clearTimeout(resizeTimer);
  resizeTimer = setTimeout(() => {
    if (lastGood !== null) {
      render(lastGood);
      transport.scoreChanged(lastGoodText, lastTimeline, lastGoodMidi);
      // Re-rendering the same score keeps its state: stale stays stale.
    }
  }, DEBOUNCE_MS);
});

// For the browser tests and for curious users in the console.
window.zhiyinPlayground = {
  toolkit,
  compile: zy.compile,
  player,
  spotlight,
  transport,
  /** The sound of a source text, as plain arrays (waits for the sounds to load). */
  async renderSound(text) {
    const out = zy.compile(text);
    if (out.performance === null) throw new Error("the text does not compile");
    const sound = await player.render(out.performance);
    return { rate: sound.rate, left: Array.from(sound.left), right: Array.from(sound.right) };
  },
};

buildWhatsNew();

// A share link opens with its source in the editor.
const fragment = location.hash.slice(1);
if (fragment) {
  try {
    source.value = await decodeSource(fragment);
  } catch {
    say("This link could not be opened");
  }
} else {
  source.value = TUNES[0].text; // a first visit opens with music, not an empty page
}
showTune();
update();
document.body.dataset.ready = "true";
