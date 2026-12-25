# Version 0.9 evaluation

2026-12-25, at commit b03888a (last code commit 8c4afcc). `./verify --no-render`: PASS 4822/4822. `./verify --selftest`: PASS 14/14. CI's plain `./verify` on 8c4afcc: PASS 5363/5363, selftest 14/14, read from the log of run 51815296908.

## Summary

The version is not done. The compiler panics on some ordinary typing slips, which 0.8 answered with an error (E01). Two more faults are ones a tester would meet: a dynamic and `!sfz` on one note print on top of each other (E02), and a forgotten brace gives two errors, the first of them misleading (E03). The core is strong: in 10,200 random pieces, a model I wrote from D2 to D12 agreed with the MIDI file on every note, start time and loudness checked; the only differences were the slur lifts in E05. Findings: 1 blocker, 2 major, 5 minor, 3 notes.

| Finding | Severity | What it is |
| --- | --- | --- |
| E01, E02, E03, E04, E05, E06 | blocker, major, major, minor, minor, minor | Defects against the contract or the spec |
| E07 | minor | The help is a defect; the rule behind it is unclear in the contract |
| E08 | minor | The spec and the code disagree |
| E09 | note | Unclear in the contract; Marshall decides |
| E10, E11 | note | Observations: harness gaps, messages |

## How the checks were run

- `./verify --no-render` and `./verify --selftest`, one after the other. The rendering layer ran only in CI.
- Browser tests: a temporary copy of `playground/playwright.config.mjs` with port 4273, deleted afterwards. 71 of 71 passed.
- `python3 tools/protect.py range v0.8.0 HEAD`: exit 0.
- Scratch files are in `/tmp/zy09eval`. The 0.8 compiler was built there from the tag v0.8.0.

To reproduce a finding, save its input as `x.zy`, run `target/debug/zy build x.zy --out <dir>`, and read `diagnostics.json` or `score.mid`.

## Findings

### E01 · blocker · F65 · A mark after a space, followed by a character outside ASCII, panics
**Input:** any one of these.
```
melody: C5/1 !é
melody: C5/1 !forté
melody: C5/1 !accent’
melody: C5/1 -— D
melody: C5/1 'é
```
**Expected:** an error. Contract D15: "**E0120** any mark with a space before it or misspelled". A broken input never panics.
**Observed:** exit 101, no diagnostics: `panicked at crates/zhiyin/src/syntax.rs:3501:9: start byte index 2 is not a char boundary; it is inside 'é'`. The 0.8 compiler gives E0208 or E0105 on the same inputs, so this is a regression. In the playground the compile throws `unreachable`; the score stays in the state `pending`, the old score stays, and no problem is reported. The next good text works again. Curly quotes and dashes come from automatic correction on a Mac or a phone, so a tester can meet this.
**Cause:** `mark_starts` slices `word[at - start..]` before it tests `is_char_boundary`.
**Kind:** code bug.
**Suggested fixture:** `melody: C5/1 !forté`, with one E0120 at 1:14; and random insertion of non-ASCII characters in a test.

### E02 · major · F65, F66 · A dynamic and `!sfz` on the same note print on top of each other
**Input:**
```
melody: f C5/4!sfz D p E!sfz F
```
**Expected:** two signs that can be read. D14: "every sign draws in the right place". D1 and D4 allow both on one note.
**Observed:** `f` and `sfz` are drawn over each other, and so are `p` and `sfz`. In the playground (Verovio 6.4.1) the `f` spans x 671 to 684 and the `sfz` 675 to 695, at the same height. With `mf cresc { C5/2!sfz D }` it is unreadable too. The MusicXML has two `<direction>`s at one place, both `placement="below"`. No check sees this, because the marks are present in the file.
**Kind:** code bug (score). How to separate them is a choice for Marshall.
**Suggested fixture:** the input above, with a browser test that the two `g.dynam` boxes do not overlap.

### E03 · major · F67, F70 · A forgotten brace gives two errors
**Input:**
```
melody: p cresc { C5/4 D E F | f G5/1
melody: C5/4 D E F | rit { E5/4 D C5 B4 | a-tempo C5/1
melody: p cresc C5/4 D E F } | f G5/1
```
(three separate pieces)
**Expected:** one E0220 each. D15: "One error per mistake, no second error after it".
**Observed:** a missing `}` gives E0220 "this `{` is not closed on its line" and also E0219 "a dynamic cannot stand inside a hairpin", or "`a-tempo` cannot stand inside `rit { }`". The E0219 is false, and its help says to write the word after a `}` that is not there. A missing `{` gives E0220 "`cresc` needs braces around its notes" and also E0207 "a line starts with a header item, `block` or a staff name" at the `}`. These are the approved examples with one character removed.
**Kind:** code bug.
**Suggested fixture:** the three inputs, one E0220 each.

### E04 · minor · F65 to F70 · Other single mistakes that give two or more errors
D15, as in E03.

| Input | Errors |
| --- | --- |
| `melody: cresc. { C5/4 D E F }` (also `dim.`) | E0105 "`cresc.` is not a note, a name or a number" and E0206 for the `{`. `rit.` and `accel.` get one good E0220 |
| `melody: C5/2-~ C5/4- D` | E0324 and E0216, both at 1:20 |
| `melody: acciaccatura { cresc { D5 } } C5/1` | E0213 and E0207 |
| `melody: C5/2 tempo Andante D` | E0221 and E0104 |
| `melody: C5/2 tempo: 60 D` | E0221 and two E0206 |
| `melody: (pC5/1)` | E0105 and E0218 "a slur needs two notes or more" |
| `block 1..2 {` ⏎ `melody: (C5/2 D` ⏎ `}` ⏎ `block 3 {` ⏎ `melody: E5/1)` ⏎ `}` | E0303 and E0218 "there is no slur to close here", which is false |

**Kind:** code bug.
**Suggested fixture:** each row with its first error only.

### E05 · minor · F68 · The lift at the end of a slur can be much longer than 1/8 of a second
**Input:**
```
part vn violin
part vc cello
vn: (C5/2 D) | E5/1
vc: tempo 30 C3/2. D/8. tempo 480 E/16 | F3/1
```
**Expected:** D8: "the last note stops early by a quarter of its last written length, at most 1/8 of a second". The D ends at 7.531 s, so it stops no earlier than 7.406 s.
**Observed:** it stops at 7.000 s, a lift of 0.531 s. The cap is worked out with the tempo at the slur's end only, though another tempo or a hold lies inside the lift. A fermata in the other hand does it too: with `tempo 240`, `pno.rh: (C5/2 D/2)` and `pno.lh: C3/2. D/8 E/16!fermata F` the lift is 0.1875 s. In the random pieces it happened in 35 of 10,000, usually by less than 0.1 s.
**Kind:** code bug. `tools/oracle.py` uses the same shortcut, so `./verify` cannot see it (E10). The spec (R30) says a third thing: the lift takes "the tempo where they start".
**Suggested fixture:** the input above, with the D's end in seconds.

### E06 · minor · F65 · A dot of length after the staccato mark is accepted
**Input:** `melody: C5/4'. D/8 E/2`
**Expected:** E0216. D15: "a mark before the length"; D1: "Right after the note and its length".
**Observed:** no error; it plays as `C5/4.'`. The same slip with a line, `C5/4-.`, is E0104, and `C5/4!accent.` is E0120. Related: in `C5/1'é` the message E0104 quotes `C5/1é`, without the mark the person wrote.
**Kind:** code bug.
**Suggested fixture:** the input, with E0216 and help "`C5/4.'`".

### E07 · minor · F69, F70 · After `rit { }`, the help for a tempo before the barline leads to another error
**Input:** `melody: rit { C5/4 D E F } tempo 60 | G5/1` (or `a-tempo` in place of `tempo 60`)
**Expected:** help that can be followed. D11 says "A `tempo` right after the `}` is where it arrives instead". D6 allows a dynamic there ("a barline may stand between"); D11 does not say whether a tempo may stand before the barline.
**Observed:** E0221 with the help "it goes before the note it starts on: `tempo 60 F`". Doing that puts the tempo inside the braces, which is E0221 again, "a new tempo cannot stand inside `rit { }`". `a-tempo` gives E0219 in the same way.
**Kind:** the help is a code bug; the rule is a contract gap.
**Suggested fixture:** either valid, as for dynamics, or help that says "after the barline".

### E08 · minor · F65, F69 · The spec does not match the code in two places
- `melody: C5/2 tempo 1000 D` is E0205. R29 and the E0221 row in `spec/grammar-and-core-ir.md` say a tempo in a bar that is out of range is E0221.
- The spec's `Mark` enum has no `Fermata`, and its `Rest` has no `marks`; D13 and the code have both.

**Kind:** spec gap. The code's behaviour is reasonable.

### E09 · note · F71 · Fermata cases the contract does not settle
- **A note cut at the barline.** `time 3/4` ⏎ `melody: C4/2 D!fermata | r/2`: the D is written as a half, and only its last quarter is doubled, so it lasts 1.5 s, not 2. D12: "The note under it lasts twice as long". D3 says this about staccato only.
- **Fermatas that end at different places under a long note.** `vn: C5/1!fermata | D5/1` with `vc: C3/2!fermata D | E3/1`: the violin's C lasts 5 s where 2 are written. D12: "never more than 2 seconds longer". Each hold alone keeps to the rule.
- **Very short notes at slow tempos.** `tempo 4` with `D/64!fermata` lasts 1.05 s instead of 1.875. This is the limit of MIDI that fixture `054g` records; D12 does not mention it.

### E10 · note · harness · What `./verify` does not see
- `tools/oracle.py` shares no code with the compiler and reads the printed score, so it is a real second reading for notes, loudness and seconds. In `early()` and `holds_of()`, however, it uses the compiler's own choices (the tempo at the end, the rounding), so it would not catch a wrong choice there. E05 is one.
- Nothing checks that printed signs do not collide (E02), and no test feeds characters outside ASCII to the mark reader (E01).
- `expected.tempo` is compared only at the places it lists.
- Three fixtures hold expected results the contract does not list: `051i-both-hands`, `054f-a-quick-grace-note`, `054g-as-long-as-midi-can-wait`. I agree with their numbers, but Marshall has not approved them. `protect.py` allows new files, by design.

### E11 · note · messages · Words a musician would type
`sfz D`, `fp D`, `pppp D`, `C5/1 fermata` and `C5/1 accent` give "`sfz` is not a note", help "notes start with a capital letter A to G". `C5/4^3-` gives a message about fingers and does not say to write `-` before the `^3`. All are single errors and not wrong.

## Checked and held

- **F65 to F71, sound:** 10,200 random pieces (one line, two parts, or a piano) with chords, rests, ties, marks, slurs, dynamics, hairpins, `rit`, `accel`, `a-tempo`, new tempos and fermatas. Notes and starts agreed everywhere (starts to 1 ms). Loudness agreed in all pieces without two hands; I left loudness out of this check for the piano. Seconds were skipped where a hold came near the MIDI limit. With three deliberate errors in my model, it reported differences each time.
- **Score against sound:** 3,200 more random pieces, with grace notes, ornaments, both ornament styles and `:rh` and `:lh`. About 2,600 compiled; the rest were errors my own edits caused. All passed the MusicXML schema. Score and MIDI agreed on notes, lengths, loudness and seconds, except about 80 that my edits made unreadable by putting the same key in both hands (the known limit in section 3). This check uses `tools/oracle.py`, so it is not independent of E10.
- **F66, F67 by hand:** dynamics and hairpins in both hands, for one hand, overlapping, across blocks, at the end of a line, and chained up to `fff` and down to `ppp`.
- **F68 by hand:** slurs that touch, cross hairpins either way, cross barlines, hold rests, and end on ties, partly tied chords, staccato, tenuto and trills.
- **F69 to F71 by hand:** the range 4 to 999, all six beats, bends in a row, clamping, a bend at the start, tempos written in either hand, ornaments and grace notes in bends and holds, and trills that keep their speed under a fermata.
- **H0401:** the suggested ties put each mark on the right half, and compile. Of 65 suggestions in help texts I tried, only fragments that need their context did not stand alone. E07 is a help that compiles alone and fails in its place.
- **Contract tables:** the input of every row of section 6, 048 to 054, equals its fixture, and so do the errors' code, position, message and help. The loudness rows were compared by eye.
- **WebAssembly:** 1,000 new inputs, 776 with a score, byte for byte equal to `zy build`.
- **Robustness:** 160,000 mutated inputs. The only failures were 30 panics, all with a character outside ASCII, as in E01. No E0000, and no score beside an error.
- **Changes since v0.8.0:** the changed fixtures, snapshots, tests and tools are the ones in section 6 and Q8, Q13, Q15 and Q16. The CI workflow and `verify.py` speed change (de47b3b) carries its own approval.
- **Q16:** the change to `spotlight.spec.mjs` is what Marshall approved. It is not weaker: it now asks that a short note stays lit for its written length, as D16 says, and every start is still checked.
- **Page:** I looked at 10 rendered pieces. Apart from E02, the signs were on the right staff and readable.

## Not checked

- How anything sounds. Loudness and timing were read from the MIDI file.
- Spotlight in new pieces of my own; only the existing browser tests, which pass.
- Phone width, share links with 0.9 text, printing, and browsers other than Chromium.
- The plain `./verify` with rendering, locally.

## For Marshall at Gate B

1. **E02:** what should `f` with `!sfz` look like: side by side, or `sfz` above the staff?
2. **E07:** may `tempo` and `a-tempo` stand between the `}` and the barline, as a dynamic may?
3. **E09:** is a note cut at the barline doubled as a whole? Is 3 seconds longer acceptable when two fermatas fall under one note?
4. **E10:** approve the fixtures `051i`, `054f` and `054g`.
5. **Choices the implementer made where the contract is silent.** All seem reasonable to me; please confirm:
   - `tempo 112 "Allegretto"` is an error.
   - A tempo before the first note is an error if the header has one too, and `a-tempo` at the start of the piece is an error.
   - `tempo` and `a-tempo` may stand before a note a tie holds, though a dynamic may not (Q12).
   - A `tempo` or `a-tempo` inside `rit { }` is an error.
   - A `tempo` after a `rit` that is not slower starts suddenly, and the `rit` still goes to two thirds.
   - Grace notes played before the beat keep the old tempo.
   - On a tied note a fermata doubles only the last written note.
   - `cresc { … } ff | p G5/1` is an error (two dynamics in one place), so "grow to `ff`, then suddenly `p`" cannot be written.
6. **By ear and eye:** the eight loudness steps, `!accent` against `!sfz`, the lift of a slur, the shape of `rit`, the length of a fermata, and a dynamic close under a fermata (`pno.rh: f C5/1!fermata` with `pno.lh: p C3/1!fermata`).
