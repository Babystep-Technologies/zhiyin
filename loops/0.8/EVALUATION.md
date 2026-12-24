# Version 0.8 evaluation

2026-12-24, at commit b61a63d (last code commit 30049f0). `./verify --no-render`: PASS 2846/2846. `./verify --selftest`: PASS 12/12. CI's plain `./verify` on 30049f0: PASS 3298/3298, selftest 12/12, read from the log of run 51656911211.

## Summary

The version is close, but not done by the contract's section 7 until the findings are fixed or accepted. What it prints and plays is right: in 16,000 random pieces the MIDI file equalled a separate model I wrote from D3 to D7, with no difference. The faults are around that core. One hint tells a person to write something that does not compile, one contract rule for errors is missed, and several messages are wrong or doubled. Findings: 0 blocking, 2 major, 5 minor, 3 notes. Nothing panicked and nothing gave E0000.

| Finding | Severity | What it is |
| --- | --- | --- |
| E01, E02, E04, E05 | major, major, minor, minor | Defects against the contract |
| E03, E06 | minor | Unclear or silent in the contract; Marshall decides |
| E07 | minor | Older than 0.8 (rule A4), but it now makes D5 disagree with itself |
| E08 to E10 | note | Observations |

## How the checks were run

- `./verify --no-render`, because Marshall's server holds port 4173. It was left running.
- Browser layer: a temporary copy of `playground/playwright.config.mjs` with port 4273, deleted afterwards. 61 of 61 passed, P41 to P46 among them.
- `python3 tools/protect.py range 90d3892 HEAD`: exit 0.
- Scratch files are in `/tmp/zy08eval`. The compiler was `target/debug/zy build`, and the WebAssembly build for the large runs. The old compiler was built from 90d3892, outside the repository.

To reproduce a finding, save its input as `x.zy`, run `target/debug/zy build x.zy --out <dir>` and read `diagnostics.json`.

## Findings

### E01 · major · F61 · The hint for a fingered note that crosses the barline writes the finger twice
**Input:**
```
time 3/4
melody: C4/2 D^3 | r/2
```
**Expected:** H0401's help is the tie to write. `split_hint` says "An ornament or a finger stays on the first note of the tie", and with a written length (`D/2^3`) the help is right: `D/4^3~ | D/4`. So here too it should be `D/4^3~ | D/4`. D2: "Pitch, length, then the ornament and the finger".
**Observed:**
```
H0401 2:14 `D^3` runs past the end of bar 1, so it is split and tied into bar 2
help: write the tie yourself, such as `D^3/4^3~ | D^3/4`
```
That text does not compile: a finger before the length is E0217. `D^3!tr` gives `D^3/4^3!tr~ | D^3/4`, and `D^3:below` gives `D^3:below/4^3:below~ | D^3:below/4`. `D!tr^3` and `D!tr` are right. The input itself compiles, and its score and sound are right.
**Cause:** `split_hint` in `crates/zhiyin/src/resolve.rs` cuts the note's name at `/` and `!`, but not at `^`. It shows whenever the length is carried and the finger comes first.
**Kind:** code bug
**Suggested fixture:** the input above, with the help `D/4^3~ | D/4`.

### E02 · major · F59, F61 · A `~` between two marks is E0104, not E0109, and quotes text nobody wrote
**Input** (each is a whole file):
```
melody: C5/2!tr~^2-3 C5/2
```
```
melody: C5/2^3~!tr C5/2
```
**Expected:** D11: "A `~` before a mark is **E0109**". R24: "E0109 (after the `~`)". The message is "`~` comes last on a note", with the help `C5/2!tr^2-3~`.
**Observed:**
```
E0104 1:9 `C5/2~^2-3` is not a note (help: a note is a letter, then an accidental, …)
E0104 1:9 `C5/2~!tr` is not a note (help: the same)
```
The code is wrong, the column points at the note, and the quoted word is not in the source: the first mark has been taken out of it. A chord does the same: `[C4 E4]/2!tr~!turn [C4 E4]` says "`C/2~!turn` is not a note". So does a second length: `C5/2^1/2 r/2` says "`C5/2/2` is not a note". `C4/2~!tr` and `C4/2~!tr^3`, with the `~` before every mark, are right.
**Cause:** `take_marks` in `syntax.rs` reads marks only up to the first other character, and never looks at a mark after that.
**Kind:** code bug
**Suggested fixture:** the first input, expecting E0109 at 1:16, help "`C5/2!tr^2-3~`".

### E03 · minor · F59 · `!sym` touching a tied chord is refused, with a false message
**Input:**
```
melody: [C4 maj7]/2!sym~ [C4 maj7]
```
**Expected:** D1: "`!sym` and `!nosym` from 0.6 may now touch the chord too …, so every `!` can be written the same way". D2 puts `~` last. Read together, this is valid.
**Observed:** `E0208 1:20 marks and slurs arrive in 0.9`. That is false: `!sym` has existed since 0.6. The same happens with `!nosym~`, with `!tr!nosym~`, and with a `let` name (`tri/2!sym~ tri`). Only the opposite order works: `[C4 maj7]/2~!sym [C4 maj7]`, which for an ornament is the mistake E0109. `[C4 maj7]!sym/1` gives the same false message.
**Kind:** contract unclear (D2 names only the ornament and the finger), plus a message that is wrong either way. 0.7.2 already gave this message for `[C4 maj7]/2 !sym~`.
**Suggested fixture:** the input above, valid with the name Cmaj7 printed, or one error that shows the order Marshall chooses.

### E04 · minor · F59, F61, F62 · Help that does not compile, or changes the music
| Input | Error | Help | What is wrong with it |
| --- | --- | --- | --- |
| `melody: C4/1!tr !turn` | E0120 1:17 | `C4/1!tr!turn` | It is E0216: the note already has an ornament |
| `melody: r!tr/1` | E0216 1:10 | `r/1!tr` | It is E0216: a rest cannot have an ornament. `r^3/1` is handled correctly |
| `melody: r/1 !tr` | E0120 1:13 | `C4/1!tr` | It says "goes right after its note", but there is no note; the real mistake is the rest |
| `melody: C4/2~ !tr C4/2` | E0120 1:15 | `C4/2!tr` | The tie is gone; following it gives two notes |
| `melody: [C4 E4]/1 ^3` | E0217 1:19 | `C4/1^3` | The word before it is a chord, whose fingers go inside. A `let` name and `q` get the same help |
| `melody: C4/1^2 ^3` | E0217 1:16 | `C4/1^3` | The note already has a finger |
| `melody: [C4 maj7]!tr/1` | E0216 1:18 | `[C4 E4]/1!tr` | It shows another chord |

**Expected:** D11 gives E0216 and E0217 a help with "the right order". `C4/1!tr` and `C4/2!tr~` are the contract's own examples: each keeps what the person wrote and compiles.
**Kind:** code bug
**Suggested fixture:** `melody: r!tr/1` expects "a rest cannot have an ornament", with no help; `melody: C4/2~ !tr C4/2` expects the help `C4/2!tr~`.

### E05 · minor · F59, F61 · One mistake with `:` or a space gives two errors
**Input:**
```
melody: C5/2!tr:above r/2
```
**Expected:** D11: "One error per mistake, no second error after it". `:above` is valid after a finger, so a person will try it after an ornament. Signs below the staff are out of scope (section 3), but the mistake should still give one error.
**Observed:**
```
E0206 1:16 `:` is not a note
E0206 1:17 `above` is not a note
```
Neither says that a side belongs only to a finger. Two errors also come from:
- `C4/1^3 :below` and `C4/1^3:below:above`
- `C4/1^ 3` and `C5/2^4- 5 r/2`
- `C5/2!trD5/2` and `C5/2^3D5/2` (no space before the next note)
- `[C4 E4]!sym!tr/1`
- `melody^3: C4/1`

**Kind:** code bug
**Suggested fixture:** the input above, expecting one error at 1:16.

### E06 · minor · F60 · A tied trill strikes a note that the next chord holds
**Input:**
```
melody: [C4 G4~]/2!tr [G4 A4]/2
```
**Expected:** D3: "a trill goes on to the end" of the tied sound. E0506 is "a neighbour note the chord already holds". The contract does not say what happens when the chord the trill is tied into holds it. Its "Known limit" covers only two hands on one key.
**Observed:** no diagnostic. From tick 1920 the chord holds A4 for a half note, while the trill strikes A4 every 320 ticks in the same staff. The MIDI file has two note-ons for key 69 at tick 1920, and its first note-off comes at 2080, so the written A4 stops after 1/12 of a second. No one hand can play it either. `validate_ornament` looks only at the event's own chord.
**Kind:** contract gap
**Suggested fixture:** the input above, with E0506 at the `!tr`, or as it is now if Marshall accepts it as a known limit.

### E07 · minor · before 0.8 (0.5), seen through F59 · After a tie into `q`, a plain letter and an ornament disagree
**Input:**
```
melody: [Bb4 G4]/1~ | q/2 B4/2
```
```
melody: [Bb4 G4]/1~ | q/2 A4/2!prall
```
**Expected:** A4: "the joined note keeps the tied note's alteration, prints no sign, and starts no new alteration for later notes". So the plain B is B natural. D5: the neighbour is "the pitch a plain letter would have if written there", so the two must agree.
**Observed:** the plain B sounds B-flat, and the prall plays B natural. With the chord written out in place of `q`, both are B natural. The ornament is right and the plain letter is wrong. 0.7.2 gives the same B-flat, so this is not a regression. The `q` branch in `resolve.rs` puts its notes in `in_bar` even when a tie holds them; the new `on_page` map does not.
**Kind:** code bug, older than this version. Fixing it changes the sound and the printed sign of existing pieces, so it needs Marshall's word.
**Suggested fixture:** the first input, expecting B4 at 3/2.

### E08 · note · F59 · An ornament in a `let` is E0118, which no document lists
`let tri = [C4 E4]!tr` gives E0118 "a `let` names the notes, not an ornament", with a good help. Neither D11 nor the spec's E0118 row mentions it. Suggested: one phrase in the spec.

### E09 · note · F59 to F62 · What the harness does and does not prove
`tools/oracle.py` imports nothing from the compiler and works from the printed key and signs. I changed correct scores and ran it on them. It caught: a mordent turned into a prall, a sign removed, doubled or moved below, a missing flat before a prall, a wrong finger, a finger on the wrong side, and a wrong finger in a chord. It did not catch `long="yes"` added to a prall, which is another ornament in MusicXML.
Three limits:
- The selftest has one ornament case, a wrong neighbour. Nothing in it proves that a wrong `expected.marks` or a wrong trill count would be caught. My changes show that wrong marks are.
- P42 counts two `g.mordent`, as the contract asks, so it cannot tell a mordent from a prall. `expected.marks` does.
- The random-piece checks reported in `progress.md` are not in the repository, so nobody can run them again. My own runs agree with them.

### E10 · note · F59 · Words a musician may try
`!pralltrill` and `!inverted` give "marks and slurs arrive in 0.9", which sends a person who wants an ornament to the wrong version. `!pralltriller`, `!trillo` and `!gruppetto` are recognised. This is a matter of taste.

## Checked and held

- **F59, F60, the notes played.** My own model of D3 to D7 and R19 to R21, in JavaScript, against the MIDI file. Four runs of 4,000 random two-bar pieces: ten keys from C-flat to C-sharp major, tempos 4 to 999, both `ornaments` styles, lengths from a 64th to a whole note with one and two dots, all six ways to write an accidental, chords, ties, and groups of one to three acciaccaturas on either side. No difference. The first runs differed in about 1% of pieces, all with `ornaments modern` and a tied chord before a grace. There R21 counts the last chord alone ("the event before them"), as 0.7 did, and my model was wrong.
- **Neighbours by hand.** Double sharps and flats; E-sharp, C-flat and F-flat; signs in another octave, from a grace note, from a chord, from a named chord and from `q`; the other hand; the barline; a tie over the barline.
- **The range.** `F9!tr`, `F#9!prall` and `Db0!mordent` play. `G9!prall`, `Gb9!turn`, `C0!turn` and `C#0!mordent` are one E0501 or E0505 each.
- **D3 and E0324.** A tied top note, a tied lower note, `q!tr~`, and a tie into `q!tr`.
- **F61, F62.** 1,498 random pieces with fingers in both hands, in chords, on grace notes and on tied notes: the MIDI file is byte for byte the one without fingers, every finger is printed once, and without the fingers the MusicXML is the same.
- **Nothing from before changed.** 1,498 random pieces without marks give the same score, MIDI file, diagnostics and timeline as a build of 90d3892. In another 40,000 lines of mixed tokens, 131 differ. All 131 contain an unknown mark (`!acc`), and in the five I read only the error messages differ.
- **Broken input.** 60,000 random lines of marks, brackets, Unicode, tabs and CRLF: no panic, no E0000, no score together with an error, no position outside its line.
- **Determinism and WebAssembly.** 120 new pieces, each built twice by `zy` and once by WebAssembly: identical bytes. The new scores I checked (these pieces and one dense piano page) pass the MusicXML 4.0 schema.
- **What Verovio draws.** A three-bar piano page with all four signs in both hands, changes, trill fingers, `:above`, `:below`, chord fingers and grace fingers: each is drawn once, on its own note and on the right side.
- **F63.** In the timeline each ornament is one word for its whole note, also when tied through several words, split at the barline (H0401), or followed by `modern` grace notes. P46 passes.
- **F64.** The 0.8 section matches the contract's text. At 390 pixels wide nothing overflows, and the page reported no errors.
- **Fixtures.** I read every 044 to 047 fixture beside the contract and found no difference. `044m`, `044n` and `044-E0216-chord-name` are additions, and `progress.md` says so.
- **Approvals, 90d3892 to 30049f0.** The changed fixtures and their snapshots are the seven in section 6. The other changed snapshots are the three of Q10, one number each. `spotlight.spec.mjs` is Q11, P7 and both tools are section 6. Each of those commits says `approved-by: Marshall`.

## Not checked

- A plain `./verify` on this machine, because of port 4173. CI's run is the evidence for it.
- How anything sounds, and Spotlight watched in real time with the sound playing. I read the timeline and ran the tests, which hold the clock.
- Programs other than Verovio and music21 (MuseScore, Finale, Sibelius).
- The Mozart, C.P.E. Bach and Clara Schumann bars against their editions; I compared them only with the contract.

## For Marshall at Gate B

1. **E03:** should `[C4 maj7]/2!sym~` be valid? Recommended: yes, so that `~` is always last.
2. **E06:** an error when a tied trill meets its upper note in the next chord, or a known limit?
3. **E07:** fix the plain letter after a tie into `q` now, or in its own change? It alters 0.5 behaviour.
4. **By eye, finger numbers.** They touch or cross the stem in chords and in the left hand (D10 expected this). The order of sign and number also varies: over a trill the number is above the sign, while `D5/4!mordent^2` after grace notes prints the 2 between the sign and the note. Verovio decides this. Sample:
```
tempo 90
key Eb major
part pno piano
pno.rh: C5/4!tr^2-3 [C5^1 E^3 A^5]/4!turn G5/4^4:below!prall acciaccatura { F5^4 E^3 } D5/4!mordent^2 | F#5/2!tr^2-3~ F5/4 [C4^1 E^2 G^3 C5^5]/4 | A4/4!turn B4^1 C5^2!mordent D5!prall
pno.lh: C3/4!tr^1-2 [C3^5 G^1]/4!mordent E3/4^4-5!turn F3/4!prall^3 | [C3^5 E^3 G^1]/2!prall C2/2!tr^5 | E2/4^5 A3/4^1 B2/2^4:above
```
5. **By ear:** very short trills (four notes on a sixteenth), and a trill at `tempo 4` or `tempo 999`.
6. The page heading still says 0.7, as planned until Gate B, while All syntax says "0.8 New in this version".
