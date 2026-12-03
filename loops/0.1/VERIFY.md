# Verify version 0.1 (Gate B)

For Marshall. Work through this top to bottom, about 30 to 40 minutes. Tick the boxes in section 6. **Any box left unticked means 0.1 is not done.** When everything is ticked, tell Claude "approve 0.1", and the version is set to 0.1.0 and the `v0.1.0` tag is pushed.

What 0.1 is: type a melody as text, see it engraved, hear it play, share it. Notes, accidentals, lengths and dots, bars, `title` / `time` / `tempo` / `part`, blocks, and clear errors with codes. All 17 features pass `./verify` with evidence in `features.json`. A separate evaluator tried to break it (`EVALUATION.md`); everything it found was fixed (F17) or accepted (section 7).

## 1. One-time setup

Your Mac already has everything. On a fresh machine you would need:

```bash
# Rust, and the target for the playground's compiler
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup target add wasm32-unknown-unknown
# Node 24 (the playground and its browser tests); Python 3 (the checks)
# then, once, inside the repository:
cd playground && npm ci && npx playwright install chromium && cd ..
```

**If `./verify` says `No such file or directory: 'cargo'`**, your terminal does not have Rust on its PATH. Fix it for good with `echo '. "$HOME/.cargo/env"' >> ~/.zshrc`, then open a new terminal (or, for this terminal only, run `. "$HOME/.cargo/env"`).

`./verify` creates the Python tools (`.venv`: music21, mido, Verovio) the first time it runs. Every command below runs from the repository root, `/Users/mshen/Projects/zhiyin`, in a **new terminal** (so it picks up Node 24; check with `node --version`, expecting v24).

## 2. Run the checks

```bash
./verify
```

It takes a few minutes. A passing run ends with **`PASS: 416/416 checks`** (the number grows with each version), and every line above it says `PASS`. The layers:

| Layer | What it proves |
| --- | --- |
| 1 | The code builds, with no lint warnings and tidy formatting |
| 2, 3 | Unit tests, and the approved snapshots still match |
| 4 | Every MusicXML file is valid against the official schema |
| 5 | An independent reader (music21 for the score, mido for the MIDI) finds exactly the notes the contract expects |
| 6 | The error codes, positions and messages are exactly the approved ones |
| 7 | Verovio can draw every score |
| 8 | The playground works in a real browser: tests P1 to P10 |
| 9 | Building twice gives identical files |
| 10 | The playground's compiler (WebAssembly) gives byte-identical output to the command line |

Then prove the harness itself still catches mistakes:

```bash
./verify --selftest      # expect: PASS: 2/2 checks
```

## 3. See the scores

Layer 7 draws every score but throws the pictures away, so make your own. This draws six scores into `target/look/` and opens them:

```bash
cargo build -q -p zy-cli
for f in 002-accidentals 002b-other-octave 002c-barline-cancels 007-bars-3-4 009a-cello 010a-blocks; do
  target/debug/zy build tests/fixtures/$f/input.zy --out target/look/$f >/dev/null &&
  .venv/bin/python -c "import verovio,sys; t=verovio.toolkit(); t.setOptions({'scale':60,'adjustPageHeight':True,'footer':'none'}); t.loadFile(sys.argv[1]); open(sys.argv[2],'w').write(t.renderToSVG(1))" target/look/$f/score.musicxml target/look/$f/score.svg
done
open target/look/*/score.svg
```

What to look for in each (the source is in `tests/fixtures/<name>/input.zy`):

| Score | Source | Look for |
| --- | --- | --- |
| `002-accidentals` | `melody: F#4/4 F G Bb3/8 B` | A sharp on the first F only; the second F has no sign (the sharp is still in force). A flat on the first B-flat only |
| `002b-other-octave` | `melody: F#4/4 F5 F4 F=` | Sharp on the first F. The F an octave up has no sign. The third note, F4, has no sign (it is still sharp). The last note has a natural sign |
| `002c-barline-cancels` | `melody: F#4/2 F \| F/1` | A sharp on the first F, none on the second. In bar 2, the F is natural with **no sign** (the barline cancels the sharp) |
| `007-bars-3-4` | `time 3/4` ⏎ `tempo 100` ⏎ `melody: D5/4 G4/8 A B C5 \| D5/4 G4 G` | The first two bars of the Minuet in G's melody, in 3/4: a quarter D, four eighths G A B C, then a quarter D and two quarters G. Compare with the published Minuet (its F♯ comes with key signatures, in 0.2) |
| `009a-cello` | `part vc cello` ⏎ `vc: C3/1` | The part is labelled "Cello", with a **bass clef**, and one whole-note C below the staff |
| `010a-blocks` | blocks `1..2` and `3`, one staff | Three bars, C then D then E, as whole notes, with no gap or break between the blocks |

Also look at **two parts** (one violin, one cello); paste this into the playground (section 5):

```
part vn violin
part vc cello
block 1..2 {
  vn: G4/2 A | B/1
  vc: G2/1 | D3/1
}
```

Look for two staves joined by a bracket or brace, treble above bass, bars lined up.

## 4. Hear the music

Play a MIDI file with `open <file>` (macOS opens it in GarageBand or QuickTime), or use the playground's Play button (section 5). Note that **the playground uses one plain tone for every part**; each part's own instrument sound arrives in 0.5 (decision D7). The MIDI files do carry the instruments.

| File | What you should hear |
| --- | --- |
| `target/verify/fixtures/007-bars-3-4/score.mid` | At tempo 100: a long D, then G A B C quickly, then D, G, G. Three beats per bar |
| `target/verify/fixtures/002-accidentals/score.mid` | F♯, F♯ again, G, then B♭ twice, quickly. The second F is **still sharp** |
| `target/verify/fixtures/002c-barline-cancels/score.mid` | F♯ twice, then a whole-note F that is **natural** (lower by a semitone) |
| `target/verify/fixtures/009a-cello/score.mid` | One low C held for two seconds; GarageBand should sound it as a cello |

These files exist after `./verify` has run.

## 5. Try it yourself, in the playground

```bash
cd playground && npm start
```

Open http://127.0.0.1:4173/ in Chrome (it redirects to `/v0.1/`). Stop the server with Ctrl+C. For each scenario, select all in the editor, paste the text, and compare with "Expect". Every score should appear within a second; press **Play** whenever you want to hear it. I ran every source below through the compiler to check the expected messages.

### A. Pieces that should work

**A1. Four notes**
```
melody: C4/4 D E F
```
Expect: four quarter notes C D E F in 4/4, treble clef, labelled "Melody". Play: four even notes, half a second apart (tempo 120).

**A2. Ode to Joy (title and tempo)**
```
title "Ode to Joy"
tempo 108
melody: E4/4 E F G | G F E D | C C D E | E/4. D/8 D/2
```
Expect: the title above the score, four bars, 15 notes. Bar 4 starts with a dotted quarter E followed by an eighth D, then a half note D. Play: the familiar tune, a little slower than A1.

**A3. Accidentals and the barline rule**
```
melody: F#4/4 F G F= | F/1
```
Expect: a sharp on the first F, none on the second, a natural sign on the third F, then none, and in bar 2 a whole note F with no sign. Play: the second note is still F-sharp, and the natural F in bar 1 is lower.

**A4. Double signs**
```
melody: F#4/4 Bb Ebb C##
```
Expect: a sharp, a flat, a double flat and a double sharp, in that order, each printed.

**A5. Dots**
```
melody: C4/4. D/8 E/2 | F/2. G/4 | A/8 B C5 D E F G A | B/2.. C/8
```
Expect: dotted notes show one dot (two dots on the last half note B). The bars are 4/4 and add up. Play: the rhythm swings long-short; the eighths run quickly.

**A6. Short notes**
```
time 2/4
tempo 160
melody: G4/16 A B C5 D E F G | A/2
```
Expect: sixteenth notes (double beams) in 2/4, then a half note. Play: a fast run up, then a long A.

**A7. Compound time**
```
time 6/8
melody: C4/8 D E F G A | B/4. C5/4.
```
Expect: 6/8 on the staff, two bars, the second made of two dotted quarters. Play: a lilting two-beat feel.

**A8. Three-four**
```
time 3/4
melody: C4/4 D E | F/2 G/4 | A/2.
```
Expect: three bars in 3/4, the last a dotted half note.

**A9. Cello**
```
part vc cello
vc: C3/2 G | A/1
```
Expect: the part is labelled "Cello", with a bass clef. Play: low notes (it is a plain tone, not a cello sound).

**A10. Two parts, then the same in two blocks**
```
part vn violin
part vc cello
block 1..2 {
  vn: G4/2 A | B/1
  vc: G2/1 | D3/1
}
```
Expect: two staves, treble above bass, joined, bars lined up. Play: both parts sound together; listen for whether it is too loud. Now replace it with this, which should look **identical**:
```
part vn violin
part vc cello
block 1 {
  vn: G4/2 A
  vc: G2/1
}
block 2 {
  vn: B4/1
  vc: D3/1
}
```

**A11. Three parts**
```
part vn violin
part fl flute
part vc cello
block 1..2 {
  vn: E5/2 D | C/1
  fl: G4/1 | E4/1
  vc: C3/1 | G2/1
}
```
Expect: three staves, three instrument names, lined up.

**A12. The edges of the keyboard**
```
melody: C0/1 | C9/1
```
Expect: a whole note far below the staff (ledger lines) and one far above. It is fine if it looks extreme, and if Play sounds very low then very high (the first may be nearly inaudible).

**A13. A comment**
```
// the first phrase
melody: C4/4 D E F // up four notes
```
Expect: it compiles exactly like A1; comments are ignored.

### B. Mistakes: each should explain itself

For every one, the red panel shows the code, line, column and a message; the last good score stays on screen, dimmed, with "(last good score; fix the problems to update it)". Click the problem to jump to its position. Start from a good score such as A1 so there is a score to dim.

| Paste | Expect |
| --- | --- |
| `melody: C4/4 D E F/2` | **E0402** at 1:18, "bar 1 of melody lasts 5/4; 4/4 is 1/4 shorter" |
| `melody: C4/2 D/4` | **E0401** at 1:9, "bar 1 of melody lasts 3/4; 4/4 needs 1/4 more" |
| `melody: c4/4` | **E0101** "notes use capital letters" |
| `melody: H4/1` | **E0102** "`H` is not a note letter" |
| `melody: C4/3` | **E0103** "`/3` is not a note length" |
| `melody: C10/1` | **E0104** "`C10/1` is not a note" |
| `melody: C4/1 \ D4/1` | **E0105** "`\` is not a note, a name or a number" |
| `melody: C4/1 \| \| D4/1` | **E0403** "bar 2 of melody is empty" |
| `time 3/5` then `melody: C4/1` | **E0204** "`3/5` is not a time signature" |
| `tempo 0` then `melody: C4/1` | **E0205** "tempo 0 is out of range" |
| `part tb tuba` then `tb: C4/1` | **E0305** "`tuba` is not an instrument in 0.1" |
| `part vn violin` then `vn: C4/1` then `vc: C3/1` | **E0307** at 3:1 "there is no part `vc`" |
| `part vn violin`, `part vc cello`, then a block 1 with only a `vn:` line | **E0309** "block 1 has no line for vc" |
| `melody: C4/1` then `melody: D4/1` | **E0310** at 2:1 "melody already has a line in this block" |

### C. Later versions: a clear "arrives in 0.x", not a crash

| Paste | Expect (code E0208) |
| --- | --- |
| `key G` then `melody: F4/1` | "key signatures arrive in 0.2" |
| `melody: C4/2 r/2` | "rests arrive in 0.3" |
| `melody: C4/1~ C4/1` | "ties arrive in 0.4" |
| `melody: [C4 E4 G4]/1` | "chords arrive in 0.5" (twice; known, section 7) |

### D. A hint, not an error

```
melody: B4/2 C | C4/2 C6
```
Expect: it compiles and draws. A grey hint **H0301** at 1:14 says the carried octave makes C4, "a seventh below B4", in case you meant C5. The score still appears, with the C an octave lower than you may expect. Change the second note to `C5` and the hint goes.

### E. The playground itself

1. **Fix a mistake:** from B, edit a bad bar into a good one. The panel clears and the score is bright again.
2. **Share:** press Share ("Link copied"), open a private window and paste the link. Same text, same score. The address has `/v0.1/#` in it. Now type a change: the address bar follows your edits, so reloading never brings back an older version.
3. **Feedback:** press Feedback. Your mail app opens a new message to you, subject "Zhiyin playground feedback", with a link to the piece on screen in the body. Change the text, press Feedback again: the link is for the new text. (Close it without sending.)
4. **What's new:** open it. Every example has a "Try it" button; try at least three. Each loads into the editor and draws.
5. **Typing fast:** type slowly and quickly; the score should follow you without freezing, and a half-typed note should not crash anything, just show a problem.
6. **Empty editor:** delete everything. The placeholder "Type a melody, such as melody: C4/4 D E F" appears, with no error.
7. **Long text:** paste `melody: C4/1 | D4/1 | E4/1 | F4/1 | G4/1 | A4/1 | B4/1 | C5/1 | C5/1 | B4/1 | A4/1 | G4/1 | F4/1 | E4/1 | D4/1 | C4/1`. It should stay quick, and the score should wrap onto several lines.
8. **Look:** switch macOS to dark mode (System Settings, Appearance): the score ink should stay readable. Narrow the browser window, like a phone: the editor, score and panel stay in one column with nothing cut off, and What's new fits the screen.

## 6. Checklist

- [ ] `./verify` ends with PASS and no FAIL lines
- [ ] `./verify --selftest` ends with `PASS: 2/2`
- [ ] The six scores in section 3 look right, as described
- [ ] The two-part score has a treble and a bass staff, lined up
- [ ] The MIDI files in section 4 sound as described
- [ ] Playground A: every piece draws as described and sounds right
- [ ] Playground B: every mistake gives the stated code, and the message is clear to a musician
- [ ] Playground C and D: later-version errors and the hint
- [ ] Playground E: fixing, Share, Feedback, What's new, empty editor, long text
- [ ] The playground looks fine in dark mode and when narrow
- [ ] You looked at a few of the approved snapshots (see below) and they show what the contract says
- [ ] You accept the known limitations in section 7
- [ ] You are comfortable with the Verovio licence (section 7)

**Snapshots.** `tests/snapshots/` has about 120 files; new ones were reviewed as each feature landed. For a spot check, open a few: `tests/snapshots/007-bars-3-4__musicxml.snap` (the score), `tests/snapshots/007-bars-3-4__midi.snap` (the notes as text: key, start and length in ticks, 960 per quarter), and `tests/snapshots/011-E0307__diagnostics.snap` (an error).

## 7. Known limitations (what 0.1 does not do yet)

**By design, arriving in later versions** (each gives a clear "arrives in 0.x" error): key signatures (0.2), rests (0.3), ties (0.4), chords and the two-staff piano (0.5), grace notes (0.6), ornaments (0.7), dynamics, slurs and tempo changes (0.8). Only violin, flute and cello exist; the piano gives an error.

**The playground** is not online yet: deploying it (automatic deploy, a `/v0.x/` path per version, an invite-only login) is the first feature of 0.2 (Q9). Until then it runs on your machine, and share links only work there. It plays one plain tone for every part. The editor is a plain text box, with no colouring or underlines yet.

**Accepted at the evaluation (Q10), not fixed:**

- A few mistakes give two errors, or a first error that names the wrong problem. For example `Melody: C4/1` (capital M) says "`M` is not a note letter", and `[C4 E4]/1` gives two "chords arrive in 0.5" errors.
- Compile time grows with the square of a piece's length: 100 bars take 6 milliseconds, 5,000 bars take about 2 seconds. Fine for the short pieces 0.1 is meant for.
- `approved-by: Marshall` in a commit message is a plain string that anyone could type. This is by design; the protection is the review, not a secret.

**Licence:** the playground draws scores with Verovio, which is **LGPL-3.0**. The playground serves Verovio's own files unmodified, with a notice (`playground/dist/v0.1/verovio/NOTICE.txt`). Please confirm you are comfortable with that before the playground goes public (a 0.2 item).

**Only a person can judge** (the agents can't hear or see well): how the scores look to a musician, how the plain tone sounds and whether it is too loud when parts overlap, whether the "What's new" text is clear, and how the playground feels.

## 8. If something is wrong

Tell Claude what you saw (a screenshot or the exact text helps). Each problem becomes a fixture with an expected result you approve first, then a fix, the same as for the evaluator's findings. The evaluator's full report is in `loops/0.1/EVALUATION.md`, and every question and answer in `loops/0.1/QUESTIONS.md`.
