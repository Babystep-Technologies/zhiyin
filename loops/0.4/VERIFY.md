# Verify version 0.4 (Gate B)

For Marshall. Work through this top to bottom, about 30 minutes. Tick the boxes in section 8. **Any box left unticked means 0.4 is not done.** When everything is ticked, tell Claude in your own words that you approve 0.4; only then is the version set to 0.4.0 (which also changes the playground heading to 0.4 and its share links to `/v0.4/`).

What 0.4 is: **ties, a note that splits itself at the barline, sound that lasts as long as the score, and `zy render`.** `~` right after a note ties it to the next note of the same pitch (`C4/2~ C/2` is one sound of a whole note). A note held across a barline works (`D/2~ | D/4`). A note that runs past the end of its bar is split and tied for you, with a hint. The MIDI file now ends where the score ends, so a rest at the end is heard. `zy render` draws a score as SVG.

Setup is the same as for 0.1 (`loops/0.1/VERIFY.md`, section 1), plus the `verovio` program on your PATH (it is built into `~/.local/bin` on this Mac; add `export PATH="$HOME/.local/bin:$PATH"`). Every command runs from the repository root. Port 4173 must be free.

## 1. Run the checks

```bash
./verify
./verify --selftest      # expect: PASS: 6/6 checks
```

Expect **`PASS: 973/973 checks`** (it may differ by a few if fixtures were added since), with every line above it `PASS`. New this version: layer 5 joins tied notes and checks the MIDI ends with the score; layer 7 also runs `zy render` on two fixtures; layer 8 runs **P1 to P5 and P7 to P21** (P17 to P21 are new). `--selftest` now also tampers with a tied score on purpose (a different pitch, a printed sign) and must catch both.

- [ ] `./verify` ends with `PASS` and `--selftest` with `PASS: 6/6`

## 2. See the scores (in the playground)

Start the playground as in section 4 and paste each text into the editor. Judge by eye: does each tie look like a tie in a printed score (a curve above or below, not crossing other notes), and is each reminder sign placed and sized right?

| Paste | Look for |
| --- | --- |
| `melody: C4/4 D/2~ D/4` | A quarter C, then a **half D tied to a quarter D** with a curve between them |
| `time 3/4` ⏎ `melody: C4/4 D/2~ \| D/4 E F` | The D's tie **crosses the barline** and curves clearly |
| `melody: F#4/1~ \| F/1` | A sharp on the first F only; the second, tied F has **no sign** |
| `melody: C4/2 F#/2~ \| F/2 F/2` | Bar 2: the tied F-sharp has no sign; the **second F has a natural in parentheses** |
| `key G major` ⏎ `melody: F=4/1~ \| F/1` | The natural sign on the first F only; the second F is natural too, with no sign (the key would make it sharp, the tie keeps it natural) |
| `key G major` ⏎ `melody: F4/1~ \| F/1` | Both Fs are F-sharp from the key; **no signs at all** |
| `time 3/4` ⏎ `melody: C4/4 D/2. \| E/2` | A **half D in bar 1 tied to a quarter D in bar 2**, then E; one blue hint |
| `melody: C4/4. D/1 \| E/2 F/8` | Three D pieces joined by **two ties**: a half and an eighth in bar 1, a dotted quarter in bar 2 |
| `melody: C4/4 F#/1 \| G/2 A/4` | A sharp on the F in bar 1; a **dotted half tied to a quarter**; no sign on the held piece |
| `melody: C4/1~ \| C/1~ \| C/1~ \| C/1` | One note held over **four bars**: three ties, none crossing another note |
| `part vn violin` ⏎ `part vc cello` ⏎ `block 1..2 {` ⏎ `  vn: C5/1~ \| C/2 D` ⏎ `  vc: C3/2~ C/2 \| G2/1` ⏎ `}` | Two staves, a tie in each, one above the other: the curves must not collide |
| `melody: C4/1~ \| C/1 \| D/1~ \| D/1 \| E/1~ \| E/1 \| F/1~ \| F/1 \| G/1~ \| G/1 \| A/1~ \| A/1 \| B/1~ \| B/1 \| C5/1~ \| C/1` | A long line: look at a tie that falls **at the end of a system** (the line break). It should continue sensibly on the next line |

- [ ] Every tie and reminder looks right in every row

## 3. Hear the music

Press **Play** in the playground for each text below, or `open target/verify/fixtures/<name>/score.mid` after `./verify` has run (GarageBand or QuickTime).

| File | What you should hear |
| --- | --- |
| `021a-tie-in-bar` | C, then **one long D** (three quarters), not D twice |
| `021b-tie-across-barline` | C, **one long D held through the barline**, then E, F |
| `023a-trailing-rest` | C D E, then **a quarter of silence before the file ends** (about 2.0 seconds in all) |
| `024a-split-at-barline` | C, **one long D**, E: the split sounds like one note |

- [ ] Held notes sound as one note, and the silence at the end is heard

## 4. Try it yourself, in the playground

```bash
cd playground && npm start
```

Open http://127.0.0.1:4173/ in Chrome (the heading says 0.3 until the version is set to 0.4.0). Stop the server with Ctrl+C when done. Paste each text into the editor and compare with "Expect".

**A. Should work**

```
melody: C4/2~ C/2
```
Expect: two notes joined by a tie. Play: one long C.

```
time 3/4
melody: C4/4 D/2~ | D/4 E F
```
Expect: five notes, one tie across the barline. Play: C, a long D, E, F.

```
melody: F#4/1~ | F/1
```
Expect: sharp in bar 1 only; no sign on the second F.

```
time 3/4
melody: C4/4 D/2. | E/2
```
Expect: four notes, one tie across the barline, and **one blue hint** (H0401): "`D/2.` runs past the end of bar 1, so it is split and tied into bar 2", help "write the tie yourself, such as `D/2~ | D/4`". The score is current (not dimmed).

```
melody: C4/4 D E r
```
Expect: three notes and a rest. Press Play: the button stays on for the full 2 seconds, including the last silent quarter.

Then press **What's new**: a "0.4" section sits above 0.3 with four entries (Tie, A tie across a barline, A sign through a tie, A note that runs past the barline); press **Try it** on each. Read the wording: is it clear to a musician?

**B. Mistakes: each should explain itself**

Paste each text and check the code, the position (line:column), the message and the help.

| Paste | Expect |
| --- | --- |
| `melody: C4/2 ~ C/2` | **E0109** 1:14 "a tie goes right after its note", help "write `~` with no space, such as `C4/2~`" |
| `melody: C4/2 ~C/2` | **E0109** 1:14, the same message and help |
| `melody: C4/2~C/2` | **E0109** 1:13 "`C4/2~C/2` runs two notes together", help "put a space after the `~`, such as `C4/2~ C/2`" |
| `melody: C4~/2 C/2` | **E0109** 1:11 "a tie goes at the end of its note", help "write `C4/2~`" |
| `melody: C4/2~~ C/2` | **E0109** 1:14 "a note can be tied only once", help "remove the extra `~`" |
| `melody: C4/4 r~ D E` | **E0109** 1:15 "a rest cannot be tied", help "remove the `~`, or write one longer rest, such as `r/2`" |
| `melody: R~` | **E0109** 1:10 "a rest cannot be tied", help "remove the `~`" |
| `melody: C4/4 D E F~` | **E0313** 1:19 "the tie after `F` has no note to join", help "remove the `~`, or write the note it joins" |
| `melody: C4/2~ r/2` | **E0313** 1:13 "the tie after `C4/2` has no note to join" |
| `melody: C4/2~ D/2` | **E0503** 1:15 "`D4` is not the same pitch as the `C4` it is tied to", help "tie notes of one pitch, or remove the `~` to play two notes" |
| `melody: C#4/2~ Db/2` | **E0503** 1:16 "`Db4` is spelled differently from the `C#4` it is tied to", help "write it as `C#`, the way the tied note is spelled" |
| `time 3/4` ⏎ `melody: C4/4 D/2.` | **E0402** 2:14 "bar 1 of melody lasts 1 whole note; 3/4 is 1/4 shorter" (the last bar has no next bar to take the rest) |
| `time 3/4` ⏎ `melody: C4/4 D/2. \| E/4` | **E0401** 2:21 "bar 2 of melody lasts 1/2; 3/4 needs 1/4 more" (the held quarter and the E are only half a bar) |
| `time 2/4` ⏎ `melody: C4/1. \| D/2` | **E0402** 2:9 (the note would run past two barlines) |

For every error, the red panel shows the code, line, column, message and help, and the last good score stays on screen, dimmed. **Judge the wording:** would these help you fix the mistake? Tell Claude which read badly or fussy.

**C. The share link:** press Share, open the link in a private window: same text, same score.

- [ ] Playground scenarios behave as described (4A) and the messages are acceptable (4B)

## 5. `zy render`

```bash
export PATH="$HOME/.local/bin:$PATH"
cargo run -q -p zy-cli -- render tests/fixtures/021a-tie-in-bar/input.zy --out /tmp/r     # exits 0; /tmp/r/score.svg
cargo run -q -p zy-cli -- render tests/fixtures/022-E0503-pitch/input.zy --out /tmp/r     # prints E0503, exits 1, and removes the old score.svg
PATH=/usr/bin:/bin ./target/debug/zy render tests/fixtures/021a-tie-in-bar/input.zy --out /tmp/r2   # without verovio: says so, exits 2
```

Expect the three results in the comments. It draws SVG only; PDF is for a later version.

- [ ] `zy render` behaves as described

## 6. What the independent evaluator found

`loops/0.4/EVALUATION.md`: no blocker, 1 major, 6 minor, 8 notes; about 8,000 generated pieces and 4,500 token-soup inputs gave no crash, every score was valid and score and MIDI agreed, and the WebAssembly output matched the command line byte for byte on 511 inputs. You said "fix all": **fixed** are E01 (the oracle now checks tied pieces; two selftests prove it), E02 and E03 (every misplaced `~` is one E0109), E04, E05, E06, E07, E09 (rule A4) and E12. **Left as they are:** E08 (diagnostics listed in a few cases after later bar errors), E10 (the `r/1~` help names `r/2`), E14 (the command line prints no help line), E15 (compile time grows with the square of the number of bars; 8,000 bars take about 6 seconds in a debug build).

- [ ] I accept the evaluator's findings as handled (or I have told Claude to change them)

## 7. Things outside the language

- **CI:** `.github/workflows/verify.yml` now builds the `verovio` program from source for the main-branch job. It has never run on GitHub's Ubuntu runner, so its first run may fail and need a fix. Check the Actions tab after the push.
- **Licence:** `zy render` runs the separate `verovio` program (LGPL) rather than building it in, so the `zy` binary does not contain Verovio. The playground still serves Verovio with its notice; confirming that notice is part of your own deploy task.
- The playground goes live only when you tag the version and your deploy runs; no tag is made until you ask.
- Ties between blocks wait for `form` (1.2), with the rule you approved: a tie is checked at each join in the order the music is played. Until then a tie at the end of a block is E0313.

## 8. Gate B checklist

- [ ] `./verify` and `--selftest` pass (section 1)
- [ ] Ties and reminders look right (section 2)
- [ ] Held notes and the final silence sound right (section 3)
- [ ] Playground scenarios and error messages are acceptable (section 4)
- [ ] `zy render` behaves as described (section 5)
- [ ] The evaluator's findings are accepted (section 6)

When every box is ticked, say in the conversation that you approve 0.4. Claude then sets the version to 0.4.0, runs `./verify` again, commits and pushes. A `v0.4.0` tag (which triggers your deploy) is made only if you ask for it.
