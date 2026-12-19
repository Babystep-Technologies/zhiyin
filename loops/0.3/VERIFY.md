# Verify version 0.3 (Gate B)

For Marshall. Work through this top to bottom, about 30 minutes. Tick the boxes in section 7. **Any box left unticked means 0.3 is not done.** When everything is ticked, tell Claude in your own words that you approve 0.3; only then is the version set to 0.3.0 (which also changes the playground heading to 0.3 and its share links to `/v0.3/`).

What 0.3 is: **rests, and friendlier error messages.** `r` is a rest (`r/4` for a quarter rest, `r/8.` for a dotted eighth). `R` is a whole bar of silence in any time signature. A staff you leave out of a block now rests for that block, with a hint, instead of being an error. Many error messages now say how to fix the problem, in your own words.

Setup is the same as for 0.1 (`loops/0.1/VERIFY.md`, section 1). Every command runs from the repository root.

## 1. Run the checks

```bash
./verify
./verify --selftest      # expect: PASS: 4/4 checks
```

Expect **`PASS: 768/768 checks`** (the number may differ by a few if fixtures were added since), with every line above it `PASS`. Layer 8 runs the playground tests **P1 to P5 and P7 to P16**. New this version: P14 (a rest is drawn and is silent in the sound), P15 (a whole-bar rest is drawn and the next note starts after it), P16 (a left-out staff gives the hint and a whole-bar rest). `--selftest` now has two rest cases: it must fail on a wrong rest and on a missing list of rests.

- [ ] `./verify` ends with `PASS` and `--selftest` with `PASS: 4/4`

## 2. See the scores

Layer 7 draws every score but throws the pictures away, so make your own:

```bash
cargo build -q -p zy-cli
for f in 017a-rest 017c-dotted-rest 017d-whole-bar-rest 017e-whole-bar-first 019a-omitted-staff 019b-omitted-two-bars; do
  target/debug/zy build tests/fixtures/$f/input.zy --out target/look/$f >/dev/null &&
  .venv/bin/python -c "import verovio,sys; t=verovio.toolkit(); t.setOptions({'scale':60,'adjustPageHeight':True,'footer':'none'}); t.loadFile(sys.argv[1]); open(sys.argv[2],'w').write(t.renderToSVG(1))" target/look/$f/score.musicxml target/look/$f/score.svg
done
open target/look/*/score.svg
```

| Score | Source | Look for |
| --- | --- | --- |
| `017a-rest` | `melody: C4/4 r D E` | Quarter note, a **quarter rest**, two quarter notes. The bar is full |
| `017c-dotted-rest` | `melody: C4/2 r/4. D/8` | Half note, a **dotted quarter rest** (a rest with a dot beside it), an eighth note. The bar is full |
| `017d-whole-bar-rest` | `time 3/4` ⏎ `melody: C4/4 D E \| R \| F/2.` | Bar 2 is a **whole-bar rest**, drawn **centred** in the bar (the symbol for a whole rest, not three quarter rests) |
| `017e-whole-bar-first` | `melody: R \| C4/1` | A whole-bar rest in bar 1, then a whole note |
| `019a-omitted-staff` | violin has `C4/1`; the cello line is left out | **Two staves.** The cello's bar is a whole-bar rest |
| `019b-omitted-two-bars` | the same in 3/4 over two bars | The cello has a whole-bar rest in **each** bar |

Judge by eye: do the rests look like the rests in a printed score, and is the whole-bar rest centred and easy to read?

- [ ] Every rest looks right in every row

## 3. Hear the music

`open target/verify/fixtures/<name>/score.mid` after `./verify` has run (GarageBand or QuickTime).

| File | What you should hear |
| --- | --- |
| `017a-rest` | C, **a quarter of silence**, D, E (the silence is as long as one note) |
| `017d-whole-bar-rest` | C D E, then **a whole silent bar**, then a long F |
| `019a-omitted-staff` | Only the violin; the cello is silent |

- [ ] The silences are the right length

## 4. Try it yourself, in the playground

```bash
cd playground && npm start
```

Open http://127.0.0.1:4173/ in Chrome (it redirects to `/v0.2/` and the heading says 0.2 until the version is set to 0.3.0). Stop the server with Ctrl+C. Paste each text into the editor and compare with "Expect".

**A. Should work**

```
melody: C4/4 r D E
```
Expect: three notes and a rest. Play: C, silence, D, E.

```
time 3/4
melody: C4/4 D E | R | F/2.
```
Expect: a whole-bar rest in bar 2; the F starts after a silent bar when you press Play.

```
time 6/8
melody: R | C4/4. D/8 E F
```
Expect: bar 1 is a whole-bar rest in 6/8 too.

```
part vn violin
part vc cello
block 1 {
  vn: C4/1
}
```
Expect: two staves, the cello's bar a whole-bar rest, and **one hint** in the problems panel: "block 1 has no line for vc, so vc rests", help "write `vc: R` to rest on purpose". The score is still drawn (a hint does not stop it).

```
part vn violin
part vc cello
block 1 {
  vn: C4/1
  vc: R
}
```
Expect: the same score and **no hint** (you wrote the silence yourself).

Then press **What's new**: a "0.3" section sits above 0.2 with three entries (Rests, Whole-bar rest, A staff left out); press **Try it** on each and the example loads and draws. In 0.1's "Blocks" entry the text now says a part left out of a block rests, with a hint.

**B. Mistakes: each should explain itself**

Paste each text and check the code, the position (line:column), the message and the help. The help is what you should be able to act on.

| Paste | Expect |
| --- | --- |
| `melody: C4/4 r4/4 D E` | **E0107** 1:14 "a rest has no octave", help "write `r/4`" |
| `melody: C4/4 R/1` | **E0108** 1:14 "`R` rests a whole bar and takes no length", help "write `R`, or `r/1` for a rest of one whole note" |
| `melody: C4/4 R D E` | **E0404** 1:14 "`R` must be alone in its bar", help "give it a bar of its own with `\|`, or write a rest of one length, such as `r/4`" |
| `melody: C4/1 \| \| D4/1` | **E0403** 1:16 "bar 2 of melody is empty", help "write `R` for a bar of silence" |
| `melody: r D4/4 E F G` | **E0301** 1:9 "the first rest of a staff line needs a length", help "write `r/4`" |
| `melody: r/4 D E F` | **E0301** 1:13 "the first note of a staff line needs an octave", help "write the octave after the letter, such as `D4`" |
| `melody: C/4 D E F` | **E0301** 1:9 "the first note of a staff line needs an octave" (the length **is** written, so it no longer says "and a length") |
| `melody: C4/4 D E \| F G A B` | **E0401** 1:9 "bar 1 of melody lasts 3/4; 4/4 needs 1/4 more", help "add a quarter note of silence, such as `r/4`" |
| `melody: C4/4 D E F G` | **E0402** 1:20 "bar 1 of melody lasts 5/4; 4/4 is 1/4 shorter", help "shorten the bar by a quarter note, or end it earlier with `\|`" |
| `melody: C4/4 r. D E` | **E0105** 1:14 "`r.` is not a note, a name or a number", help "write `r/4.` for a dotted quarter rest" |
| `melody: C4/4 rest D E` | **E0206** 1:14 "`rest` is not a note", help "write `r` for a rest, or `r/4` for a quarter rest" |
| `melody: R4` | **E0102** 1:9 "`R4` is not a rest", help "write `R` for a whole-bar rest, or `r/4` for a quarter rest" |
| `melody: C4/4 _/4 D E` | **E0208** 1:14 "hidden rests arrive in 1.1", help "write `r/4` for a rest the score draws" |
| `part vn violin` ⏎ `part vc cello` ⏎ `block 1 {` ⏎ `}` | **E0309** 3:1 "block 1 has no lines", help "give the block a line, such as `vn: R`" (an empty block stays an error, as you decided in Q1) |
| `part vn violin` ⏎ `part vc cello` ⏎ `block 1..3 {` ⏎ `  vn: C4/1 \| D \| E` ⏎ `  vc: R` ⏎ `}` | **E0303** 3:7 "block 1..3 has 3 bars; vc has 1", help "write one `R` for each bar of vc, separated by `\|`" |
| `part vc tuba` | **E0305** 1:9 "`tuba` is not an instrument Zhiyin knows" (no version number), help "use violin, flute or cello" |

For every one, the red panel shows the code, line, column, message and help, and the last good score stays on screen, dimmed. (A hint such as H0302 is shown in blue, not red, and the score stays current, not dimmed.) **Judge the wording:** would these messages help you fix the mistake? Tell Claude which read badly or fussy. The full audit, with what was applied, is `loops/0.3/MESSAGES.md`.

**C. The share link:** press Share, open the link in a private window: same text, same score. Edit after Share: the address bar follows your edit.

## 5. What the independent evaluator found

`loops/0.3/EVALUATION.md`: no blocker or major finding. About 150 hand-written inputs and a 3,000-input fuzz produced no crash, and the WebAssembly output matched the command line byte for byte. Eleven findings (seven minor, four notes) were handled as you decided:

- **Fixed (F29):** E01 (the "add silence" help now always adds up exactly; for a few tiny amounts that cannot be written it gives the amount alone), E02, E03, E04, E05, E06, E07 (P7 now requires the 0.3 entries and the selftest has rest cases), E09 (spec R7), E11.
- **Moved to 0.4 by you:** **E08**: the MIDI file stops at the last note, so a rest at the very end is not heard (`melody: C4/4 D E r` sounds 1.5 s; the score is 2 s). The fix, ending the sound at the last bar, goes in the 0.4 contract.
- **E10:** the playground heading and share links say 0.2 until you approve; then Claude sets 0.3.0 in the same commit.

Tell Claude if you want any of these treated differently.

- [ ] I accept the evaluator's findings as handled (or I have told Claude to change them)

## 6. Things outside the language

- The Verovio (LGPL) notice is served in the build; confirming it is part of your own deploy task.
- The playground goes live only when you tag the version and your deploy runs; no tag is made until you ask.
- `loops/0.3/MESSAGES.md` lists message rewrites that were **not** chosen (M14: the leap hint's wording; M15: no change needed). They stay as they are unless you say otherwise.

## 7. Gate B checklist

- [ ] `./verify` and `--selftest` pass (section 1)
- [ ] Rests look right (section 2)
- [ ] Silences are the right length (section 3)
- [ ] Playground scenarios behave as described (section 4A)
- [ ] Error messages and help lines are acceptable, or I have said which to reword (section 4B)
- [ ] The evaluator's findings are accepted (section 5)

When every box is ticked, say in the conversation that you approve 0.3. Claude then sets the version to 0.3.0, runs `./verify` again, commits and pushes. A `v0.3.0` tag (which triggers your deploy) is made only if you ask for it.
