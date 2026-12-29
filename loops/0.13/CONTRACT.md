# Version 0.13 contract: repeats, endings, the upbeat, and words

**Status: DRAFT, 2026-12-28.** Asked for by Marshall: "start drafting the 0.13 contract". Q1 to Q10 in `QUESTIONS.md` are open; this draft follows their recommendations. The texts of the pieces are written after the answers, because they depend on the spelling. Nothing is built before Gate A.

**Process:** the same loop as 0.1 to 0.12: a contract approved by Marshall (Gate A), one feature per session checked by `./verify`, an independent evaluation, then `VERIFY.md` and Gate B. Scope: "0.13" and "Repeats and endings" of the implementation plan.

## 1. Goal

A piece is written as its edition prints it: each repeated section once, between repeat signs, with its first and second ending, and an upbeat that is no full bar. The sound plays the bars in the order the signs say. Four pieces we have can then lose their workarounds, *Für Elise*, the Nocturne, the Mozart and the *Maple Leaf Rag*, and one new piece ends with *D.C. al Fine*.

**The principle.** Repeats are written on bars, not on notes. The score prints what is written. The sound is exactly that of the same music written out in full. That sentence is also the main test: each fixture has a written-out twin, and the two must give the same sound files.

**What a trial showed (December 28).** A MusicXML file made by hand, in 3/8, with an upbeat, two endings, a repeat sign inside a bar, segno, *Fine*, *D.S. al Fine*, *dolce* and a trill with a wavy line:

- Verovio 6.4.1 draws all of it correctly. No new dependency is needed.
- Verovio also works out the playing order by itself and gives each repeated note a new name, which is not on the page. Spotlight, the line and Highlight must take the order from the compiler and find the printed note.
- music21 plays the repeats in the right order, but not the *D.S.* The oracle therefore works out the order itself.

## 2. In scope

- **Repeat signs** (D1) and **endings** (D2).
- **The upbeat**, and repeat signs inside a bar (D3).
- **Jumps**: segno, coda, *Fine*, *D.C.* and *D.S.* (D4).
- **The order played** (D5) and what holds after a jump (D6).
- **Words** such as *dolce* (D7) and **tempo words** such as *poco rit.* and *Più mosso* (D8).
- **The wavy line** of a long trill (D9); **marcato** and **staccatissimo** (D10).
- **The pieces** (D11) and the **playground** for 0.13 (D12).

## 3. Out of scope (later versions)

Named blocks, `form`, `times`, `transpose` by interval, a repeat played three times or more, and the bar-repeat sign `%` (Q1: a version of their own, right after this one). A repeat inside a repeat; one ending for several passes ("1, 2"); a jump in the middle of a bar; *con repetizione*. A slur inside another slur, or from one block to the next. A dashed line after *rit.*

## 4. Decisions

Every spelling waits for the answer to its question.

| # | Decision | What |
| --- | --- | --- |
| D1 | Repeat signs (Q2) | `\|:` starts a repeated section, `:\|` ends it, and `:\|:` does both. They stand where a barline stands. A `:\|` with no `\|:` before it goes back to the beginning, as in print. They are for everyone, so one staff line may write them and the others a plain `\|`; where two lines write one, it is at the same place |
| D2 | Endings (Q3) | `ending 1 { D/1 :\| } ending 2 { E/1 }`: whole bars in braces, on one line, under a numbered bracket. An ending that is not the last closes with `:\|`. Two endings or more, in order from 1; the section is played once for each |
| D3 | The upbeat (Q4) | `block upbeat { … }`, first in the piece, holds one bar shorter than the time signature. It has no number, so the next bar is bar 1, as editions count. The rules are below |
| D4 | Jumps (Q5) | Words of their own. `segno` and `coda` stand before the first note of a bar. `fine`, `to-coda`, `dc`, `ds`, `dc-al-fine`, `dc-al-coda`, `ds-al-fine` and `ds-al-coda` stand before the barline, and work at the end of their bar. They are for everyone and are written once |
| D5 | The order played | One pure function gives the list of bars played, each with its pass. `score.mid`, `performance.mid`, `zy play`, the playground's times and its marks all use it. After a *D.C.* or *D.S.*, repeats are not taken again, and the last ending is played |
| D6 | After a jump back (Q6) | The dynamic and the tempo are those the place had the first time |
| D7 | Words (Q7) | Text in quotes before a note, `"dolce" C5/4`, prints in italics, below a single staff and between the two of a piano. It changes nothing in the sound |
| D8 | Tempo words (Q7) | `rit "poco rit." { … }` prints those words; `poco` slows half as much as a `rit`, `molto` half as much again, and the same for `accel`. In a bar, `tempo "Più mosso"` is a fifth faster than the tempo before it, `tempo "Meno mosso"` a fifth slower, and `tempo "Tempo I"` is the first tempo again. The hint H0203 says the number |
| D9 | The wavy line (Q8) | A trill on a tied note prints *tr* and a wavy line to the end of the tie. There is nothing to write. A trill on one note prints as now |
| D10 | Two marks (Q9) | `!marcato`, the wedge, is a stronger accent. `!staccatissimo`, the small stroke, is a shorter staccato. Their numbers are below |
| D11 | The pieces (Q10) | Section 6 |
| D12 | Playground | The heading says 0.13 and All syntax has a 0.13 section. The line jumps back with the music, and Spotlight, Follow and Highlight find each printed note on every pass. The player says "Bar 5 of 28, 2nd time", and its slider covers the time played. Play from a clicked place starts on its first pass; a selected part plays once |

**The upbeat and short bars (D3).**

1. A repeat sign may stand inside a bar: `C5/8 r/16 :|: B4/16 C5 D`. The two parts are one bar with one number, and the score draws the sign there.
2. A bar before or after a repeat sign, and the last bar of the piece, may be short. The rule is about what is heard: wherever two bars meet in the order played, a short one and what follows it fill the time signature. If the first ending leads back to an upbeat of an eighth, it is an eighth short.
3. The last bar is full, or short by the length of the upbeat.
4. The message names the join: which bar leads back to which, and how much is missing or too much.
5. The first beat of a bar is where the barline is, so accents, beams and rests in an upbeat are counted from the end of its bar.

**What goes over a repeat sign (D1, D2, D5).**

1. A tie is checked at each place where the music joins, in the order played. A tie before the first ending goes into every ending, so each starts with that pitch. A tie before `:|` goes into the bar after `|:`.
2. A hairpin, slur, tuplet, `8va`, `small`, `rit` or `accel` does not go over a repeat sign, nor into or out of an ending.
3. A pedal that is down at a `:|` comes up there.
4. Accidentals hold in their bar only, as always; a bar cut by a repeat sign is two for this.
5. The performance is that of the written-out piece: `final-rit`, the leading-in of `style romantic` and phrase endings follow what is heard. A bar can sound different on its second pass, because something else follows it.

**The two marks (D10).** On the MIDI scale `!accent` adds 16. `!marcato` adds 24 and sounds for three quarters of the note. `!staccatissimo` sounds for a quarter of the note, where a staccato has half. Both combine with a dynamic as the other marks do.

## 5. Features

| ID | Feature | Fixtures and tests | Depends on |
| --- | --- | --- | --- |
| F108 | Repeat signs and the order played (D1, D5, D6); the oracle works out the order by itself, and compares each fixture with its written-out twin; one selftest case | `086a` to `086e` | none |
| F109 | Endings (D2) | `087a` to `087c` | F108 |
| F110 | The upbeat, and repeat signs inside a bar (D3); one selftest case | `088a` to `088d` | F109 |
| F111 | Jumps (D4); one selftest case | `089a` to `089e` | F109 |
| F112 | The playground follows the order played (D12) | P81 to P84 | F110, F111 |
| F113 | Words and tempo words (D7, D8) | `090a` to `090d` | none |
| F114 | The wavy line (D9), marcato and staccatissimo (D10) | `091a` to `091c` | none |
| F115 | *Für Elise* and the Nocturne as printed | `079a`, `080a` | F110, F113, F114 |
| F116 | Mozart, K. 545, with its repeats | `067a` | F108 |
| F117 | *Maple Leaf Rag* | `092a` | F110 |
| F118 | Tárrega, *Lágrima*, for guitar | `093a` | F111 |
| F119 | `spec/errors.md` has every new code; All syntax and the heading for 0.13 (D12) | P85, P86 | F112 to F118 |

Each new rule also gets one fixture for each mistake it can catch. Its code and message are written with the feature, in the style of `spec/errors.md`, and shown to Marshall before the feature is closed.

## 6. Expected results

"Played" lists the bars in the order they sound; `u` is the upbeat. All are in 4/4 unless they say otherwise. Starts and lengths are in whole notes, from the beginning of the sound.

| Fixture | Source | Played | Score |
| --- | --- | --- | --- |
| 086a a repeat | `melody: \|: C5/4 D E F :\| G/1` | 1 1 2; G5 at 2 | signs around bar 1 |
| 086b from the beginning | `melody: C5/1 \| D :\| E` | 1 2 1 2 3 | one sign, after bar 2 |
| 086c two sections | `melody: \|: C5/1 :\|: D :\|` | 1 1 2 2 | a double sign between them |
| 086d written once | piano, `pno.rh: \|: C5/1 :\| D`, `pno.lh: C3/1 \| D` | 1 1 2, both hands | the signs go through both staves |
| 086e dynamics | `melody: p C5/1 \|: D/1 \| f E :\|` | 1 2 3 2 3; D5 is 52 both times, E5 is 96 | one `p`, one `f` |
| 087a endings | `melody: \|: C5/1 \| ending 1 { D/1 :\| } ending 2 { E/1 }` | 1 2 1 3 | brackets 1 and 2 |
| 087b three | `melody: \|: C5/1 \| ending 1 { D/1 :\| } ending 2 { E/1 :\| } ending 3 { F/1 }` | 1 2 1 3 1 4 | brackets 1, 2 and 3 |
| 087c a tie into both | `melody: \|: C5/1~ \| ending 1 { C/1 :\| } ending 2 { C/2 D }` | 1 2 1 3; C5 0 2, C5 2 3/2, D5 7/2 1/2 | a tie into each ending |
| 088a an upbeat | `time 3/4`, `block upbeat { melody: G4/4 }`, `block 1..2 { melody: C5/2. \| E/2 }` | u 1 2; G4 0 1/4, C5 1/4 3/4, E5 1 1/2 | a short first bar with no number |
| 088b inside a bar | `time 3/8`, `block upbeat { melody: B4/16 C5 D }`, `block 1..4 { melody: E5/4. \| C5/8 r/16 :\|: G4/16 A B \| C5/4. \| C5/8 r/16 :\| }` | u 1 2 (first part), twice; 2 (second part) 3 4, twice; 3 whole notes in all | the double sign inside bar 2 |
| 088c an ending short by the upbeat | `time 3/8`, `block upbeat { melody: E5/8 }`, `block 1..3 { melody: C5/4. \| ending 1 { D5/4 :\| } ending 2 { C5/4. } }` | u 1 2 u 1 3 | the first ending has two eighths |
| 088d a join that does not fit | 088c with `D5/4.` in the first ending | none: an error at the `:\|` | |
| 089a *D.C. al Fine* | `melody: C5/1 \| D fine \| E \| F dc-al-fine` | 1 2 3 4 1 2 | *Fine* after bar 2, *D.C. al Fine* after bar 4 |
| 089b *D.S. al Fine* | `melody: C5/1 \| segno D \| E fine \| F ds-al-fine` | 1 2 3 4 2 3 | the sign over bar 2 |
| 089c a coda | `melody: C5/1 \| D to-coda \| E dc-al-coda \| coda F` | 1 2 3 1 2 4 | *To Coda*, *D.C. al Coda* and the coda sign |
| 089d repeats once | `melody: \|: C5/1 :\| D fine \| E dc-al-fine` | 1 1 2 3 1 2 | |
| 089e the last ending | `melody: \|: C5/1 \| ending 1 { D/1 :\| } ending 2 { E/1 fine } \| F dc-al-fine` | 1 2 1 3 4 1 3 | |
| 090a a word | `melody: "dolce" C5/4 D E F` | 1, as without the word | *dolce* in italics below |
| 090b *poco rit.* | `tempo 60`, `melody: C5/1 \| rit "poco rit." { D/4 E F G } \| C/1` | bar 3 at 50 | *poco rit.* over bar 2 |
| 090c *molto rit.* | 090b with `molto rit.` | bar 3 at 30 | *molto rit.* |
| 090d *Più mosso* | `tempo 100`, `melody: C5/1 \| tempo "Più mosso" D \| tempo "Tempo I" E` | bar 2 at 120, bar 3 at 100, with the hint H0203 | both words above |
| 091a a wavy line | `melody: F5/1!tr~ \| F/1` | as now | *tr* and a line over both bars |
| 091b marcato | `melody: C5/4!marcato D E F` | C5 at 104, 3/16 long | a wedge over C5 |
| 091c staccatissimo | `melody: C5/4!staccatissimo D E F` | C5 at 80, 1/16 long | a stroke over C5 |

### The pieces (F115 to F118)

The texts are written here after the answers to Q1 to Q10, typed or corrected from the same prints as before, and compared by script with an encoding. `expected.notes` is written from the texts and never from the compiler.

| Fixture | Piece | What changes |
| --- | --- | --- |
| 079a | Beethoven, *Für Elise* | The upbeat, and its repeated sections with their endings |
| 080a | Chopin, Nocturne in E flat | The upbeat, so our bar numbers are the edition's; its words, such as *espressivo dolce* and *poco rit.*; marcato and staccatissimo |
| 067a | Mozart, K. 545, first movement | Both halves repeated: 73 bars written, 146 played |
| 092a | Joplin, *Maple Leaf Rag* | New as a fixture; it is in the playground without its repeats. The upbeat, four repeated sections with their first endings, and the first section once more: 145 bars played, the upbeat included |
| 093a | Tárrega, *Lágrima* | New: a short piece for guitar in two voices. Its form, two repeated sections and *D.C. al Fine*, is to be confirmed from a print old enough to be free |

### Playground browser tests

| Test | What it checks |
| --- | --- |
| P81 | On the second pass of a repeat, Spotlight and the line are on the same printed notes again, and the line goes back once |
| P82 | The same with endings, an upbeat and *D.C. al Fine* |
| P83 | A click on a note in a repeated bar plays from its first pass; a selected part plays once |
| P84 | The player says the bar and the pass; the slider's end is the end of the sound; Follow scrolls back with the music |
| P85 | The heading says 0.13; All syntax has a 0.13 section, and every example compiles without an error |
| P86 | Each piece in "Try this music" is drawn to its last bar, and the line gets through all of it |

### Changed expectations

| What | Before | After |
| --- | --- | --- |
| `067a`, `079a`, `080a`: the texts, their expected files and snapshots | repeated sections once; a full bar for the upbeat | as printed (D11) |
| `tools/oracle.py`, `tools/verify.py` | bars sound in the order written | they work out the order played; P81 to P86 are required; three more selftest cases, 30 |
| Core IR invariants on bars | every bar is full, or free | also an upbeat, and short bars where the joins fit (D3) |
| Playground tests that read "Bar 5 of 28" or the heading | one pass; 0.12 | with the pass, where there is one; 0.13 |
| Fixtures and snapshots of E0120, which lists the marks | ten marks | also `!marcato` and `!staccatissimo` (D10) |
| Snapshots of tied trills | *tr* | *tr* and the wavy line (D9) |

`compile(source)` keeps its form. No other approved score or sound changes.

## 7. Done means

F108 to F119 pass `./verify` with evidence; the evaluator's findings are fixed or accepted by Marshall; `VERIFY.md` is written; Marshall finds the scores right, apart from the differences listed, and the performances musical, and approves 0.13 at Gate B in their own words.
