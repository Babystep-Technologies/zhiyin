# Version 0.10 evaluation

2026-12-25, at commit 3388758 (last code commit 13bfc29). `./verify`: PASS 6773/6773, run here with rendering and browser tests. `./verify --selftest`: PASS 16/16.

## Summary

F73 to F81 do what the contract says: I found no wrong note, length, loudness or time in the performance, no crash, and no change to the written sound or the score of older pieces. The one serious fault is in Highlight, which is outside the contract: on a note that has one grace note before it, it marks the wrong word (E01). I would fix that before the version goes out. Findings: 0 blockers, 1 major, 3 minor, 5 notes.

| Finding | Severity | What it is | New in 0.10? |
| --- | --- | --- | --- |
| E01 | major | Highlight marks the word before, on a note with one grace note | Yes; the cause is older |
| E02 | minor | `ff` and `p` still touch after a very short last note | Yes |
| E03 | minor | `zy build piece.zy` is in the spec and does not exist | Older; its row was edited in 0.10 |
| E04 | minor | An edit during a drag in the score throws an error | Yes |
| E05 | note | The gap of a note that shares its time with grace notes | Yes |
| E06 | note | A `rit` that ends where the last two bars begin is followed by a second slowing down | Yes |
| E07 | note | Tempos 4 and 5 do not slow to three quarters | Yes |
| E08 | note | Text put in by a program, line by line, freezes the page | Yes |
| E09 | note | What `./verify` does not see | Partly |

## How the checks were run

- `./verify` and `./verify --selftest`, one after the other.
- My own model of D6 to D11, written from the contract in Python. It works from the piece I generated, not from the compiler's output or `tools/oracle.py`. It takes two things from `score.mid`: the written lengths, and the loudness of notes under a slur. The 0.9 evaluation checked that file.
- The 0.9 compiler and playground, built from the tag `v0.9.0`.
- Browser checks in Chromium against the preview on port 4174.
- Scratch files are in `/tmp/eval010`.

To reproduce a compiler finding, save the input as `x.zy` and run `target/debug/zy build x.zy --out <dir>`.

## Findings

### E01 · major · playground (Highlight) · A note with one grace note is linked to the wrong word
**Input:** `melody: C4/4 acciaccatura { D4 } E4 F4 G4`. Click the E in the score, or select `E4` in the source.
**Expected:** the E and the word `E4` belong together. The project's own test says so: "ties and grace notes: each printed note has its own word".
**Observed:** a click on the E marks `C4/4`, and the cursor goes there, so typing goes on in the wrong place. Selecting `E4` lights nothing. Selecting `C4/4` lights the C and the E. Chords are affected too: `C4/4 acciaccatura { D4 } [E4 G4] r/2`. In 75 sources, most of them random pieces with grace notes, 59 had at least one wrong link. In 60 random pieces without grace notes there was none, in 3134 notes.
**When it does not happen:** at the start of a bar, with an appoggiatura, or with two grace notes in the case I tried (`{ D4 F4 } E4/2.`). The existing test uses two grace notes, so it passes.
**Cause:** Verovio plays a single acciaccatura inside a bar a little before the beat. `printedNotes` in `spotlight.mjs` then moves the main note back to where the grace note began (0.94 instead of 1), which is inside the word before.
**Older effect of the same cause:** Spotlight lights the E a few hundredths of a second early. `printedNotes` was only moved in 0.10, so 0.9 does this too. It is hard to see.
**Kind:** code bug.
**Suggested test:** the input above, clicking each note, and the same with `[E4 G4]`.

### E02 · minor · F74 · After a very short last note the two dynamics still run together
**Input:** `melody: p cresc { C5/2 D/4 E/8 F/16 G/32 F } fff | ppp G5/1`
**Expected:** two signs that can be read. D3 moves the first one earlier because "at the barline itself Verovio prints the two on top of each other".
**Observed:** it prints `fffppp` as one word; the boxes overlap by 5 pixels. With a last note of 1/64, `fff` and `mp` overlap by 4. After a sixteenth or longer they are apart. The code does what D3 says: three quarters of a very short note is too little room.
**Kind:** contract gap. A smallest distance would solve it.
**Suggested fixture:** the input above, with a browser test that the two boxes do not overlap.

### E03 · minor · F75 · `zy build piece.zy` does not exist
**Input:** `zy build piece.zy`
**Expected:** `spec/cli.md`: "Same as `zy piece.zy`".
**Observed:** the usage text and exit 2. Only `zy build <input> --out <dir>` works. 0.10 built `zy piece.zy` and rewrote this row, but did not build the command. The rows `--score` and `--sound` were already in the spec, also marked "0.x".
**Kind:** spec and code disagree. Build it, or give the row a later version.
**Suggested test:** in `crates/zy-cli/tests/beside.rs`, both commands write the same files.

### E04 · minor · playground (Highlight) · The text changes during a drag in the score
**Steps:** start drawing a rectangle over the notes, change the text to one with fewer notes while the button is held, wait until the new score is drawn, and move on.
**Observed:** `TypeError: Cannot read properties of undefined (reading 'from')` at each movement, because the drag still uses the notes of the old score. Letting go ends it, and the page works again. I changed the text with a script; a person would have to type while dragging, so it is rare.
**Kind:** code bug.

### E05 · note · F75 · How large is the gap beside a grace note?
D6 and the spec say a quarter of the note's "last written length". When grace notes take part of that note's time, the code takes a quarter of what is left. With `melody: appoggiatura { D4/8 } C4/4 C r/2` the first C is written as a quarter and sounds from 1/8; its gap is 1/32, not 1/16. If grace notes before the beat take the whole last piece of a tie, there is no gap at all. This sounds reasonable, and 0.9 does the same at the end of a slur, but the text does not say it.

### E06 · note · F79 · Two slowings in a row
`melody: C4/1 | C | C | C | C | rit { C } | C | C`: the `rit` takes the tempo to 80, then the final ritard takes it from 80 to 60. This follows D10 exactly, since the `rit` is over when the last two bars begin, and `progress.md` lists it for Gate B. But a writer who put a `rit` near the end has probably decided the ending already.

### E07 · note · F79 · The slowest tempos
At `tempo 4` the piece does not slow down, and at `tempo 5` it goes to 4, because MIDI cannot say a slower tempo. The spec says "exactly three quarters". One sentence in the spec would settle it.

### E08 · note · playground (colours, line numbers) · Text inserted line by line
An ordinary paste of 100 blocks (300 lines) takes about 0.4 s until the new score is there, as in 0.9. But when a program inserts the text with the browser's `insertText`, the browser reports each line as an edit of its own, and the colours and line numbers are redrawn for each one: 5 s for 100 blocks, 25 s for 200, and more than 25 s for 300. In 0.9 the same took 0.08, 0.2 and 0.5 s. Playwright's `fill` works this way, so a browser test with a long text can time out. I only suspect that some dictation tools and browser extensions do it too. Redrawing once per frame would solve it.

### E09 · note · harness · What `./verify` does not see
- `tools/oracle.py` shares no code with the compiler and works from the printed score, so it is a real second calculation of D6 to D11. As in 0.9 it makes the same choices where the contract is silent (E05), so it cannot question them.
- The Highlight test for grace notes has only a pair of grace notes (E01).
- Nothing checks that dynamics do not collide after short notes (E02).
- `check_sound_wav` in `tools/verify.py` falls back to the written lengths if `performance.json` is missing or short. Another layer (`5-performance`) would fail first, so this hides nothing today.

## Checked and held

- **All five rules together:** 3,700 random pieces of 3 to 12 bars (one line, guitar, violin with cello, piano), in five time signatures and at tempos from 30 to 300, with ties over barlines, chords, slurs, marks, grace notes in both styles, dynamics for one or both hands, silent bars, new tempos, `rit` and fermatas. My model agreed with `performance.mid` on every note checked:
  - Starts equal the written ones, in ticks.
  - Loudness is exact.
  - Gaps are exact, or within 2.6 ms where the limit of 1/8 s falls inside a `rit`.
  - Every bar lasts as long as written, outside the ritard, to 0.4 ms.
  - The ritard is right to 2 ms.
  - About half of the pieces slowed at the end; the others did not, each for a reason D10 gives.
  - Left out: piano notes whose key the other hand plays at the same time (the known limit), and the exact gap beside grace notes (only its limits were checked, E05).
- **Nothing broken in the sound:** no empty or negative length, no loudness outside the limits, and no overlap on one key that the written sound does not have too.
- **Older pieces:** for 2,208 of these pieces (all without a guitar) `score.mid`, `score.musicxml` and `ir.json` are byte for byte those of 0.9.
- **Ornaments:** 1,500 more pieces with trills, turns, mordents and pralls at tempos 4 to 999, on notes from 1/64 to a tied whole. They fill the shortened note without holes, and each main note is as loud as its pitch says.
- **Gap by hand:** partly tied chords, tenuto on a tie, staccato at the end of a tie, a fermata, accents, 1/64 notes at tempo 999, repeated notes.
- **Left hand by hand:** silent right-hand bars, notes tied over the barline in either hand, `p:lh` and back again, hairpins for one hand or both, different hairpins that overlap, a missing hand.
- **Ritard by hand:** 7, 8 and 9 bars, `tempo`, `rit`, `accel`, `a-tempo` and fermatas in and just before the last two bars, in either part, on rests, and on tied notes; silent last bars; `time 1/64`. The time signature cannot change inside a piece in this version (E0201), so there was nothing to test there.
- **Two dynamics after a hairpin:** 30 cases by hand, over blocks and block ranges, for one hand and both, chained hairpins, the wrong direction, three dynamics, ties, slurs, grace notes, `tempo` and `rit` in the same place. Each gives the right loudness or one clear error.
- **Guitar:** sounding pitch, the 8 below the clef, two guitars, the ends of the MIDI range, chords, fingers, `gt.rh`, and wrong names. Each mistake gives one error.
- **Command line:** `zy piece.zy` equals `performance.mid`, and with `--written` it equals `score.mid`. With an error it writes nothing and keeps the old files; an empty piece and a missing file are reported.
- **WebAssembly:** 800 new pieces, both sound files and the score, byte for byte equal to `zy build`; the tempos Spotlight follows equal those of `performance.mid`.
- **Robustness:** 1.8 million mutated texts, with emoji, accents and long dashes. No panic, no E0000, no score beside an error.
- **Contract tables:** the inputs of section 6 equal the fixtures, compared by a script; the expected results by eye (060a wholly by eye).
- **Approvals:** the only older tests, expectations and snapshots that changed since v0.9.0 are E0305's help (section 6) and one Spotlight test (Q13). The tools changed as section 6, Q10 and Q11 say. Checking fixtures in processes (6c2b4b8) is not in the contract; its commit carries its own approval. `tools/protect.py` accepts the whole range.
- **Highlight, apart from E01:** chords, named chords and `q`, ties, both hands, emoji and accents before the notes, a drag, an error and back, an edit, a new tune, narrow and wide windows, day and night, the switch, a click while the music plays, and 300 bars (selecting takes under a second).
- **Colours and line numbers:** the layers have the same text and height as the editor for long lines, long words, tabs, emoji and Chinese text.
- **All syntax:** the 0.10 section has the contract's words, and all 47 examples compile. **Spotlight** changes notes at the performance's times in the Minuet's first bar and at the end of eight bars.
- **Spec:** apart from E03, E05 and E07 it says what the program does.
- **Private data:** no personal email address or phone number in the repository's files. The commit messages since v0.9.0 have only the tool's own no-reply address.

## Not checked

- How anything sounds. Loudness and timing were read from the MIDI files.
- Browsers other than Chromium, real touch screens, screen readers.
- Phone width in new cases of my own; the existing browser tests pass.

## For Marshall at Gate B

1. **E01:** I recommend fixing it before 0.10 goes out.
2. **E02:** should the two dynamics keep a smallest distance after very short notes?
3. **E05:** is the gap a quarter of the written note, or of what the grace notes leave?
4. **E06:** should a `rit` that ends just before the last two bars also switch the final ritard off?
5. **By ear:** the gap at a quarter of the note, the left hand 8 steps softer when it has the tune, the size of duration contrast, and the final ritard on short 8-bar pieces.
