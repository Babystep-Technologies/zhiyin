# Version 0.12 contract: Für Elise and the Nocturne in E flat

**Status: DRAFT of 2026-12-27, waiting for Marshall's answers (`QUESTIONS.md`, Q1 to Q11).** Nothing here is approved. When the questions are answered, the full texts of the two pieces join section 6, and then Gate A decides on the whole.

**Process:** the same loop as 0.1 to 0.11: a contract approved by Marshall (Gate A), one feature per session checked by `./verify`, an independent evaluation, then `VERIFY.md` and Gate B. Scope: "0.12" of the implementation plan.

## 1. Goal

Two complete pieces, Beethoven's *Für Elise* (WoO 59) and Chopin's Nocturne in E flat (Op. 9 No. 2), look like a printed edition and sound played. The version adds the notation they need and little else.

**What reading both scores showed (December 27).** The plan names tuplets, two voices, pedal, runs and free bars. The two scores also use four things no version had listed: `8va`, changes of clef, small notes that end a trill, and a turn with accidentals of its own.

| | Für Elise | Nocturne |
| --- | --- | --- |
| Triplets | five bars of sixteenths | bars 16 and 24 |
| Other tuplets | no | 4 in the time of 3 (bar 18), 8 in the time of 6 (bar 29) |
| Two voices in one hand | no | left hand, bars 31 and 33 |
| Pedal | yes | in nearly every bar |
| A bar in free time, with small notes | no | bar 32 |
| `8va` | the top of the arpeggios | bars 30 to 32 |
| Clef changes in the left hand | yes | bars 32 and 34 |
| Notes that end a trill | no | bars 7, 15 and 23 |
| A turn with its own accidentals | no | bar 2 |

**What a trial showed (December 27).** A MusicXML file made by hand with all of these is drawn correctly by our engraver, Verovio 6.4.1, and our synthesizer already follows the pedal. No new dependency is needed.

## 2. In scope

- **Tuplets** (D1) and **runs** (D2).
- **Two voices on a staff** (D3), with the **hidden rest** `_` (D4).
- **Pedal** (D5).
- **Free bars** (D6) and **small notes** (D7).
- **`8va`** (D8) and **clef changes** (D9).
- **Notes that end a trill** (D10) and **ornaments with their own accidentals** (D11).
- **The two pieces** (D12) and the **playground** for 0.12 (D13).

## 3. Out of scope (later versions)

Repeat signs, first and second endings, D.C., D.S. and coda, and with them the upbeat: Marshall, 2026-12-27, "keep it in 0.13". So each repeated section of *Für Elise* is written once, and both pieces start with a full bar that begins with rests. Words such as *dolce* and *poco rubato* (0.13). Also: more than two voices on a staff; voices that cross from one hand's staff to the other; a slur inside another slur, or from one block to the next; the marcato sign (a wedge) and the staccatissimo stroke, which the Nocturne has in a few places (Q9); half pedal and the soft pedal; the wavy line of a long trill (Q10); a cresc. printed as a word; fingers, which in both editions are the editor's.

## 4. Decisions

Every spelling below is a proposal; the question that decides it is named.

| # | Decision | Proposal |
| --- | --- | --- |
| D1 | Tuplets (Q1) | `triplet { C5/8 D E }` is three in the time of two. Any other: `tuplet 5:4 { … }`, five in the time of four, the two numbers musicians say. The lengths inside are the printed ones, and carry in and out as usual. The rules are below |
| D2 | Runs (Q2) | `run 3/8 { E5 F G A … }`: the notes share the stated span evenly. No lengths inside: the compiler chooses the printed one, and prints the count. For runs whose number fits nothing |
| D3 | Two voices (Q3) | One line for each: `pno.lh.1:` is the upper voice, stems up, `pno.lh.2:` the lower, stems down. On a part with one staff, `melody.1:` and `melody.2:`. A block has `pno.lh:` or both numbered lines. Two voices at most |
| D4 | Hidden rests | `_` is silent and prints nothing; its length works as that of `r` does, carrying included. A bar in which one voice has only `_` prints like a bar with one voice. Only on a numbered line or in a free bar, where the Nocturne has one |
| D5 | Pedal (Q4) | `ped` presses the pedal and `*` lifts it, the two printed signs, each a word of its own before the note where it happens; `*` may also stand before a barline or at the end of the line. A `ped` while the pedal is down is a change: up and down again. Either hand may write it; it is for the whole piano |
| D6 | Free bars (Q5) | `block 32 free { … }`: its bars need not fill the time signature. The staves may differ in length; the bar is as long as the longest, and the last note of a shorter one sounds until then |
| D7 | Small notes (Q5) | `small { … }` prints its notes at the size of grace notes. They have their full length, unlike grace notes |
| D8 | `8va` (Q6) | `8va { … }` prints the notes an octave lower under the usual dashed line, and `8vb { … }` an octave higher. The text always names the notes that sound. The braces close on their line; two `8va` that meet where one block ends and the next begins print as one |
| D9 | Clefs (Q6) | `clef treble` or `clef bass`, before a note, holds on that staff until the next one. The notes in the text do not change |
| D10 | The end of a trill (Q7) | `F5/4.!tr trill-end { E5 F }`: one to four small notes that end it. They sound as fast as the trill, inside the note's own length, and the next note is on time |
| D11 | Ornaments with accidentals (Q8) | `C5/4!turn[Db B=]`: the note above, then the note below, printed as signs over and under the turn. `!tr[Eb]`, `!prall[Eb]` and `!mordent[B=]` take one. They must be the neighbouring letters |
| D12 | The two pieces (Q9) | Section 6. Notes, lengths, ornaments, small notes, slurs, dynamics, hairpins and pedal are the edition's; fingers are left out. As in 0.11, encodings are only compared with, not copied |
| D13 | Playground | The heading says 0.12, All syntax gains a 0.12 section, and both pieces join "Try this music". Highlight, Spotlight, the line and Follow work with every new sign |

**Tuplets (D1).**

1. Braces with notes of one written length may hold several groups: `triplet { A3/16 C4 E A C5 E D C B4 }` is three triplets, each with its number. With mixed lengths, one pair of braces is one group: `triplet { G5/4 F/8 }`.
2. The group must add up: three (or a multiple) of a written length for a triplet. If not, the message names what is missing, in lengths.
3. Rests, chords, ties, marks, ornaments, dynamics and grace notes work inside. A group stays inside one bar. Tuplets do not hold tuplets.
4. Each group has its own beam. It prints its number, and a bracket when no beam joins all its notes. Positions are exact fractions; only the MIDI file rounds, down to whole ticks, and no gap or overlap comes of it.

**Runs (D2).** The printed length is the one with which the notes, played as written, would take at least the span and less than twice it: 11 notes in `3/4` are eighths with an 11. A run whose notes fit exactly prints no number. 2 to 64 notes, no rests; a chord counts as one.

**Voices (D3).**

1. Each line reads by itself: its own running octave and length, `q`, ties, slurs and marks. Accidentals: Q3b.
2. Dynamics, hairpins and `clef` belong to the staff and are written on line 1, where `_` can carry them: `p _/4`.
3. A key that both voices strike at one moment sounds once, as long as the longer note.
4. The voices of a hand are equally loud. A melody that a pianist would bring out waits for the performance release (0.17).

**Pedal (D5).** While it is down, every note of the part goes on sounding until the pedal comes up. The MIDI file says so with the usual pedal message (64), so other players follow it too. At one moment the order is: old notes end, pedal up, pedal down, new notes. A pedal still down at the end of the piece comes up there. Only for the piano.

## 5. Features

| ID | Feature | Fixtures and tests | Depends on |
| --- | --- | --- | --- |
| F92 | Tuplets (D1); the oracle reads them by itself; one selftest case | `070a` to `070h` | none |
| F93 | Runs (D2) | `071a` to `071c` | F92 |
| F94 | Two voices and hidden rests (D3, D4); one selftest case | `072a` to `072h` | none |
| F95 | Pedal (D5); the listening check knows it; one selftest case | `073a` to `073e` | none |
| F96 | Free bars (D6) | `074a` to `074c` | F94 |
| F97 | Small notes (D7) | `075a`, `075b` | F96 |
| F98 | `8va` and clefs (D8, D9) | `076a` to `076e` | none |
| F99 | The end of a trill (D10) | `077a` to `077c` | none |
| F100 | Ornaments with accidentals (D11) | `078a` to `078d` | none |
| F101 | Für Elise | `079a` | F92, F95, F98 |
| F102 | The Nocturne | `080a` | F93 to F100 |
| F103 | `spec/errors.md` has every new code; the playground for 0.12 (D13) | P73 to P80 | F101, F102 |

Each new rule also gets one fixture for each mistake it can catch. Their messages join section 6 with the answers, because the words depend on the spelling.

## 6. Expected results (draft)

Starts count from the beginning of the piece, in whole notes. All are in 4/4 unless they say otherwise.

| Fixture | Source | Notes (start, length) | Score |
| --- | --- | --- | --- |
| 070a triplet | `melody: triplet { C5/8 D E } F/4 G/2` | C5 0 1/12; D5 1/12 1/12; E5 1/6 1/12; F5 1/4 1/4; G5 1/2 1/2 | a beam over three, a 3 |
| 070b mixed lengths | `melody: triplet { G5/4 F/8 } E/4 D/2` | G5 0 1/6; F5 1/6 1/12; E5 1/4 1/4; D5 1/2 1/2 | a bracket with a 3 |
| 070c several groups | `time 3/8`, `melody: triplet { A3/16 C4 E A C5 E D C B4 }` | nine notes, 1/24 each | three beams of three, a 3 on each |
| 070d four in three | `time 3/8`, `melody: tuplet 4:3 { E5/8 E E E }` | 0, 3/32, 3/16, 9/32; 3/32 each | a 4 |
| 070e a rest and a chord | `melody: triplet { r/8 [C5 E] G } C/4 D/2` | C5 and E5 1/12 1/12; G5 1/6 1/12; C5 1/4 1/4; D5 1/2 1/2 | rest under the bracket |
| 070f a tie out | `melody: triplet { C5/8 D E~ } E/4 F/2` | C5 0 1/12; D5 1/12 1/12; E5 1/6 1/3; F5 1/2 1/2 | the tie |
| 070g length carried out | `melody: triplet { C5/8 D E } F G A B C6 D` | after the triplet six notes of 1/8, from 1/4 | plain eighths |
| 070h too short | `melody: triplet { C5/8 D } E/4 F/2` | an error at the `}` | |
| 071a eleven | `time 3/4`, `melody: run 3/4 { C5 D E F G A B C6 D E F }` | eleven notes, 3/44 each | eighths, an 11 |
| 071b that fits | `melody: run 1/4 { C5 D E F } G/4 A/2` | four of 1/16; G5 1/4 1/4; A5 1/2 1/2 | sixteenths, no number |
| 071c over the left hand | piano, `pno.rh: run 1/2 { C6 B5 A G F } E/2`, `pno.lh: C3/4 D E F` | rh five of 1/10, E5 1/2 1/2; lh four of 1/4 | eighths, a 5 |
| 072a two voices | `melody.1: G5/2 F`, `melody.2: C5/4 D E F` | G5 0 1/2; F5 1/2 1/2; C5, D5, E5, F5, 1/4 each | stems up and down |
| 072b left hand | piano, `pno.rh: G5/1`, `pno.lh.1: _/8 Bb3/4 Bb/8 G/2`, `pno.lh.2: Eb2/2 C` | Bb3 1/8 1/4; Bb3 3/8 1/8; G3 1/2 1/2; Eb2 0 1/2; C2 1/2 1/2; G5 0 1 | nothing at the hidden rest |
| 072c one key twice | `melody.1: E5/2 D`, `melody.2: E5/4 C D/2` | sound: E5 0 1/2; C5 1/4 1/4; D5 1/2 1/2 | both notes printed |
| 072d one voice for a bar | `melody.1: C5/1 \| G5/2 F`, `melody.2: _/1 \| C5` | C5 0 1; G5 1 1/2; F5 3/2 1/2; C5 1 1 | bar 1 as with one voice |
| 073a pedal | piano, `pno.rh: r/1`, `pno.lh: ped C3/4 E G * C4` | C3, E3 and G3 sound until 3/4; C4 3/4 1/4 | Ped. under C3, the star under C4 |
| 073b a change | piano, `pno.rh: r/1`, `pno.lh: ped C3/2 ped G2/2 *` | C3 ends at 1/2, G2 at 1 | Ped., star, Ped., star |
| 073c both hands | piano, `pno.rh: ped C5/4 E G C6 *`, `pno.lh: C3/1` | every note sounds until 1 | one pair of signs, below the left hand |
| 074a free bar | `block 1 free {`, `melody: C5/4 D E F G A` | six quarters | one bar, no message |
| 074b staves differ | piano, free, `pno.rh: C5/4 D E F G A`, `pno.lh: C3/2` | C3 sounds until 3/2 | a half note |
| 075a small | `melody: C5/2 small { D/8 E F G }` | four eighths from 1/2 | the four in the small size |
| 076a 8va | `melody: C6/4 8va { D7 E } C6` | D7 and E7 as written | D and E an octave lower, a dashed line over them |
| 076b clef | piano, `pno.rh: r/1`, `pno.lh: C3/4 clef treble E5 D clef bass C3` | as written | a treble clef before E5, a bass clef before C3 |
| 077a end of a trill | `tempo 60`, `melody: F5/2!tr trill-end { E5 F } G/2` | the trill, then E5 and F5 at its speed; G5 at 1/2 | two small notes after the F |
| 078a a turn | `tempo 60`, `melody: C5/1!turn[Db B=]` | Db5, C5, B4, C5 | a flat above the sign, a natural below |

**079a and 080a, the two pieces.** Their full texts come here after the questions, checked against the print note by note, with every difference listed. Two samples of how they would read, not final:

```
// Für Elise, the arpeggios (time 3/8)
pno.rh: pp triplet { A3/16 C4 E A C5 E D C B4 } | triplet { A4 C5 E A C6 E D C B5 }
```

```
// The Nocturne (time 12/8, E flat major): bar 1 of the left hand, half of it, and the figure of bar 18
pno.lh: ped Eb2/8' [G3 Eb4] * [Bb3 Eb4 G4] ped Eb3' [Ab3 D4] * [Cb4 D Ab] …
pno.rh: tuplet 4:3 { Eb5/8' Eb' Eb' Eb' } …
```

### Changed expectations

| What | Before | After |
| --- | --- | --- |
| `003c`, `012-length-leading-zero`, `036-E0103-chord-length` | "tuplets arrive in 0.12" | a help line that shows `triplet { }` |
| `018-E0208-hidden`, `020-E0208-hidden-length` | "hidden rests arrive in 0.12" | `_` is for a staff with two voices |
| Core IR invariants 1, 2 and 3 | one voice; written lengths; a bar is full | for each voice; a tuplet's sounding lengths; a free bar has its own length |
| `tools/oracle.py`, `tools/verify.py` | one voice, no pedal | read all of the above by themselves; three more selftest cases, 22 |
| `spec/grammar-and-core-ir.md`, `spec/errors.md` | up to 0.11 | R34 onward, the new codes, A5 (Q3b) |

No other approved score or sound changes, unless Q11 says yes.

## 7. Done means

F92 to F103 pass `./verify` with evidence; the evaluator's findings are fixed or accepted by Marshall; `VERIFY.md` is written; Marshall finds both scores right against the editions, apart from the differences listed, and the performances musical, and approves 0.12 at Gate B in their own words.
