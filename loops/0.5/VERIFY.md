# Verify version 0.5 (Gate B)

For Marshall. Work through this top to bottom, about 40 minutes. Tick the boxes. **Any box left unticked means 0.5 is not done.** When everything is ticked, tell Claude in your own words that you approve 0.5; only then is the version set to 0.5.0 (which also changes the playground heading to 0.5 and its share links to `/v0.5/`).

What 0.5 is: **the piano, chords, and real instrument sound.** `part pno piano` gives a grand staff (`pno.rh`, `pno.lh`). `[C4 E4 G4]/2` is a chord, `q` repeats the last chord, `~` ties chords and ties a note to a chord. A pitch without an octave takes the octave of the pitch before it, in a chord or out: **the running octave**. Play and `zy play` now sound like the instrument (piano, violin, flute, cello) from a SoundFont, GeneralUser GS (32 MB, downloaded once).

Setup as in `loops/0.1/VERIFY.md` section 1, plus `verovio` on your PATH (`export PATH="$HOME/.local/bin:$PATH"`). Run commands from the repository root. Port 4173 must be free.

## 1. Run the checks

```bash
./verify
./verify --selftest      # expect: PASS: 9/9 checks
```

Expect **`PASS: 1351/1351 checks`** (a few more or fewer if fixtures changed since), every line `PASS`. New this version: layer 5b listens to the sound of every fixture with notes (notes are heard, rests are quiet); layer 7b runs `zy play`; layer 10 checks the WebAssembly synthesizer against `zy play`; layer 8 runs **P1 to P5 and P7 to P29**. The first run downloads the SoundFont (32 MB) into `~/.cache/zhiyin/` and checks its SHA-256.

- [ ] `./verify` ends with `PASS` and `--selftest` with `PASS: 9/9`

## 2. See the scores (playground)

Start it as in section 4. Paste each text. Judge by eye as you would a printed score.

| Paste | Look for |
| --- | --- |
| `part pno piano` ⏎ `pno.rh: C5/2 E5` ⏎ `pno.lh: C3/1` | A **grand staff**: brace, treble and bass clef; right hand on top, left hand below, notes on the right staff |
| `part pno piano` ⏎ `pno.rh: C5/1 \| D5/1` ⏎ `pno.lh: C3/1 \| G2/1` | Two bars, barlines lined up across both staves |
| `melody: [C4 E4 G4]/2 [D4 F4 A4]/2` | Two **triads**, noteheads stacked on one stem |
| `melody: [C4 E4 G4]/2 [D F A]/2` | The second chord is the **same D, F, A**: octaves carried |
| `melody: [F#4 A4]/2 [F=4 C5]/2` | The sharp on the first F; a **natural beside the second F** |
| `melody: [C4 E4 G4]/4 q q q` | Four identical chords |
| `melody: [C4~ E4]/2 [C4 F4]/2` | A tie on the **C only**, curve clear of the E and F |
| `melody: [C4 E4]/2~ q` | **Both** pitches tied (two curves) |
| `melody: C4/2~ [C4 E4]/2` | A note tied into a chord that has its C |
| `melody: [C4 E4]/4 q~ q q` | Tie from the second chord into the third, none from the first |

- [ ] Every score looks right

## 3. Hear it (playground and `zy play`)

Press **Play** in the playground on each text. The **first Play** shows "Loading sounds (32 MB)…" on the button, then plays; later Plays start straight away.

| Text | What you should hear |
| --- | --- |
| `part pno piano` ⏎ `pno.rh: C5/2 E5` ⏎ `pno.lh: C3/1` | **A piano**, two notes over a low C |
| `part vn violin` ⏎ `part vc cello` ⏎ `block 1 {` ⏎ `  vn: G4/4 A B C5` ⏎ `  vc: C3/2 G2` ⏎ `}` | **A violin and a cello**, not a piano and not beeps |
| `melody: [C4 E4]/2~ q` | One C and E held a whole note (no second strike) |
| `melody: C4/4 r D E` | The rest is **silent** |

```bash
./target/debug/zy play tests/fixtures/032a-play-wav/input.zy                      # plays C D E F through your speakers
./target/debug/zy play tests/fixtures/032a-play-wav/input.zy --out /tmp/a.wav     # writes a 3.0 second WAV, plays nothing
./target/debug/zy play tests/fixtures/032c-play-errors/input.zy ; echo $?         # prints E0401, no sound, exit 1
./target/debug/zy play tests/fixtures/032d-play-no-sound/input.zy --soundfont /no/such.sf2 ; echo $?   # says it is not found, exit 2
```

- [ ] The piano sounds like a piano, the violin and cello like themselves, the held chord holds, the rest is silent, and `zy play` plays aloud

## 4. Try it yourself (playground)

```bash
cd playground && npm start
```

Open http://127.0.0.1:4173/ in Chrome (the heading says 0.4 until the version is set). Stop with Ctrl+C.

**A. Should work**

```
part pno piano
pno.rh: C5/2 E5
pno.lh: C3/1
```
Expect: grand staff, three notes, no problems.

```
melody: [C4 E4 G4]/2 [D F A]/2
```
Expect: two triads; the second is D F A above the first.

```
melody: [C4 E4 G4]/4 q q q
```
Expect: four triads.

Then press **What's new**: a "0.5" section above 0.4 with five items (Piano, Chords, q repeats the chord, Ties with chords, **Sound**); press **Try it** on each. Is the wording clear to a musician?

**B. Mistakes: each should explain itself**

| Paste | Expect |
| --- | --- |
| `part pno piano` ⏎ `pno: C4/1` | **E0314** 2:1 "`pno` is a piano with two staves, so its line names one of them", help "write `pno.rh:` for the right hand or `pno.lh:` for the left" |
| `part pno piano` ⏎ `pno.rh: C4/1` ⏎ `pno.ll: C3/1` | **E0315** 3:1 "`pno.ll` is not a staff of the piano", help "use `pno.rh` or `pno.lh`" |
| `part pno piano` ⏎ `block 1 {` ⏎ `  pno.lh: C3/1` ⏎ `}` | A blue **hint H0302** 2:1 "block 1 has no line for pno.rh, so pno.rh rests" |
| `melody: [C4 E4 G4` | **E0110** 1:9 "the chord opened here is not closed", help "write `]` after the last pitch, such as `G4]`" |
| `melody: [C4/4 E4]/4 D E F` | **E0111** 1:10 "`C4/4` has a length, but a chord has one length, after the `]`" |
| `melody: []/1` | **E0112** 1:9 "a chord needs at least one note" |
| `melody: [C4 E4 C4]/1` | **E0504** 1:16 "`C4` is written twice in one chord", help "write it once" |
| `melody: [F#4 F=4]/1` | **E0504** 1:14 "`F=4` is on the same line or space as the `F#4` in this chord" |
| `melody: q/1` | **E0317** 1:9 "`q` repeats the chord before it, and there is none" |
| `melody: C4/4 q D E F` | **E0317** 1:14 (a single note is not a chord) |
| `melody: [C4 E4]/2~ r/2` | **E0313** 1:18 "the tie after `[C4 E4]/2` has no note to join" |
| `melody: C4/2~ [D4 E4]/2` | **E0503** 1:15 "`C4` is tied, but the next chord has no `C4`" |
| `melody: C4/1 !tr` | **E0208** 1:14 "ornaments arrive in 0.8" |

For every error the red panel shows code, line, column, message and help, and the last good score stays on screen dimmed. **Judge the wording.** Tell Claude which read badly.

**C. Sound edge cases.** Press Play, then Stop, then Play again: the second Play must not show "Loading". Press **Share** and open the link in a private window: same text, same score.

- [ ] Scenarios behave (4A), messages are acceptable (4B), 4C works

## 5. What the independent evaluator found

`loops/0.5/EVALUATION.md`: no blocker, **1 major, 6 minor, 4 notes**; nothing panicked on any input (100,000 brackets, a 5,000-pitch chord, 3,000 bars of chords). **Fixed:** E01, a tie into `q` (`[C4 E4]/2~ q`) was wrongly E0313; three fixtures added (`030d` to `030f`). **Waiting for your decision (`QUESTIONS.md` Q5):** E03 an empty file in `zy play` (say "nothing to play"?), E06 `--out` equal to the input file (refuse?), E11 `zy --version` and `zy help`. **Minor, fixable if you say so:** E02, E04, E05, E07 (messages only). **Notes:** E08 the listening check measures loudness only, so it cannot tell instruments or pitches apart (you do that by ear in section 3); E09 the temporary WAV name is predictable; E10 `spec/` and `NOTICE` are not protected by `tools/protect.py`.

- [ ] I accept the findings as handled, or I have told Claude what to change

## 6. Things outside the language

- The deploy workflow now builds the synthesizer and publishes the SoundFont once for all versions; **it has not run on GitHub** (a `v*` tag runs it). The CI SoundFont cache step has not run either.
- A real network download of the SoundFont was checked on this Mac with an empty cache and passes; the playground downloads our own copy, not the author's link.
- The licence note is in the footer and in `NOTICE`.

- [ ] I accept these as known

## 7. Approval

When every box is ticked, tell Claude you approve 0.5. Claude then sets 0.5.0 (heading, `/v0.5/` links). No tag is made unless you ask.
