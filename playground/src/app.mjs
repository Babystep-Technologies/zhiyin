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
import { decodeSource, shareLink } from "./share.mjs";
import { WHATS_NEW } from "./whatsnew.mjs";

const FEEDBACK_TO = "the author's address";
const FEEDBACK_SUBJECT = "Zhiyin playground feedback";

const DEBOUNCE_MS = 150;
const SCALE = 40;

const source = document.getElementById("source");
const score = document.getElementById("score");
const scoreNote = document.getElementById("score-note");
const panel = document.getElementById("diagnostics");
const playButton = document.getElementById("play");
const shareButton = document.getElementById("share");
const shareStatus = document.getElementById("share-status");
const feedback = document.getElementById("feedback");
const whatsNew = document.getElementById("whats-new");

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
  refreshFeedback();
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
  setFeedback(link, text);
  try {
    await navigator.clipboard.writeText(link);
    say("Link copied");
  } catch {
    say("Link is in the address bar");
  }
});

// Feedback: a pre-filled email with the current piece's share link.
// The email always links the text on screen (Q10, E02). The link is rebuilt
// after every compile; a press that comes before that finishes waits for it.
let feedbackFor = null; // the text the current link opens
function setFeedback(link, text) {
  const body = `What happened, and what did you expect?\n\n\n\nMy piece: ${link}\n`;
  feedback.href = `mailto:${FEEDBACK_TO}?subject=${encodeURIComponent(FEEDBACK_SUBJECT)}&body=${encodeURIComponent(body)}`;
  feedbackFor = text;
}
let feedbackVersion = 0;
async function refreshFeedback() {
  const mine = ++feedbackVersion;
  const text = source.value;
  const link = await shareLink(text);
  if (mine !== feedbackVersion) return;
  setFeedback(link, text);
  if (shared) history.replaceState(null, "", link);
}
feedback.addEventListener("click", async (event) => {
  if (feedbackFor === source.value) return; // up to date: let the email open
  event.preventDefault();
  await refreshFeedback();
  feedback.click();
});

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
        source.value = item.example;
        whatsNew.close();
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

buildWhatsNew();

// A share link opens with its source in the editor.
const fragment = location.hash.slice(1);
if (fragment) {
  try {
    source.value = await decodeSource(fragment);
  } catch {
    say("This link could not be opened");
  }
}
update();
document.body.dataset.ready = "true";
