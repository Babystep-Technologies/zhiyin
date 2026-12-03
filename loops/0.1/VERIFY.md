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

Open http://127.0.0.1:4173/ in Chrome (it redirects to `/v0.1/`). Stop the server with Ctrl+C.

1. **Type** `melody: C4/4 D E F`. The score should appear within a second. Press **Play** and hear four notes, half a second apart.
2. **Make an error:** add `/2` to the last note (`F/2`). A red panel should show **E0402 "bar 1 of melody lasts 5/4; 4/4 is 1/4 shorter"**, with its line and column, and the score should stay on screen, dimmed. Click the problem: the cursor jumps there.
3. **Fix it** by deleting the `/2`. The panel clears and the score is bright again.
4. **Share:** press Share ("Link copied"), open a private window and paste the link. The same text and score should appear. The address has `/v0.1/#` in it.
5. **Feedback:** press Feedback. Your mail app should open a new message to you, subject "Zhiyin playground feedback", with a link in the body. (Close it without sending.)
6. **What's new:** open it. Every example has a "Try it" button; try three. Each should load into the editor and draw.
7. **More mistakes**, each should give a clear message with a code and a help line: `melody: c4/4` (lowercase note), `melody: C4/3` (bad length), `time 3/5`, `melody: C4/1 | | D4/1` (empty bar), `part tb tuba`.
8. **Later versions:** `melody: C4/2 r/2` should say "rests arrive in 0.3", not just fail.
9. **Look** at it in dark mode (System Settings, Appearance) and with the browser window made narrow, like a phone.

## 6. Checklist

- [ ] `./verify` ends with PASS and no FAIL lines
- [ ] `./verify --selftest` ends with `PASS: 2/2`
- [ ] The six scores in section 3 look right, as described
- [ ] The two-part score has a treble and a bass staff, lined up
- [ ] The MIDI files in section 4 sound as described
- [ ] Playground: typing, errors, fixing, Play (steps 1 to 3)
- [ ] Playground: Share and Feedback (steps 4 and 5)
- [ ] Playground: What's new and "Try it" (step 6)
- [ ] The error messages in step 7 are clear to a musician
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
