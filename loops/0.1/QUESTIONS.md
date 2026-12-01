# Questions for Marshall (0.1)

Newest first. Each question: date, feature, the question, what is blocked, and the answer once given.

## Q11 · 2026-12-01 · F17 · answered

**Question.** Fixture `012-leap-hint-octave-0` (`melody: C0/2 A`) compiles, because a hint is not an error, so `./verify` layer 5 needs its expected notes. The contract (Q10) gives only its hint. Do you approve these expected notes?

```
# staff   bar  start  length  pitch
melody    1    0      1/2     C0
melody    1    1/2    1/2     A0
```

The A carries octave 0 (rule R7), so it is A0, a sixth above C0, which is what the hint says. Its MIDI keys are 12 and 21.

**Where F17 stands.** Everything else passes: all 12 `012-*` fixtures give exactly their approved diagnostics, P1–P10 pass in the browser, the 21 new snapshots show what the contract says, and no existing snapshot changed. `./verify` is 415/416, failing only on this missing file. The work is uncommitted, so `main` stays green.

**Options.**

- **A (recommended).** Approve the notes above; I add them to contract section 6 and the fixture.
- **B.** Change the fixture so it doesn't compile (for example, add an error), which I don't recommend: it would no longer test the hint alone.

**Answer (2026-12-01, Marshall in the conversation).** "A". The notes above are approved; contract section 6 and the fixture's `expected.notes` updated.

## Q10 · 2026-11-30 · evaluation · answered

**Question.** How should 0.1 respond to the evaluator's findings (`loops/0.1/EVALUATION.md`: 1 blocker, 2 major, 11 minor, 7 notes)? I re-ran the blocker and checked both majors myself: they are real. Each fix needs a fixture whose expected result is in the contract, so this question proposes those expected results for your approval, as at Gate A.

### Part 1: fixes with an obvious expected result (feature F17, "evaluation fixes")

| Finding | Fixture | Expected result |
| --- | --- | --- |
| E01 blocker: a huge bar range panics | `012-range-overflow`: `block 1..4294967295 {` ⏎ `  melody: C4/1` ⏎ `}` | E0303 at 1:7, "block 1..4294967295 has 4294967295 bars; melody has 1", no help. No panic; the WebAssembly build agrees (layer 10) |
| E04: a made-up length adds a bar error after E0301 | `012-first-note-alone`: `melody: D4` | Only E0301 at 1:9, "the first note of a staff line needs an octave and a length" |
| E05: the leap hint suggests octave −1 | `012-leap-hint-octave-0`: `melody: C0/2 A` | Only H0301 (hint) at 1:14, "the carried octave makes A0, a sixth above C0", with **no help line** (no lower octave can be written) |
| E08: `//` right after a note | `012-comment-after-note`: `melody: C4/1// note` | No diagnostics; one note, `melody 1 0 1 C4` |
| E10 A: a block that never closes, followed by another block | `012-block-unclosed`: `block 1 {` ⏎ `  melody: C4/1` ⏎ `block 2 {` ⏎ `  melody: D4/1` ⏎ `}` | Only E0209 at 1:1, "this block has no closing `}`", help "end the block with `}` on its own line" |
| E10 B: `{` on the next line | `012-block-brace-next-line`: `block 1` ⏎ `{` ⏎ `  melody: C4/1` ⏎ `}` | Only E0209 at 1:1, "`block` needs `{` at the end of its line", help "such as `block 1..2 {`" |
| E14: `/04` accepted as a length | `012-length-leading-zero`: `melody: C4/04 D E F` | E0103 at 1:11, "`/04` is not a note length", help as in 003c. `time` and `tempo` numbers with a leading zero get their existing errors (E0204, E0205) |
| E02 major: Feedback carries no link, or a stale one | Browser test **P8** | Type `melody: C4/4 D E F`, press Feedback without Share: the body's link opens that text. Change it to `melody: G4/1`, press Feedback: the link now opens the new text. (P6 stays as approved.) |
| E21: after Share, reloading loses later edits | Part of P8 | After Share and an edit, the address bar holds the link to the current text |
| E11: the cursor lands early after an emoji | Browser test **P9** | Type `melody: C4/4 D E F 🎵 x`, click the E0206 item: the text after the cursor starts with `x` |
| E12: What's new is cut off on a phone | Browser test **P10** | At 360 × 740, open What's new: the dialog has no horizontal scroll, and every "Try it" button is fully visible |
| E19: stale code about the MIDI range | No fixture | Remove the unreachable "below C0" branch, and update the two comments |

### Part 2: decisions (my recommendation first)

1. **E03 and E17, protection (changes `tools/`, needs your approval).** (a) Add to `PROTECTED`: `playground/tests/*`, `playground/playwright.config.mjs`, `crates/*/tests/*`, `tests/fixtures/*/input.zy` and `tests/fixtures/*/.selftest`. (b) Layer 8 requires each approved browser test by name (P1–P10), so deleting a test fails `./verify`. (c) CI also runs the protection check on pull requests and on a branch's first push, against `main`. **Recommend all three.**
2. **E13, where E0310 points with top-level lines.** **Recommend at the duplicate line** (`melody: C4/1` ⏎ `melody: D4/1` → E0310 at 2:1), as inside blocks (011-E0310 at 3:3), and correct the contract sentence. New fixture `012-E0310-top-level`.
3. **E06, whole-note lengths in bar messages.** Today: "bar 1 of melody lasts 3; 4/4 is 2 shorter". **Recommend "lasts 3 whole notes; 4/4 is 2 whole notes shorter"** (and "1 whole note"), so the number can't be read as beats. Fixture `012-bar-whole-notes`: `melody: C4/4 D E F G A B C5 D E F G` → E0402 at 1:20 with that message. Fractions stay as they are ("lasts 5/4").
4. **E07, a control character inside a string** (it makes invalid MusicXML). **Recommend a new error, E0106,** at the character: "a string can't contain the control character U+0007", help "remove it". Tabs stay allowed. Fixture `012-E0106`: `title "a<U+0007>b"` ⏎ `melody: C4/1` → E0106 at 1:9.
5. **E09, a byte-order mark at the start of a file** (Windows editors add one). **Recommend ignoring it**, so the file compiles normally. Fixture `012-bom`: `EF BB BF` + `melody: C4/1` → no diagnostics, one whole C4.
6. **E15, a block written on one line** (`block 1 { melody: C4/1 }`). It compiles today, but the grammar says a staff line ends at a newline. **Recommend rejecting it** with E0209 at the first staff word, "inside a block, each staff line goes on its own line", help "put `melody: …` on the next line", to keep the grammar as written and the formatter simple later. Fixture `012-block-one-line`. The other choice is to allow it and add it to the spec.
7. **Notes to accept for 0.1, and track for later:** E16 (some mistakes give two errors, or a first error naming the wrong problem), E18 (compile time grows quadratically; fine for short pieces), and E17's remark that `approved-by: Marshall` is a string anyone could type (by design). **Recommend accepting them**, listing them under "known limitations" in `VERIFY.md`.

**Options.**

- **A (recommended).** Part 1 as written, as F17. Part 2 as recommended: decisions 1 to 5 and 7 as stated, and decision 6 rejecting one-line blocks. The new fixtures and P8–P10 go into contract section 6 with your approval.
- **B.** Part 1 only. Decide Part 2 item by item.
- **C.** Edit any item.

**Blocked.** `VERIFY.md` and Gate B wait for these fixes.

**Answer (2026-12-01, Marshall in the conversation).** "Let's go with option A". Part 1 as F17. Part 2 as recommended: protection widened (paths, P-tests required by name, CI on pull requests and first pushes); E0310 at the repeated line; "N whole notes" in bar messages; E0106 for control characters in strings; a byte-order mark ignored; one-line blocks rejected with E0209; E16, E18 and the approval-string remark accepted as known limitations. Contract sections 5, 6 and 7 and `features.json` updated.

## Q9 · 2026-11-30 · after F15 · answered

**Question.** Should deploying the playground be part of 0.1, before the evaluator and Gate B?

**Why I ask.** The implementation plan's "What 0.1 contains" table (zhiyin-studio, `docs/implementation-plan.md`) lists three things that no feature in this contract covers:

- **automatic deploy:** every tagged version goes live with no manual steps
- **every version kept online at its own path** (`/v0.1/`)
- **hosting behind an invite-only login,** which the decision log (2026-11-29) says you are arranging

F15 built the versioned layout (`playground/dist/v0.1/`, with the root redirecting to it), so the playground is ready to deploy, but today it only runs on your machine. Testers can't use it until it's online.

**What it would need from you.**

- **The host:** the plan suggests Cloudflare Pages, or GitHub Pages on a paid plan, behind an invite-only login. Cloudflare Access is the usual way to add the login on Cloudflare Pages.
- **An account and a deploy token** stored as a GitHub secret. Only you can create these.
- **A CI change (protected):** on a `v0.x` tag, build the playground and publish `dist/` without deleting older versions' folders.

**Options.**

- **A.** Add a feature F17, "deploy the playground", to 0.1, once you have chosen the host and created the account. Its check would be a browser test against the deployed page (P1 on the live site).
- **B (recommended).** Keep 0.1 as it is, so the evaluator and Gate B can start now, and make deploy the first feature of 0.2, once hosting is ready. Testers wait until 0.2 begins, but nothing else does.
- **C.** Deploy by hand for 0.1 (`npm run build`, then upload `dist/`), and automate it later.

**Blocked.** Nothing yet. The evaluator can start whichever you choose. Choosing A blocks Gate B until deploy works.

**Answer (2026-11-30, Marshall in the conversation).** "let's go with option B". 0.1 stays as it is, and the evaluator and Gate B go ahead. Deploying the playground (automatic deploy on tags, versioned paths online, invite-only login) becomes the first feature of 0.2, once hosting is ready.

## Q8 · 2026-11-30 · F13 · answered

**Question.** F13 (the playground: editor, live score, error panel, keeping the last good score) needs a score renderer in the browser, a browser test runner, and a new `./verify` layer. The contract names the tests (P1–P3) but not these. Each is a new dependency or a protected change, so I need your decision.

**0. The Verovio browser spike has no record.** The contract says it "must succeed before F13 starts", but nothing in the repository shows it ran. The risk is low: layer 7 already renders every fixture with Verovio 6.4.1 (Python), and the JavaScript toolkit is the same C++ engine compiled to WebAssembly. I propose running it now as F13's first step: render `011-title`'s MusicXML with Verovio's JavaScript toolkit in Node and check that the notes appear, then record the result in `progress.md`.

**1. Score renderer: `verovio` 6.4.1 from npm** (the same version as layer 7), pinned in `playground/package-lock.json`. Its licence is **LGPL-3.0-only**; the spec already flags this for `zy render`. Serving Verovio's own unmodified files from the playground is the usual way to meet LGPL, but you should be comfortable with it before the playground is public. Alternative: OpenSheetMusicDisplay (BSD-3), which renders differently from layer 7, so the score in the browser and the one `./verify` checks would come from different engines. I recommend Verovio.

**2. Editor: a plain `<textarea>`** (no dependency). Syntax colouring and error underlines can come later with CodeMirror 6. P1–P3 need only text in and score out.

**3. Where it lives: `playground/`** at the root: `index.html`, `app.mjs`, `style.css`, plus a build step that copies `zy_wasm.wasm`, `zhiyin.mjs` and Verovio into `playground/dist/` (ignored by git). It compiles on every edit, waiting 150 ms after the last keystroke. On errors it shows each diagnostic (code, line:column, message, help) and leaves the previous score on screen. Hosting and the `/v0.1/` path wait for F15.

**4. Browser tests: Playwright** (npm `@playwright/test`), headless Chromium. `playground/tests/p1-p3.spec.mjs` checks:

- **P1:** after typing `melody: C4/4 D E F`, within 1 second the score shows 4 notes, each a quarter note (read from Verovio's rendered SVG, where each note is a `g.note` element, and from its timemap durations).
- **P2:** after changing the last note to `F/2`, the error panel shows `E0402` at line 1, and the score is unchanged (same SVG).
- **P3:** after fixing it, the panel is empty and the score shows the 4 quarter notes again.

**Node.** Current Playwright (1.65) needs Node 20 or later, and your Mac has Node 18.20.7 (end of life). Either upgrade Node to 24 (matches CI; `brew install node@24`), or pin an older Playwright that still supports Node 18. I recommend upgrading.

**5. `./verify` layer 11, "browser"** (protected: `tools/verify.py`, CI). It builds the playground and runs the Playwright tests, recording P1, P2 and P3 as checks. It follows layer 7's pattern: it runs on `main` and locally, and `--no-render` skips it, since installing Chromium is slow in CI. CI adds `npm ci` and `npx playwright install --with-deps chromium`.

**Options.**

- **A (recommended).** 0 to 5 as written, with you upgrading Node to 24. Your approval covers the new dependencies (`verovio`, `@playwright/test`), layer 11 in `tools/verify.py`, and the CI change.
- **B.** As A, but keep Node 18 and pin the last Playwright release that supports it.
- **C.** Edit any part (for example OpenSheetMusicDisplay instead of Verovio, or CodeMirror now).

**Blocked.** F13, and F14 and F15 after it.

**Answer (2026-11-30, Marshall in the conversation).** "let's option A, and yes feel free to help upgrade Node in my later machine" (taken as the local machine). Points 0 to 5 as written: the Verovio spike first; `verovio` 6.4.1 and `@playwright/test` as new dependencies; a `<textarea>` editor; `playground/`; layer 11 "browser" in `tools/verify.py`; CI installs Node packages and Chromium. Node upgraded to 24 locally: Homebrew on this Mac is the Intel build and no longer ships Node bottles, so the official arm64 Node 24.23.0 from nodejs.org (checksum verified) is in `~/.local/node24`, first on PATH via `~/.zshrc`. Layer 8 uses the slot the harness already reserved, "8 playground", rather than a new layer 11.

## Q7 · 2026-11-30 · F12 · answered

**Question.** How should `compile` reach JavaScript, and how should `./verify` check it? The contract says only "Node test over all fixtures above". Two of the answers touch protected files (`tools/`, `.github/workflows/`), and one could add a dependency.

**1. How Rust becomes WebAssembly.**

- **1a (recommended): no new crate.** A small crate `crates/zy-wasm` exports three plain functions to WebAssembly: allocate a buffer, compile, and free the result. A hand-written `crates/zy-wasm/zhiyin.mjs` (about 60 lines) wraps them. The result crosses as one JSON document, plus the MIDI bytes. Only the Rust target `wasm32-unknown-unknown` is needed; it is part of the toolchain, not a crate.
- **1b: `wasm-bindgen`** (crate 0.2.x, plus its matching command-line tool, whose version must match exactly). This is the standard route and generates the glue and TypeScript types, but it adds a dependency and a tool for an interface of one function with three fields.

**2. The JavaScript interface** (the spec says `compile` returns the same three fields):

```js
import { load } from "./zhiyin.mjs";
const zy = await load(wasmBytesOrUrl);
const out = zy.compile("melody: C4/4 D E F");
// out.musicxml: string | null
// out.midi: Uint8Array | null
// out.diagnostics: [{ code, severity, line, column, message, help? }]  (same as diagnostics.json)
```

**3. How `./verify` checks it: a new layer, 10, "wasm".** `tools/verify.py` builds `zy-wasm` for `wasm32-unknown-unknown` (release). A new `tools/wasm_check.mjs` then compiles every normal fixture's `input.zy` in Node, and requires `score.musicxml`, `score.mid` and `diagnostics.json` to be **byte-identical** to what `zy build` wrote in the same run. Fixtures with `input.ir.json` (000-harness) are skipped, because they never pass through `compile`. This proves the playground and the command line cannot disagree, as the spec requires. Both files are in `tools/`, so they need your approval.

**4. Toolchain and CI.**

- `rust-toolchain.toml` gains `targets = ["wasm32-unknown-unknown"]` (not protected).
- `.github/workflows/verify.yml` (protected) adds the wasm target to the Rust step, and `actions/setup-node` with **Node 24** (the current LTS).
- Your Mac has Node 18.20.7, which reached end of life in April 2025. It works for this, so nothing is blocked, but upgrading to Node 24 when convenient keeps your machine and CI the same.

**Options.**

- **A (recommended).** 1a, 2, 3 and 4 as written. Your approval covers the new layer in `tools/verify.py`, the new `tools/wasm_check.mjs` and the CI change. I would commit those with `approved-by: Marshall`, quoting you.
- **B.** As A, but with `wasm-bindgen` (1b) instead of hand-written glue.
- **C.** Edit any part.

**Blocked.** F12, and F13 to F15 after it.

**Answer (2026-11-30, Marshall in the conversation).** "approve A, and add the swap condition to the spec". Points 1a, 2, 3 and 4 as written, including the protected changes (layer 10 in `tools/verify.py`, `tools/wasm_check.mjs`, the CI workflow). The spec now states the adapter design and the swap condition: switch to generated glue when the JavaScript interface grows beyond `compile`.

## Q6 · 2026-11-30 · F16 · answered

**Question.** The approved fixture `011-E0501-low` (`melody: Cb0/1` → E0501 "Cb0 is below the lowest MIDI note, C0") is wrong. What should replace it?

**Why it is wrong.** MIDI keys run 0 to 127, and key 0 is C−1, not C0 (C4 = 60, so C0 = 12). `Cb0` is key 11, a valid MIDI note. Zhiyin's octave is one digit, 0 to 9, so the lowest pitch anyone can write is `Cbb0`, key 10, still inside MIDI's range. Nothing can fall below it. The mistake was mine: proposing Q4, I said "`Cb0` would go below 0". The spec's R9 has the same slip ("MIDI's range, C0 to G9"). Only the top end is real: `A9` is key 129, and `G#9` is 128.

**Where F16 stands.** Everything else is implemented and matches: 32 of the 33 `011-*` fixtures give exactly their approved diagnostics. `011-E0501-high` (A9) works; `011-E0501-low` compiles with no error, so `./verify` fails on it. The work is uncommitted in the working tree, because committing it would turn `main` red.

**Options.**

- **A (recommended).** E0501 covers only the top end, "above the highest MIDI note, G9". Remove fixture `011-E0501-low` from the contract and F16. Correct spec R9 to "every pitch fits MIDI's range: at most G9 (key 127); the lowest note Zhiyin can write, Cbb0, is key 10".
- **B.** Keep a lower bound at C0 as a Zhiyin rule (no MIDI reason), with a truthful message: `Cb0/1` → E0501 at 1:9, "Cb0 is below C0, the lowest note Zhiyin allows". The fixture's message changes.
- **C.** Keep the fixture as approved. Not recommended: the message is false.

**Blocked.** F16, and F12 after it.

**Answer (2026-11-30, Marshall in the conversation).** "approve A". E0501 covers only the top end; fixture `011-E0501-low` removed from the contract and F16; spec R9 corrected (MIDI's lowest key is C−1; Zhiyin's lowest writable pitch is Cbb0, key 10; the check will apply to the sounding pitch once transposition arrives).

## Q5 · 2026-11-30 · F16 · answered

**Question.** Three errors are not covered by Q4, and F16 ("every error has a code") cannot pass without them. Do you approve the following?

**1. Malformed blocks: a new code, E0209.** Since F11 these give E0000. The proposed fixtures each have exactly this one diagnostic:

| Fixture | Source (⏎ = new line) | Position | Message | Help |
| --- | --- | --- | --- | --- |
| 011-E0209-open | `block 1` ⏎ `  melody: C4/1` ⏎ `}` | 1:1 | `block` needs `{` at the end of its line | such as `block 1..2 {` |
| 011-E0209-close | `block 1 {` ⏎ `  melody: C4/1` | 1:1 | this block has no closing `}` | end the block with `}` on its own line |
| 011-E0209-after | `block 1 {` ⏎ `  melody: C4/1` ⏎ `} x` | 3:3 | a block's closing `}` ends its line | — |
| 011-E0209-inside | `block 1 {` ⏎ `  C4/1` ⏎ `}` | 2:3 | inside a block, each line is a staff line | such as `melody: C4/1` |

**2. A file with no music: a hint, not an error.** Today an empty file gives E0000 "the piece has no staff lines". The playground's editor starts empty, so every visitor would first see an error. Proposed: **H0302**, severity hint, at 1:1, "the piece has no music yet", help "add a staff line, such as `melody: C4/4 D E F`". There is no score and no error, and the command line exits 0. This applies to an empty file and to a file with only header lines. Fixtures `011-H0302-empty` (empty `input.zy`) and `011-H0302-headers` (`time 3/4` only).

**3. E0207's message mentions `block`.** Q4 approved "a line starts with a header item or a staff name", written before blocks existed. Proposed: "a line starts with a header item, `block` or a staff name" (help unchanged). Fixture 011-E0207 changes to match.

**Options.**

- **A (recommended).** Approve 1, 2 and 3 as written. They go into contract section 6 and F16's fixture list.
- **B.** As A, but an empty file is an error (E0312, same message and help) instead of a hint.
- **C.** Edit any rows.

**Blocked.** F16.

**Answer (2026-11-30, Marshall in the conversation).** "1. Malformed blocks get a new code, approved 2. An empty file don't get a hint, as long as it compiles successfully, do not ouput warning or error (simplify things) 3. yes, make the change". So: E0209 as written; an empty or header-only file compiles with no diagnostics (no hint, no H0302), no score, exit 0; E0207's message names `block`. Contract section 6 and F16's fixtures updated.

## Q4 · 2026-11-30 · new feature: every error has a code · answered

**Question.** Do you approve these error codes, messages and positions, and a new feature that implements them before F12?

**Why.** The spec says every error has a stable code, a span, a message and an optional help line. Today, every error the contract does not cover reports the placeholder `E0000`, and one rule is not checked at all: R9 (MIDI range). `melody: A9/1` compiles with no error and writes MIDI key 129, an invalid note byte. The playground (F13) and AI agents read diagnostics by code, so the codes should exist before F12 exports them to JavaScript.

**Principles.**

1. Every error a user can cause has a code, in the spec's ranges: E01 lexical, E02 syntax, E03 names and structure, E04 bar lengths, E05 pitch.
2. `E0000` means only "internal error": a compiler bug. Message `internal error: …`, help "this is a bug in Zhiyin; please report it with the source that caused it". No fixture, because it should be unreachable.
3. The temporary "arrives in feature Fxx" errors are gone once F11 and this feature pass. A unit test checks that no message in the compiler says "arrives in feature".
4. A code never changes meaning and is never reused, once the playground is public.
5. Constructs from later versions get one code, E0208, whose message names the version, as contract section 3 requires ("a clear 'arrives in 0.x' error"). Today they fall through to generic errors.

**Proposed codes.** Every error points at the start of the text the message is about. Each example becomes a fixture with exactly this one diagnostic.

| Code | When | Example source (⏎ = new line) | Position | Message | Help |
| --- | --- | --- | --- | --- | --- |
| E0104 | A word starting with A–G that is not a note | `melody: C4x/4` | 1:9 | `` `C4x/4` is not a note `` | a note is a letter, then an accidental, an octave and a length, such as Bb4/8 |
| E0105 | A word that is not a note, name or number | `melody: C4/1 %` | 1:14 | `` `%` is not a note, a name or a number `` | — |
| E0201 | A header line after the music | `melody: C4/1` ⏎ `tempo 90` | 2:1 | header lines come before the music | move this line above the first staff line |
| E0202 | A header line written wrong | `time 4` ⏎ `melody: C4/1` | 1:1 | `` `time` needs a time signature `` | write it as a fraction, such as `time 3/4` |
| | (same code) | `tempo` without a number, or with a fraction | 1:1 | `` `tempo` needs a number `` | write quarter notes per minute, such as `tempo 100` |
| | (same code) | `part vc`, or `part` with extra words | 1:1 | `` `part` needs a name and an instrument `` | such as `part vc cello` |
| E0203 | `time` or `tempo` given twice | `tempo 90` ⏎ `tempo 100` ⏎ `melody: C4/1` | 2:1 | the tempo is already set (or: the time signature is already set) | tempo changes arrive in 0.8 (tempo only) |
| E0204 | A time signature out of range | `time 3/5` ⏎ `melody: C4/1` | 1:6 | `` `3/5` is not a time signature `` | write 1 to 64 beats of 1, 2, 4, 8, 16, 32 or 64 |
| E0205 | A tempo out of range | `tempo 3` ⏎ `melody: C4/1` | 1:7 | tempo 3 is out of range | write 4 to 999 quarter notes per minute |
| E0206 | Something other than a note inside a bar | `melody: C4/2 hello` | 1:14 | `` `hello` is not a note `` | notes start with a capital letter A to G |
| E0207 | A line that is not a header item or a staff line | `C4/1` | 1:1 | a line starts with a header item or a staff name | such as `melody: C4/4 D E F` |
| E0208 | A construct from a later version | `melody: C4/2 r/2` | 1:14 | rests arrive in 0.3 | — |
| | (same code, other constructs) | `key` → "key signatures arrive in 0.2"; `r` `R` `_` → "rests arrive in 0.3"; `~` → "ties arrive in 0.4"; `[` → "chords arrive in 0.5"; `grace` → "grace notes arrive in 0.6"; `!tr` `!mordent` `!prall` `!turn` → "ornaments arrive in 0.7"; any other `!name`, `(` `)` → "marks and slurs arrive in 0.8" | at the construct | | |
| E0305 | An unknown instrument | `part tb tuba` ⏎ `tb: C3/1` | 1:9 | `` `tuba` is not an instrument in 0.1 `` | use violin, flute or cello |
| E0306 | A part declared twice | `part vc cello` ⏎ `part vc cello` ⏎ `vc: C3/1` | 2:6 | part `vc` is already declared | — |
| E0307 | A staff line naming a part that does not exist (R2) | `part vc cello` ⏎ `vn: C4/1` | 2:1 | there is no part `vn` | did you mean `vc`? (a declared name within 2 edits; otherwise "declare it with a `part` line") |
| | (same code, no `part` lines) | `cello: C3/1` | 1:1 | there is no staff `cello` | with no `part` line, the piece has one staff, `melody` |
| E0308 | A staff name on a one-staff part | `part vc cello` ⏎ `vc.lh: C3/1` | 2:1 | cello has one staff, so there is no `vc.lh` | write `vc:` |
| E0309 | A staff missing from a block (R5) | `part vn violin` ⏎ `part vc cello` ⏎ `block 1 {` ⏎ `  vn: C4/1` ⏎ `}` | 3:1 | block 1 has no line for vc | every staff appears in every block; rests arrive in 0.3 |
| E0310 | A staff written twice in a block (R5) | `block 1 {` ⏎ `  melody: C4/1` ⏎ `  melody: D4/1` ⏎ `}` | 3:3 | melody already has a line in this block | — |
| E0311 | Blocks and top-level staff lines mixed (D1) | `melody: C4/1` ⏎ `block 2 {` ⏎ `  melody: D4/1` ⏎ `}` | 2:1 | a piece uses blocks or top-level staff lines, not both | put the first staff line in a block too |
| E0403 | An empty bar | `melody: C4/1 \| \| D4/1` | 1:16 (the `\|` that closes it; the staff name if the line has no notes) | bar 2 of melody is empty | rests arrive in 0.3 |
| E0501 | A pitch above MIDI's range (R9) | `melody: A9/1` | 1:9 | A9 is above the highest MIDI note, G9 | — |
| | (same code, below) | `melody: Cb0/1` | 1:9 | Cb0 is below the lowest MIDI note, C0 | — |

E0309 to E0311 are F11 situations that the contract gives no codes for. They are included so F11 does not stop on them. With top-level staff lines, E0309 and E0310 point at the first staff line, because there is no `block` keyword.

**New feature (proposed).** F16 "Every error has a code": fixtures `011-<code>` for each example above (E0202, E0203, E0307 and E0501 with one fixture per variant), plus the "no 'arrives in feature'" unit test. `depends_on: ["F11"]`; F12's `depends_on` becomes `["F16"]`. The table above goes into contract section 6, and F16 into section 5.

**Options.**

- **A (recommended).** Approve as written: the codes, messages, positions, and F16 with its place before F12.
- **B.** Approve with edits: change any rows, and I apply them.
- **C.** Codes only for E0501 now (a real bug); the rest waits for a later version. The playground would ship with E0000 errors.

**Blocked.** Nothing yet. F11 can run first, and it would use E0309 to E0311 if those are approved by then.

**Answer (2026-11-30, Marshall in the conversation).** "Approve Q4". Option A: the codes, messages and positions as written, and F16 before F12. Contract sections 5 and 6 and `features.json` updated; the variant rows (E0202 tempo and part, E0203 time, E0307 default, E0501 low) got exact fixture sources following the approved messages and positions.

## Q3 · 2026-11-29 · F08 (also F10, F11) · answered

**Question.** Five error fixtures in contract section 6 give a code and a message but no position (line:column), and layer 6 compares diagnostics exactly. Which positions should they use? And do they have no help line, as the contract implies?

I propose to point each error at the text the message is about. Proposed `expected.diagnostics`, with no `help` field:

| Fixture | Source as written to `input.zy` | Code | Proposed position | Points at |
| --- | --- | --- | --- | --- |
| 006a | `melody: C4/4 D E \| F G A B` | E0401 | 1:9 | `C4/4`, the first note of the short bar |
| 006b | `melody: C4/4 D E F G` | E0402 | 1:20 | `G`, the first note that goes past the barline |
| 009b | `part pno piano` / `pno.rh: C4/1` (two lines) | E0302 | 1:10 | `piano`, the instrument that needs two staves |
| 010b | `block 1..3 {` / `  melody: C4/1` / `}` | E0303 | 1:7 | `1..3`, the range that does not match |
| 010c | `block 2 {` / `  melody: C4/1` / `}` | E0304 | 1:7 | `2`, the start bar that leaves a gap |

Layout for 010b and 010c: the contract writes them on one line (`block 1..3 { melody: C4/1 }`). But the grammar ends a staff line with a newline, and 010a says "one staff line per block, on its own line". I propose the same three-line layout as 010a.

**Options.**

- **A (recommended).** The positions and layout above.
- **B.** Every error points at the staff name or the `block` keyword: 006a and 006b at 1:1, 009b at 2:1, 010b and 010c at 1:1. This is simpler, but less helpful in the playground, which underlines the position.
- **C.** Other positions you choose.

**Blocked.** F08 now. F10 and F11 later, for 009b, 010b and 010c.

**Answer (2026-11-29, Marshall in the conversation).** "yes, let's go with option A". The positions and three-line layout in the table above are the approved expected results for 006a, 006b, 009b, 010b and 010c, with no help line.

## Q2 · 2026-11-29 · F06 · answered

**Question.** F06's fixtures need carrying (F07), and F07's fixtures need blocks (F11), which in turn need carrying. How should the order change?

- `004-lengths`: `melody: C4/2. D/8 E/16 F/16`. `D`, `E` and `F` carry the octave.
- `004b-double-dot`: `melody: C4/4.. D/16 E/2`. `D` and `E` carry the octave.
- F07's `005b-carry-reset` is written with `block 1 { … }` and `block 2 { … }`, and blocks are F11.
- F11 depends on F10 → F09 → F08 → F07, and those fixtures use carrying (`006a`: `C4/4 D E | F G A B`; `008`: `melody: C4/4 D E F`).

So moving F06 after F07 alone would create a cycle: F07 → F11 → … → F07. I checked every other fixture in section 6. F08 to F11 use nothing from a feature that comes after them, so this is the last ordering problem.

**Options.**

- **A (recommended).** Carrying goes first, and its block fixture moves to the blocks feature:
  - F07: `depends_on` becomes `["F03"]`; `005b-carry-reset` moves out of its list (fixtures `005-carry`, `005c-first-note`, `005d-leap-hint`).
  - F06: `depends_on` becomes `["F07"]`.
  - F11: `005b-carry-reset` joins its fixtures (it checks that carrying resets at each line, across blocks).
  - Everything else stays the same: F04 already depends on F07, and F08 still depends on F07.
  - Resulting order: F07, F06, F04, F08, F09, F10, F11. No expected result changes.
- **B.** As in A, but `005b-carry-reset` stays in F07, and F07 also builds just enough of blocks for that fixture. F11 then adds ranges and the checks. This mixes two features in one session.
- **C.** Rewrite `004`, `004b` and `005b` without carrying or blocks. This changes approved expectations, so I don't recommend it.

**Blocked.** F06, and with it everything else: CLAUDE.md step 3 picks F06 again.

**Answer (2026-11-29, Marshall in the conversation).** "Yes, let's go with A". F07 depends on F03 and no longer lists 005b-carry-reset; F06 depends on F07; F11 gains 005b-carry-reset. Order: F07, F06, F04, F08, F09, F10, F11.

## Q1 · 2026-11-29 · F04 · answered

**Question.** F04's approved fixtures need carried octaves and lengths, but carrying is F07, and F04 depends only on F03. How should the order change?

All three fixtures in contract section 6 leave out octaves or lengths:

- `002-accidentals`: `melody: F#4/4 F G Bb3/8 B`. `F`, `G` and `B` carry both.
- `002b-other-octave`: `melody: F#4/4 F5 F4 F=`. `F5` and `F4` carry the length; `F=` carries both.
- `002c-barline-cancels`: `melody: F#4/2 F | F/1`. `F` carries both; `F/1` carries the octave.

Today those notes give "carried octaves and lengths arrive in feature F07", so F04 cannot pass `./verify` without work from another feature.

**Options.**

- **A (recommended).** F04 depends on F07, and its position in the list follows from that. F05 and F06 depend only on F03, so the next sessions run F05, F06 and F07, then F04. Nothing else in the contract changes. Only you can edit `features.json`, in a commit marked `approved-by: Marshall`.
- **B.** Plain carrying (octave and length, within one line) moves into F04. F07 keeps the reset at each line, the first-note error E0301 and the leap hint H0301. This mixes two features in one session.
- **C.** The F04 fixtures write every octave and length out in full. This changes approved expectations, so I don't recommend it.

**Blocked.** F04. Until you answer, CLAUDE.md step 3 picks F04 again (the first feature not passing whose dependencies pass), so the loop is paused.

**Answer (2026-11-29, Marshall in the conversation).** "The answer to your question is A". F04 now depends on F07; the next sessions run F05, F06, F07, then F04.
