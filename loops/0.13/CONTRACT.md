# Version 0.13 contract: repeats, endings, the upbeat, and words

**Status: APPROVED by Marshall at Gate A on 2026-12-28** ("approve the 0.13 contract, start with repeat signs"). Asked for by Marshall: "start drafting the 0.13 contract". Q1 to Q10 in `QUESTIONS.md` are answered: Marshall, 2026-12-28, "approve all recommendations, write the full texts of the pieces". The texts are in section 6.

**Process:** the same loop as 0.1 to 0.12: a contract approved by Marshall (Gate A), one feature per session checked by `./verify`, an independent evaluation, then `VERIFY.md` and Gate B. Scope: "0.13" and "Repeats and endings" of the implementation plan.

## 1. Goal

A piece is written as its edition prints it: each repeated section once, between repeat signs, with its first and second ending, and an upbeat that is no full bar. The sound plays the bars in the order the signs say. Four pieces we have can then lose their workarounds, *Für Elise*, the Nocturne, the Mozart and the *Maple Leaf Rag*, and one new piece, Tárrega's *Lágrima*, ends with *D.C. al Fine*.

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

Named blocks, `form`, `times`, `transpose` by interval, a repeat played three times or more, and the bar-repeat sign `%` (Q1: they are 0.14, and each later version moves up by one). A repeat inside a repeat; one ending for several passes ("1, 2"); a jump in the middle of a bar; *con repetizione*. A slur inside another slur, or from one block to the next. A dashed line after *rit.*

## 4. Decisions

| # | Decision | What |
| --- | --- | --- |
| D1 | Repeat signs (Q2) | `\|:` starts a repeated section, `:\|` ends it, and `:\|:` does both. They stand where a barline stands. A `:\|` with no `\|:` before it goes back to the beginning, as in print. They are for everyone, so one staff line may write them and the others a plain `\|`; where two lines write one, it is at the same place |
| D2 | Endings (Q3) | `ending 1 { D/1 :\| } ending 2 { E/1 }`: whole bars in braces, on one line, under a numbered bracket. An ending that is not the last closes with `:\|`. Two endings or more, in order from 1; the section is played once for each |
| D3 | The upbeat (Q4) | `block upbeat { … }`, first in the piece, holds one bar shorter than the time signature. It has no number, so the next bar is bar 1, as editions count. The rules are below |
| D4 | Jumps (Q5) | Words of their own. `segno` and `coda` stand before the first note of a bar. `fine`, `to-coda`, `dc`, `ds`, `dc-al-fine`, `dc-al-coda`, `ds-al-fine` and `ds-al-coda` stand before the barline, and work at the end of their bar. They are for everyone and are written once |
| D5 | The order played | One pure function gives the list of bars played, each with its pass. `score.mid`, `performance.mid`, `zy play`, the playground's times and its marks all use it. After a *D.C.* or *D.S.*, repeats are not taken again, and the last ending is played |
| D6 | After a jump back (Q6) | The dynamic and the tempo are those the place had the first time |
| D7 | Words (Q7) | Text in quotes before a note, chord or rest, `"dolce" C5/4`, in any order with a dynamic there, prints in italics, below a single staff and between the two of a piano. It changes nothing in the sound |
| D8 | Tempo words (Q7) | `rit "poco rit." { … }` prints those words; `poco` slows half as much as a `rit`, `molto` half as much again, and the same for `accel`. In a bar, `tempo "Più mosso"` is a fifth faster than the tempo before it, `tempo "Meno mosso"` a fifth slower, and `tempo "Tempo I"` is the first tempo again. For the first two the hint H0203 says the number; *Tempo I* needs none, because its number is in the text |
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

**More rules, found while the pieces were written.**

1. Octave, length and `q` carry in the order of the text, not in the order played: after `ending 1 { … }` the second ending carries on from it.
2. A `:|` at the end of one block and a `|:` at the start of the next are one double sign, as `:|:` is.
3. `fine` and `to-coda` do nothing until the music has jumped. A `dc` or `ds` at a `:|` waits until the last pass of that section.
4. Every bar has its own number in the order of the text, both endings included. The upbeat has none.

**The two marks (D10).** On the MIDI scale `!accent` adds 16. `!marcato` adds 24 and sounds for three quarters of the note. `!staccatissimo` sounds for a quarter of the note, where a staccato has half. Both combine with a dynamic as the other marks do.

## 5. Features

| ID | Feature | Fixtures and tests | Depends on |
| --- | --- | --- | --- |
| F108 | Repeat signs and the order played (D1, D5, D6); the oracle works out the order by itself, and compares each fixture with its written-out twin; one selftest case | `086a` to `086e` | none |
| F109 | Endings (D2) | `087a` to `087c` | F108 |
| F110 | The upbeat, and repeat signs inside a bar (D3); one selftest case | `088a` to `088d` | F109 |
| F111 | Jumps (D4); one selftest case | `089a` to `089f` | F109 |
| F112 | The playground follows the order played (D12) | P81 to P84 | F110, F111 |
| F113 | Words and tempo words (D7, D8) | `090a` to `090d` | none |
| F114 | The wavy line (D9), marcato and staccatissimo (D10) | `091a` to `091c` | none |
| F115 | *Für Elise* and the Nocturne as printed | `079a`, `080a` | F110, F113, F114 |
| F116 | Mozart, K. 545, with its repeats | `067a` | F108 |
| F117 | *Maple Leaf Rag* | `092a` | F110 |
| F118 | Tárrega, *Lágrima*, for guitar | `093a` | F111 |
| F119 | `spec/errors.md` has every new code; All syntax and the heading for 0.13 (D12) | P85, P86 | F112 to F118 |
| F120 | Debussy, *Clair de lune*, for piano (added at Gate B, Q13) | `094a` | F113 |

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
| 089f all of it | `melody: \|: C5/1 fine :\|: D dc-al-fine :\|` | 1 1 2 2 1 | *Fine* and *D.C. al Fine* at the two repeat signs |
| 090a a word | `melody: "dolce" C5/4 D E F` | 1, as without the word | *dolce* in italics below |
| 090b *poco rit.* | `tempo 60`, `melody: C5/1 \| rit "poco rit." { D/4 E F G } \| C/1` | bar 3 at 50 | *poco rit.* over bar 2 |
| 090c *molto rit.* | 090b with `molto rit.` | bar 3 at 30 | *molto rit.* |
| 090d *Più mosso* | `tempo 100`, `melody: C5/1 \| tempo "Più mosso" D \| tempo "Tempo I" E` | bar 2 at 120, bar 3 at 100, with the hint H0203 | both words above |
| 091a a wavy line | `melody: F5/1!tr~ \| F/1` | as now | *tr* and a line over both bars |
| 091b marcato | `melody: C5/4!marcato D E F` | C5 at 104, 3/16 long | a wedge over C5 |
| 091c staccatissimo | `melody: C5/4!staccatissimo D E F` | C5 at 80, 1/16 long | a stroke over C5 |

### The pieces (F115 to F118, F120)

`expected.notes` is written from these texts, in the order played, and never from the compiler. Marshall compares each score with its edition at Gate B, and listens.

| Fixture | Piece | Followed | Written and played | How the text was checked |
| --- | --- | --- | --- | --- |
| 079a | Beethoven, *Für Elise* | As in 0.12: Breitkopf & Härtel, 1888 | 105 bars and the upbeat. Bars 1 to 8 with the upbeat, again to 7 and 9, 10 to 23, 10 to 22, 24 to the end | Every bar of the 0.12 text is the same, note for note; new are the two first endings, bars 8 and 23, read from the print |
| 080a | Chopin, Nocturne in E flat | As in 0.12: Schirmer, 1881 | 34 bars and the upbeat, no repeats; our bar numbers are now the edition's | Every note is that of the 0.12 text. The words and signs were read from the print |
| 067a | Mozart, K. 545, first movement | As in 0.11: Breitkopf & Härtel, 1878 | 73 bars written, 146 played: 1 to 28 twice, 29 to 73 twice | Every note is that of the 0.12 text. The print has the repeat signs after bar 28 and at the end |
| 092a | Joplin, *Maple Leaf Rag* | John Stark & Son, 1899 | 84 bars and the upbeat, 145 played, the upbeat included | Unfolded in the order played, with the tie into both endings, it has all 2,566 notes of the Mutopia encoding (public domain) at their places, and the two more that the print has |
| 093a | Tárrega, *Lágrima* | Ildefonso Alier, Madrid, no. 5230, the scan of Washington University at the Internet Archive (marked public domain) | 16 bars written, 40 played: 1 to 8 twice, 9 to 16 twice, 1 to 8 | Typed from the print, which has *Fin* at bar 8 and *D.C. hasta Fin* at bar 16. All 130 notes agree with the Mutopia encoding, an arrangement for two guitars (public domain); it has three more, two of them bass notes of the arranger, one a C sharp that both our voices have and that sounds once |
| 094a | Debussy, *Clair de lune* (added at Gate B, Q13) | E. Fromont, Paris, 1905, plate E. 1404 F., the scan of the Harold B. Lee Library at the Internet Archive | 72 bars, no repeats | Every note compared with the Mutopia encoding (public domain). They differ in two bars, where the print is right: bar 18 has a C5 in its fourth chord, and the bass of bar 22 is C. Signs, slurs and dynamics were read from the print |

With the new signs taken out, all five texts compile with 0.12 without errors or hints. The new signs themselves cannot be compiled before they are built.

**Where the scores will differ from the prints:**

- **Für Elise:** the print has no sign where the second section begins, after the second ending; ours has the `|:` that a modern edition prints. The rest is as listed in 0.12, but for the upbeat, the endings and the short last bar, which are now right.
- **Nocturne:** still missing are the word "Coda", *più* before the *p* of bar 18 (it is `pp`), and *cresc.* and *dimin.* beside their hairpins. The short trills have no wavy line (Q8). "Tempo I" now prints as it stands there. Slurs inside slurs, the note under `sf`, and the two corrected bars (24 and 30 in the edition) stay as listed in 0.12.
- **Mozart:** *legato* in bars 14 and 58, and the slurs and dots, are left out, as in 0.11 and 0.12.
- **Maple Leaf Rag:** the word *Trio*, and *l.h.* and *r.h.*, are left out. The tempo number, 88, is ours, and the hairpin ends at the barline.
- **Lágrima:** a staff has at most two voices, and the print has three in places. There, a long bass note is written in the chord above it, or lasts an eighth and not a quarter, as in bars 1, 3 and 13; in bar 12 it lasts a half note and not three quarters. Left out are the slide and its small note in bar 9, the fingers, and the barré signs. The tempo number, 76, and the *a tempo* in bar 9 are ours. The score says *Fine* and *D.C. al Fine* for *Fin* and *D.C. hasta Fin*.
- **Clair de lune:** the rolled chords (bars 25, 26, 55, 57 and 72) are plain, because there is no sign for them yet. Ours are the tempo numbers, the pedal (the print has none), the hairpins that carry out *peu à peu cresc.*, *dim. molto*, *cresc.*, *più cresc.*, *dim.* and *morendo*, and the *ppp* of the last chord. Arpeggios that cross the staves stay on the left hand's. Where the print has three voices on a staff (bars 14, 17, 19, 21, 23, 61 and 62), two are written as chords, or a bass note is shorter and the pedal holds it. Some slurs start one note later, after a tie. *m.d.* is left out.

**What changes in the sound of the Nocturne:** the three *poco* places slow to five sixths of the tempo, where 0.12 had two thirds, and four notes have the new marks.

**079a**

```
title "Für Elise"
time 3/8
tempo 4=72 "Poco moto"
part pno piano
block upbeat {
  pno.rh: pp E5/16 D#
  pno.lh: pp r/8
}
block 1..9 {
  pno.rh: E5/16 D# E B4 D=5 C | A4/8 r/16 C4 E A | B/8 r/16 E G# B | C5/8 r/16 E4 E5 D# | E D# E B4 D=5 C | A4/8 r/16 C4 E A | B/8 r/16 E C5 B4 | ending 1 { A/4 :| } ending 2 { A/8 r/16 B C5 D }
  pno.lh: R | ped A2/16 E3 A r r/8 * | ped E2/16 E3 G# r r/8 * | ped A2/16 E3 A r r/8 * | R | ped A2/16 E3 A r r/8 * | ped E2/16 E3 G# r r/8 * | A2/16 E3 A r | A2 E3 A r r/8
}
block 10..16 {
  pno.rh: |: E5/8. G4/16 F5 E | D/8. F4/16 E5 D | C/8. E4/16 D5 C | B4/8 r/16 E E5 r | r E E6 r r D#5 | E/8 r/16 D# E D# | E D# E B4 D=5 C
  pno.lh: ped C3/16 G C4 r r/8 * | ped G2/16 G3 B r r/8 * | ped A2/16 E3 A r r/8 | E2/16 E3 E4 r r clef treble (E | E5) r r D# E r * | r D# E r r/8 | R
}
block 17..24 {
  pno.rh: A4/8 r/16 C4 E A | B/8 r/16 E G# B | C5/8 r/16 E4 E5 D# | E D# E B4 D=5 C | A4/8 r/16 C4 E A | B/8 r/16 E C5 B4 | ending 1 { A/8 r/16 B C5 D :| } ending 2 { A4/8 r/16 [E4 C5] [F4 C5] [E4 G4 C5] }
  pno.lh: clef bass ped A2/16 E3 A r r/8 * | ped E2/16 E3 G# r r/8 * | ped A2/16 E3 A r r/8 * | R | ped A2/16 E3 A r r/8 * | E2/16 E3 G# r r/8 | A2/16 E3 A r r/8 | A2/16 E3 A [Bb3 C4] [A3 C4] [G3 Bb3 C4]
}
block 25..31 {
  pno.rh: acciaccatura { F4 A } C5/4 F/16. E/32 | (E/8 D) Bb5/16. A/32 | (A/16 G F E D C) | Bb4/8 A appoggiatura { Bb4 } A/32 G A Bb | C5/4 D/16 D# | E/8. E/16 F A4 | C5/4 D/16. B4/32
  pno.lh: F3/16 A C4 A3 C4 A3 | F Bb D4 Bb3 D4 Bb3 | F E4 [F3 G Bb] E4 [F3 G Bb] E4 | F3 A C4 A3 C4 A3 | F A C4 A3 C4 A3 | E A C4 A3 [D3 D4] F3 | G E4 G3 F4 G3 F4
}
block 32..37 {
  pno.rh: C5/32 G G4 G5 A4 G5 B4 G5 C G D G | E G C6 B5 A G F E D G F D | C G G4 G5 A4 G5 B4 G5 C G D G | E G C6 B5 A G F E D G F D | E F E D# E B4 E5 D# E B4 E5 D# | E/8. B4/16 E5 D#
  pno.lh: clef treble [C4 E]/8 r/16 [F4 G] [E4 G] [D4 F G] | [C4 E G]/8 clef bass [F3 A] [G3 B] | clef treble C4/8 r/16 [F4 G] [E4 G] [D4 F G] | [C4 E]/8 clef bass [F3 A] [G3 B] | [G#3 B] r r | R
}
block 38..46 {
  pno.rh: E5/8. (B4/16 E5) (D# | E) (D# E) (D E) (D | E) D# E B4 D=5 C | A4/8 r/16 C4 E A | B/8 r/16 E G# B | C5/8 r/16 E4 E5 D# | E D# E B4 D=5 C | A4/8 r/16 C4 E A | B/8 r/16 E C5 B4
  pno.lh: R | R | R | A2/16 E3 A r r/8 | ped E2/16 E3 G# r r/8 * | ped A2/16 E3 A r r/8 * | R | ped A2/16 E3 A r r/8 * | ped E2/16 E3 G# r r/8 *
}
block 47..54 {
  pno.rh: A4/8 r/16 B C5 D | E/8. G4/16 F5 E | D/8. F4/16 E5 D | C/8. E4/16 D5 C | B4/8 r/16 (E E5) r | r (E E6) r r (D#5 | E) r r D# E D# | E D# E B4 D=5 C
  pno.lh: A2/16 E3 A r r/8 | ped C3/16 G C4 r r/8 * | G2/16 G3 B r r/8 | A2/16 E3 A r r/8 | ped E2/16 E3 E4 r r clef treble (E | E5) r r (D# E) r * | r (D# E) r r/8 | R
}
block 55..61 {
  pno.rh: A4/8 r/16 C4 E A | B/8 r/16 E G# B | C5/8 r/16 E4 E5 D# | E D# E B4 D=5 C | A4/8 r/16 C4 E A | B/8 r/16 E C5 B4 | A/8 r r
  pno.lh: clef bass A2/16 E3 A r r/8 | E2/16 E3 G# r r/8 | A2/16 E3 A r r/8 | R | A2/16 E3 A r r/8 | E2/16 E3 G# r r/8 | A2/16 A A A A A
}
block 62..69 {
  pno.rh: [E4 G Bb C#5]/4. | [F4 A D5]/4 [C#5 E]/16 [D5 F] | [G#4 D5 F]/4 [G#4 D5 F]/8 | [A4 C5 E]/4. | [F4 D5]/4 [E4 C5]/16 [D4 B4] | [C4 F# A]/4 [C4 A4]/8 | [C4 A4] [E4 C5] [D4 B4] | [C4 A4]/4.
  pno.lh: A2/16 A A A A A | A A A A A A | A A A A A A | A A A A A A | [D2 A] q q q q q | [D#2 A] q q q q q | [E2 A] q q q [E2 G#] q | [A1 A2] A2 A A A A
}
block 70..78 {
  pno.rh: [E4 G Bb C#5]/4. | [F4 A D5]/4 [C#5 E]/16 [D5 F] | [D5 F]/4 [D5 F]/8 | [D5 F]/4. | [G4 Eb5]/4 [F4 D5]/16 [Eb4 C5] | [D4 F Bb]/4 [D4 F A]/8 | [D4 F G#]/4 [D4 F G#]/8 | [C4 E= A]/4 r/8 | [E4 B] r r
  pno.lh: A2/16 A A A A A | A A A A A A | A A A A A A | Bb Bb Bb Bb Bb Bb | Bb Bb Bb Bb Bb Bb | Bb Bb Bb Bb Bb Bb | B= B B B B B | C3/4 r/8 | [E3 G#] r r
}
block 79..83 {
  pno.rh: pp triplet { A3/16 C4 E A C5 E D C B4 } | triplet { A C5 E A C6 E D C B5 } | 8va { triplet { A C6 E A C7 E D C B6 } } | 8va { triplet { Bb6 A G# } } triplet { 8va { G=6 } F# F= E D# D= } | triplet { C#6 C= B5 Bb A G# G= F# F= }
  pno.lh: pp ped A1/8 r [A3 C4 E] | [A3 C4 E] r [A3 C4 E] | [A3 C4 E] r [A3 C4 E] | [A3 C4 E] r r | R *
}
block 84..91 {
  pno.rh: E5/16 D# E B4 D=5 C | A4/8 r/16 C4 E A | B/8 r/16 E G# B | C5/8 r/16 E4 E5 D# | E D# E B4 D=5 C | A4/8 r/16 C4 E A | B/8 r/16 E C5 B4 | A/8 r/16 B C5 D
  pno.lh: R | ped A2/16 E3 A r r/8 * | ped E2/16 E3 G# r r/8 * | ped A2/16 E3 A r r/8 * | R | ped A2/16 E3 A r r/8 * | ped E2/16 E3 G# r r/8 * | A2/16 E3 A r r/8
}
block 92..98 {
  pno.rh: E5/8. G4/16 F5 E | D/8. F4/16 E5 D | C/8. E4/16 D5 C | B4/8 r/16 (E E5) r | r (E E6) r r (D#5 | E) r r D# E D# | E D# E B4 D=5 C
  pno.lh: ped C3/16 G C4 r r/8 * | ped G2/16 G3 B r r/8 * | ped A2/16 E3 A r r/8 * | ped E2/16 (E3 E4) r r clef treble (E | E5) r r (D# E) r * | r (D# E) r r/8 | R
}
block 99..105 {
  pno.rh: A4/8 r/16 C4 E A | B/8 r/16 E G# B | C5/8 r/16 E4 E5 D# | E D# E B4 D=5 C | A4/8 r/16 C4 E A | B/8 r/16 E C5 B4 | A/8 r
  pno.lh: clef bass ped A2/16 E3 A r r/8 * | ped E2/16 E3 G# r r/8 * | A2/16 E3 A r r/8 | R | ped A2/16 E3 A r r/8 * | ped E2/16 E3 G# r r/8 * | [A1 A2]/8 r
}
```

**080a**

```
title "Nocturne in E flat, Op. 9 No. 2"
style romantic
time 12/8
tempo 8=132 "Andante"
part pno piano
key Eb major {
  block upbeat {
    pno.rh: "espress. dolce" Bb4/8
    pno.lh: r/8
  }
  block 1..4 {
    pno.rh: G5/4.~ G/8 (F G F/4. Eb/4) (Bb4/8 | G5/4 cresc { C/8!turn[Db B=] C6/4 } G5/8 Bb/4. Ab/4 G/8) | F/4. (G/4 D/8) Eb/4. C | f (Bb4/8 D6) (C Bb5/16 Ab G Ab) (C5 D Eb/4.) r/4 (Bb4/8
    pno.lh: ped Eb2/8' ([G3 Eb4] * [Bb3 Eb4 G4]) ped Eb3' ([Ab3 D4] * [Cb4 D4 Ab4]) ped Eb2' ([G3 Eb4] * [Bb3 Eb4 G4]) ped D2' ([G3 Eb4] * [Bb3 Eb4 G4]) | ped C2' ([G3 E=4] * [Bb3 E4 G4]) ped C3' ([G3 E4] * [C4 E4 Bb4]) ped F2' ([F3 Db4] * [Bb3 Db4 E4]) ped F2' ([F3 C4] * [Ab3 C4 F4]) | ped Bb2' ([F3 D4] * [Bb3 D4 Ab4]) ped B=2' ([G3 F4] * [D4 F4 G4]) ped C3' ([G3 Eb4] * [C4 Eb4 G4]) ped A=2' ([Gb3 Eb4] * [C4 Eb4 Gb4]) | f ped Bb2' ([F3 Eb4] * [Bb3 Eb4 Ab4]) ped Bb1' ([F3 D4] * [Bb3 Ab4]) ped Eb2' ([G3 Eb4] [Bb3 Eb4 G4]) Eb3' ([G3 Eb4] [Bb3 Eb4 G4])
  }
  block 5..8 {
    pno.rh: p G5/4. F/16) (G F!prall E= F G F/8') (Eb/4!accent~ Eb/16 F Eb!prall D Eb F | cresc { G) (B=4 C5) (Db!accent C) (F!accent E=) (Ab!accent G) (Db6 C) G5 } dim { (Bb/4. } Ab/4 G/8) | F/4.!tr trill-end { E=5 F } G/8' (G D) (Eb/4. C) | f (Bb4/8 D6') cresc { (C' Bb5/16' Ab' G' Ab' acciaccatura { Ab5 } C5 D) } Eb/4.~ Eb/8 D Eb
    pno.lh: p Eb3/8' ([G3 Eb4] * [Bb3 Eb4 G4]) ped Eb3' ([Ab3 D4] * [Cb4 D4 Ab4]) ped Eb3' ([G3 Eb4] * [Bb3 Eb4 G4]) ped D3' ([G3 Eb4] * [Bb3 Eb4 G4]) | ped C3' ([G3 E=4] [Bb3 E4 G4]) C3' ([G3 E4] * [C4 E4 Bb4]) ped F2' ([F3 Db4] * [Bb3 Db4 E4]) ped F2' ([F3 C4] * [Ab3 C4 F4]) | ped Bb2' ([F3 D4] * [Bb3 D4 Ab4]) ped B=2' ([G3 F4] * [D4 F4 G4]) ped C3' ([G3 Eb4] * [C4 Eb4 G4]) ped A=2' ([Gb3 Eb4] * [C4 Eb4 Gb4]) | f ped Bb2' ([F3 Eb4] * [Bb3 Eb4 Ab4]) ped Bb1' ([F3 D4] * [Bb3 Ab4]) ped Eb2' ([G3 Eb4] [Bb3 Eb4 G4]) Eb3' ([G3 Eb4] * [Bb3 Eb4 G4])
  }
  block 9..12 {
    pno.rh: p F5/4. dim { (G/4 F/8) } pp (F/4. C) | rit "poco ritard." { (Eb/8' Eb' Eb' Eb') (D/16 Eb F/16. Eb/32) (Eb/4. Bb4) } | tempo "Tempo I" f (Bb5/4. A=/4 G/8) [A=4 F5]/4. [Bb4 D5] | ([G4 Eb5]/4. [A=4 D5]/8' [A4 C5]' [A4 D5]') rit "poco rallent." { ([F4 Bb4]' [F#4 B=4]' [E=4 B4]' [E4 Bb4 C5]' [F=4 A4 C5]' [Ab4 D5]') }
    pno.lh: p ped Bb2/8' ([F3 D4] [Bb3 D4 F4]) Bb2' ([F3 D4] * [Bb3 D4 F4]) pp ped A=2' ([F3 C4] [C4 F4]) A2' ([F3 C4] * [C4 F4]) | ped Ab2' ([Eb3 C4] [Ab3 C4 Eb4]) Ab1' ([Eb3 Cb4] * [Ab3 Cb4 Eb4]) ped Eb2' ([G3 Eb4] [Bb3 Eb4 G4]) Eb3' ([G3 Eb4] * [Bb3 Eb4 G4]) | f ped E=2' ([E=3 Db4] * [Bb3 Db4 G4]) ped E2' ([E3 C4] * [Bb3 C4 G4]) ped F2' ([F3 Eb4] * [C4 Eb4 F4]) ped G2' ([G3 D=4] * [Bb3 D4 G4]) | ped C2' ([G3 Eb4] * [C4 Eb4 G4]) ped F2' ([F3 Eb4] * [C4 Eb4 F4]) ([Bb3 D4]' [A=3 D#4]' G#3' G=3' [F3 C4 Eb4]' [Bb3 F4]')
  }
  block 13..16 {
    pno.rh: tempo "Tempo I" p acciaccatura { G4 Bb Eb5 } G/4!sfz (A=4/16 Bb Cb5- Bb4 C#5 D G/16. F/32) F/4 (Eb/8!accent~ Eb/16 F Eb!prall D Eb F | G') cresc { (B=4 C5) (Db C) (F E=) (Ab G) (Db6 C G5) } (Bb/4. dim { Ab/4 G/8) } | p F/4.!tr trill-end { E=5 F } G/8' (G!accent D) Eb/4. C | f (Bb4/8 cresc { D6) (C#' C=/32' B=5' Bb' A=' Ab' F' D' Cb!accent) Bb4 D5 triplet { G F Eb } } Eb/4.~ Eb/8 D Eb
    pno.lh: p ped Eb2/8' ([G3 Eb4] * [Bb3 Eb4 G4]) Eb3' ([Ab3 D4] [Bb3 D4 Ab4]) Eb3' ([G3 Eb4] [Bb3 G4]) D3' ([G3 Eb4] [Bb3 Eb4 G4]) | C3' ([G3 E=4] [Bb3 E4 G4]) C3' ([G3 E4] [C4 E4 Bb4]) F2' ([F3 Db4] [Bb3 Db4 E4]) F2' ([F3 C4] [Ab3 C4 F4]) | p ped Bb2' ([F3 D4] * [Bb3 D4 Ab4]) ped B=2' ([G3 F4] * [D4 F4 G4]) ped C3' ([G3 Eb4] * [C4 Eb4 G4]) ped A=2' ([Gb3 Eb4] * [C4 Eb4 Gb4]) | f Bb2' ([F3 Eb4] [Bb3 Eb4 Ab4]) ped Bb1' * ([F3 D4] [Bb3 D4 Ab4]) ped Eb2' ([G3 Eb4] * [Bb3 G4]) Eb3' ([G3 Eb4] [Bb3 G4])
  }
  block 17..20 {
    pno.rh: p (F5/4. G/4 F/8) (F/4. C) | pp tuplet 4:3 { (Eb/8' Eb' Eb' Eb') } (Eb/8 D/16 Eb F/16. Eb/32) (Eb/4. cresc { Bb4) } | f (Bb5/4. A=/4 G/8) dim { ([A=4 F5]/4. } [Bb4 D5]) | ([G4 Eb5]/4. [A=4 D5]/8' [A4 C5]' [A4 D5]') rit "poco rall." { ([F4 Bb4]' [F#4 B=4]' [E=4 B4]' [E4 Bb4 C5]' [F=4 A4 C5]' [Ab4 D5]') }
    pno.lh: p Bb2/8' ([F3 D4] [Bb3 D4 F4]) Bb2' ([F3 D4] [Bb3 D4 F4]) A=2' ([F3 C4] [C4 F4]) A2' ([F3 C4] [C4 F4]) | pp Ab2' ([Eb3 C4] [Ab3 C4 Eb4]) ped Ab1' ([Eb3 Cb4] * [Ab3 Cb4 Eb4]) Eb2' ([G3 Eb4] [Bb3 Eb4 G4]) Eb3' ([G3 Eb4] [Bb3 Eb4 G4]) | f ped E=2' ([E=3 Db4] * [Bb3 Db4 G4]) E2' ([E3 C4] [Bb3 C4 G4]) ped F2' ([F3 Eb4] * [C4 Eb4 A=4]) ped G2' ([G3 D=4] * [Bb3 D4 Bb4]) | ped C2' ([G3 Eb4] * [C4 Eb4 G4]) F2' ([F3 Eb4] [C4 Eb4 F4]) ([Bb3 D4]' [A=3 D#4]' G#3' G=3' [F3 C4 Eb4]' [Bb3 F4]')
  }
  block 21..24 {
    pno.rh: tempo "Tempo I" p acciaccatura { G4 Bb Eb5 } G/4!sfz (A=4/16 Bb Cb5!accent Bb4 C#5 D G/16.!accent F/32) dim { (F/4 Eb/8~ } Eb/16) (F Eb!tr D cresc { Eb F | G) } (B=4 C5) (Db!accent C) (F!accent cresc { E=) (Ab!accent G) (Db6 C G5) } acciaccatura { G5 } (Bb/4. Ab/4 G/8) | F/4.!tr trill-end { E=5 F } G/8' (G D) (Eb/4. C) | f (Bb4/16' D6/8' cresc { C#/16' C=/16.' B=5/32' Bb/16' A=') Ab/32!staccatissimo (A=4 Bb B= C5 C# D triplet { G/64 F Eb } } Eb/2.!accent)
    pno.lh: p ped Eb2/8' ([G3 Eb4] * [Bb3 Eb4 G4]) Eb3' ([Ab3 D4] [Bb3 D4 Ab4]) Eb3' ([G3 Eb4] [Bb3 Eb4 G4]) D3' ([G3 Eb4] [Bb3 Eb4 G4]) | C3' ([G3 E=4] [Bb3 E4 G4]) C3' ([G3 E4] [C4 E4 Bb4]) F2' ([F3 Bb3 Db4] [Bb3 Db4 E4]) F2' ([F3 C4] [Ab3 C4 F4]) | Bb2' ([F3 D4] [Bb3 D4 Ab4]) B=2' ([G3 F4] [D4 F4 G4]) C3' ([G3 Eb4] [C4 Eb4 G4]) A=2' ([Gb3 Eb4] [C4 Eb4 Gb4]) | f Bb2' ([F3 Eb4] [Bb3 Eb4 Ab4]) ped Bb1' ([F3 D4] * [Bb3 D4 Ab4]) ped Eb2' ([G3 Eb4] * [Bb3 Eb4 G4]) Eb3' ([G3 Eb4] [Bb3 Eb4 G4])
  }
  block 25..28 {
    pno.rh: p (Eb5/4. F/8 Eb F G/2.) | pp (Eb/4.~ Eb/16 F Eb F Eb F "poco rubato" G/4) (Eb/8!turn Eb6' D' C') | "sempre" pp (Bb5/4 A=/8 Ab C5 D) (Eb F/16 Eb!prall D Eb) "dolcissimo" acciaccatura { Eb5 } G6/8' (F/16' Eb' D' C' | Cb/8- Bb5- Bbb-) (Bbb/16 Ab) (Ab G) (G/16. F/32 Eb/2.!accent)
    pno.lh: p ped Eb2/8' ([Ab3 Cb4 Eb4] [Cb4 Eb4 Ab4]) Eb3' ([Ab3 Cb4 Eb4] * [Cb4 Eb4 Ab4]) ped Eb2' ([G3 Eb4] [Bb3 Eb4 G4]) Eb3' ([G3 Eb4] * [Bb3 Eb4 G4]) | pp ped Eb2' ([Ab3 Cb4 Eb4] [Cb4 Eb4 Ab4]) Eb3' ([Ab3 Cb4 Eb4] * [Cb4 Eb4 Ab4]) ped Eb2' ([G3 Bb3 Eb4] [Bb3 Eb4 G4]) Eb3' ([G3 Eb4] * [Bb3 Eb4 G4]) | pp ped Eb3' ([F3 D4] [Bb3 Ab4]) Eb3' ([F3 D4] * [Bb3 Ab4]) ped Eb3' ([G3 Eb4] * [Bb3 G4]) ped A=2' ([F3 Eb4] * [C4 Eb4 F4]) | ped Bb2' ([F3 Eb4] * [Bb3 Eb4 Ab4]) ped Bb1' ([F3 D4] * [Bb3 D4 Ab4]) ped Eb2' ([G3 Eb4] [Bb3 Eb4 G4]) Eb3' ([G3 Eb4] * [Bb3 Eb4 G4])
  }
  block 29..30 {
    pno.rh: p (Eb5/4.~ tuplet 8:6 { Eb/16 F Eb F Eb cresc { F Eb F } } G/4.) r/4 r/8 | "con forza" Eb!staccatissimo (Ab4/16 Bb Ab!tr G Ab Cb5 Eb Ab Eb6) r/32 (F 8va { G/8 Eb) [Eb6 Eb7]/4!accent "stretto" [D6 D7]/8 [C6 C7] }
    pno.lh: p ped Ab1/8' [Eb3 Ab3 Cb4] [Ab3 Cb4 Eb4] [Cb4 Eb4 Ab4] [Ab3 Cb4 Eb4] * [Eb3 Ab3 Cb4] ped Eb2' ([G3 Eb4] [Bb3 Eb4 G4]) Eb3' ([G3 Eb4] * [Bb3 Eb4 G4]) | Ab1' [Eb3 Ab3 Cb4] [Ab3 Cb4 Eb4] [Eb3 Ab3 Cb4] [Ab3 Cb4 Eb4] [Eb3 Ab3 Cb4] ped Eb2' ([G3 Eb4] * [Bb3 Eb4 G4]) ped A=2' ([F3 Eb4] * [C=4 Eb4 F4])
  }
  block 31 {
    pno.rh: 8va { [Cb6 Cb7]/8 [Bb5 Bb6] [Bbb5 Bbb6] [Ab5 Ab6] [G5 G6] [D5 D6] [Eb5 Eb6] [Eb6 Eb7]/4.!accent [F5 F6]/8 [C=6 C=7] }
    pno.lh.1: ped Bb2/8' ([F3 Bb3 Eb4] * [Bb3 Eb4 Ab4]) ped B=2' ([G3 F4] * [D4 F4 G4]) ped C3' ([G3 Eb4] * [C4 G4]) ped A=2' [C4 Eb4] * [C4 Eb4 F4]
    pno.lh.2: _/1 _/4 F3
  }
  block 32 free {
    pno.rh: ff "senza tempo" 8va { [Cb6 Cb7]/2.!marcato _/4 [Bb5 Bb6]/2.!marcato!fermata } small { cresc { 8va { Cb7/16 Bb6 C=7 A=6 Cb7 Bb6 C=7 A6 Cb7 Bb6 C=7 A6 Cb7 Bb6 C=7 A6 Cb7 Bb6 C=7 A6 Cb7 Bb6 C=7 A6 Cb7 Bb6 C=7 A6 Cb7 Bb6 C=7 A6 } } 8va { Cb7 Bb6 C=7 A6 Cb7 Bb6 C=7 A6 Cb7 Bb6 C=7 A6 } dim { 8va { Cb7 Bb6 C=7 A6 Cb7 Bb6 D7 C=7 } rit "rallent." { 8va { Bb6 A6 Ab6 G6 F6 "smorz." (D6 Eb6 Cb6 } Bb5/8 Ab5 C5 D5) } } } *
    pno.lh: ff ped (Bb1/8 Bb2 F3 Ab3 D4 Bb3 clef treble F4 Ab4) D5/2.!fermata
  }
  block 33..34 {
    pno.rh: tempo "Tempo I" pp ([G4 Eb5]/8 Bb4 G5 [G4 Eb5] Bb4 G5 [G4 Eb5] Bb4 G5 [G4 Eb5] Bb4 G5 | ppp [G4 Eb5]/4.) [G5 Eb6] [G3 Eb4]/2.!fermata
    pno.lh.1: clef bass pp _/8 Bb3/4 _/8 Bb/4 _/8 Bb/4 _/8 Bb/4~ | ppp [Eb3 Bb3]/4. clef treble [Eb4 Bb4] clef bass [Eb2 Bb2]/2.!fermata *
    pno.lh.2: ped (Eb2/8' Bb3 Bb2 Eb3 Bb3 Bb2) (Eb2' Bb3 Bb2 Eb3 Bb3 Bb2) | _/1.
  }
}
```

**067a**

```
title "Sonata in C, K. 545, first movement"
tempo 132
part pno piano
block 1..8 {
  pno.rh: |: p C5/2 E/4 G | B4/4. C5/16 D C/4 r | A5/2 G/4 C6 | G5 F/8!tr E/16 F E/4 r | A4/8 B/16 C5 D E F G A G F E D C B4 A | G/8 A/16 B C5 D E F G F E D C B4 A G | F/8 G/16 A B C5 D E F E D C B4 A G F | E/8 F/16 G A B C5 D E D C B4 A G F E
  pno.lh: p C4/8 G E G C G E G | D G F G C G E G | C A4 F A C4 G E G | B3 G4 D G C G E G | F/4 r r [F3 C4] | [E3 C4] r r [E3 C4] | [D3 C4] r r [D3 B3] | [C3 C4] r r [C3 E]
}
block 9..16 {
  pno.rh: cresc { D4/8 E/16 F G A B C#5 D A4 B C5 D E F G | A B C6 B5 A G F E F G A G F E D C } | f B4/8 G5 E C D G E C | D/4 [B4 D5 G] G4 r | p r/1 | D6/8 B5 G/4. A/16 B A/8 G | G/8.!tr F#/16 F/4 r/2 | D6/8 B5 G/4. A/16 B A/8 G
  pno.lh: cresc { [F3 A]/1 | F/4. G/8 A/4. F#/8 } | f G2/16 B D3 G G2 C3 E G G2 B D3 G G2 C3 E G | G2/4 G3 G2 r | p C#4/16 D C D C D C D C= D C D C D C D | B3 D4 B3 D4 B3 D4 B3 D4 B3 D4 B3 D4 B3 D4 B3 D4 | C D B3 D4 A3 D4 B3 D4 C D B3 D4 C D A3 D4 | B3 D4 B3 D4 B3 D4 B3 D4 B3 D4 B3 D4 B3 D4 B3 D4
}
block 17..25 {
  pno.rh: G5/8.!tr F#/16 F/4 r/2 | D6/4 r/16 D B5 G E/4 r/16 E G E | C6/4 r/16 C A5 F# D/4 r/16 D F D | B5/4 r/16 B G E C/4 r/16 C E C | A5/4 r/16 A F# D B4/4 r/16 G5 D B4 | cresc { A/2 B/16 C5/8. D#/16 E/8. | G#/16 A/8.~ A/8 B/32 A G A C6/8 A5 C6 A5 | B G D6/2 C/16 B5 A G | A5/1!tr trill-end { G5 A } }
  pno.lh: C4/16 D B3 D4 A3 D4 B3 D4 C D B3 D4 C D A3 D4 | r B3 D4 G B/4 r/16 C4 E G C5/4 | r/16 A3 C4 F# A/4 r/16 B3 D4 F B/4 | r/16 G3 B E4 G/4 r/16 A3 C4 E A/4 | r/16 F#3 A D4 F#/4 r/16 G3 B D4 G/4 | cresc { [C E]/8 [C E] [C E] [C E] [C E] [C E] [C E] [C E] | [C E] [C E] [C E] [C E] [C E] [C E] [C E] [C E] | D/16 B4 G B D4 B4 G B D4 B4 G B D4 B4 G B | D4/16 C5 F#4 C5 D4 C5 F4 C5 D4 C5 F4 C5 D4 C5 F4 C5 }
}
block 26..32 {
  pno.rh: f G5/4 G/16 D G B D6 B5 G B C6 A5 F# A | G/4 G4/16 D G B D5 B4 G B C5 A4 F# A | G/4 [D5 B5] [B4 G5] r :|: f G4 G5/16 D G Bb D6 B5 G B C6 A5 F# A | G/4 G4/16 D G Bb D5 B4 G B C5 A4 F# A | G/4 r r/16 G5 Bb A G F E D | C#/4 r r/16 C#6 E D C Bb5 A G
  pno.lh: f [G4 B]/4 r r [D4 A C5] | [G4 B] r r [D3 A C4] | [G3 B] [G2 G3] [G2 G3] r | f [G2 G3] r r [D4 A C5] | [G4 Bb] r r [D3 A C4] | r/16 G2 A Bb C3 D E F# G/4 r | r/16 A2 B C#3 D E F# G# A/4 r
}
block 33..41 {
  pno.rh: F5/4 D/16 A4 D5 F A F D F G E C# E | D/4 D4/16 A3 D4 F A F D F G E C# E | r D E F G A B C#5 D/4 r | r/16 B4 C5 D E F# G# A B/4 r | r/16 A E6 D C B5 A G F/4 r | r/16 G D6 C B5 A G F E/4 r | r/16 F C6 B5 A G F E D/4 r | r/16 E B A G# F E D dim { C/4 r | r/16 Bb4 D5 C B4 A G F E F G A B C5 D E }
  pno.lh: [D2 D3]/4 r r [A E4 G] | [D F] r r [A2 E3 G] | [D F] r r/16 D4 F E D C B3 A | G#/4 r r/16 G B A G F E D | C/4 r r/16 D4 A G F E D C | B3/4 r r/16 C4 G F E D C B3 | A/4 r r/16 B F4 E D C B3 A | G#/4 r dim { r/16 A C4 B3 A G= F E | D3/2 [C G Bb] }
}
block 42..48 {
  pno.rh: p F5/2 A/4 C6 | E5/4. F/16 G F/4 r | D6/2 C/4 F | C Bb5/8!tr A/16 B A/4 r | D/8 E/16 F G A Bb C6 D C B5 A G F E D | C/8 D/16 E F G A Bb C6 B5 A G F E D C | Bb4/8 C5/16 D E F G A Bb A G F E D C B4
  pno.lh: p F4/8 C5 A4 C5 F4 C5 A4 C5 | G4 C5 Bb4 C5 F4 C5 A4 C5 | F4 D5 Bb4 D5 F4 C5 A4 C5 | E4 C5 G4 C5 F4 C5 A4 C5 | Bb4/4 r r [Bb3 F4] | [A3 F4] r r [A3 F4] | [G3 F4] r r [G3 E4]
}
block 49..56 {
  pno.rh: A4/8 Bb/16 C5 D E F G A G F E D C B4 A | A5/4 r r [C5 A5] | [C5 G] r r [C G] | [C F] r r [B4 F5] | [C E] r r [C E] | cresc { D/16 D4 E F G A B C#5 D A4 B C5 D E F G | A B C6 B5 A G F E F G A G F E D C } | f B4/8 G5 E C D G E C
  pno.lh: [F3 F4]/4 r r/2 | F3/8 G/16 A Bb C4 D E F E D C B3 A G F | E/8 F/16 G A B C4 D E D C B3 A G F E | D/8 E/16 F G A B C4 D C B3 A G F E D | C/8 D/16 E F G A B C4 B3 A G F E D C | cresc { [F A]/1 | F/4. G/8 A/4. F#/8 } | f G2/16 B D3 G G2 C3 E G G2 B D3 G G2 C3 E G
}
block 57..64 {
  pno.rh: D5/4 [B4 D5 G] G4 r | p r/1 | G5/8 E C/4. D/16 E D/8 C | C/8.!tr B4/16 B/4 r/2 | G5/8 E C/4. D/16 E D/8 C | C/8.!tr B4/16 B/4 r/2 | G5/4 r/16 G E C A4/4 r/16 A C5 A4 | F5/4 r/16 F D B4 G/4 r/16 G5 B G
  pno.lh: G2/4 G3 G2 r | p F#4/16 G F G F G F G F= G F G F G F G | E G E G E G E G E G E G E G E G | F G E G D G E G F G E G F G D G | E G E G E G E G E G E G E G E G | F G E G D G E G F G E G F G D G | r E3 G C4 E/4 r/16 F3 A C4 F/4 | r/16 D3 F B D4/4 r/16 E3 G B E4/4
}
block 65..73 {
  pno.rh: E6/4 r/16 E C A5 F/4 r/16 F A F | D6/4 r/16 D B5 G E/4 r/16 C6 G5 E | D/2 cresc { C#/16 D/8. C/16 D/8. | A/2 G#/16 A/8. G/16 A/8. | G/8 A/16 B C6 D E D C B5 A G F E D C | D/1!tr trill-end { C5 D } } | f C/4 C/16 G4 C5 E G E C E F D B4 D5 | C/4 C4/16 G3 C4 E G E C E F D B3 D4 | C4/4 [E5 G C6] C5 r :|
  pno.lh: r/16 C4 E A C5/4 r/16 D4 F A D5/4 | r/16 B3 D4 G B/4 r/16 C4 E G C5/4 | r/8 [F4 A] [F A] [F A] cresc { [F A] [F A] [F A] [F A] | r [F#3 C4 Eb] [F3 C4 E] [F3 C4 E] [F3 C4 E] [F3 C4 E] [F3 C4 E] [F3 C4 E] | G3/16 E4 C E G3 E4 C E G3 E4 C E G3 E4 C E | G3 F4 B3 F4 G3 F4 B3 F4 G3 F4 B3 F4 G3 F4 B3 F4 } | f [C E]/4 r r [G3 D4 F] | [C E] r r [G2 D3 F] | [C3 E]/4 [C C4] [C2 C3] r
}
```

**092a**

```
title "Maple Leaf Rag"
time 2/4
tempo 4=88 "Tempo di marcia"
part pno piano
key Ab major {
  block upbeat {
    pno.rh: r/8
    pno.lh: [E2 E3]/8
  }
  block 1..6 {
    pno.rh: |: f r/16 A4 [E4 E5] A4 C5 [E4 E5]/8 G4/16 | [E4 E5]/16 G4 B [E4 E5]~ [E4 E5]/4 | r/16 A4 [E4 E5] A4 C5 [E4 E5]/8 G4/16 | [E4 E5]/16 G4 B [E4 E5]~ [E4 E5]/8 r/16 [E4 E5] | r/16 A4 Cb5 [Fb4 Fb5] r [E4 E5] r [E4 E5] | r/16 A4 Cb5 [Fb4 Fb5] r [E4 E5] r/8
    pno.lh: f [A2 A3]/8 [E3 A3 C4] [E3 A3 C4] [A=2 A=3] | [B2 B3]/8 [E3 G3 D4] [E3 G3 D4] [E2 E3] | [A2 A3]/8 [E3 A3 C4] [E3 A3 C4] [A=2 A=3] | [B2 B3]/8 [E3 G3 D4] [E3 G3 D4] [E2 E3] | [Fb2 Fb3]/4 [Eb2 Eb3]/8 [E2 E3] | [Fb2 Fb3]/4 [Eb2 Eb3]/8 r
  }
  block 7 {
    pno.rh: R
    pno.lh.1: p r/16 (A2 Cb3 A3) r (A Cb4 A4)
    pno.lh.2: A1/8 r A2 r
  }
  block 8 {
    pno.rh: p r/16 (A4 Cb5 A5) r (A5 Cb6 A6)
    pno.lh: p A3/8 r A4 r
  }
  block 9..17 {
    pno.rh: mf cresc { [A5 A6]/8 [A5 A6] [A5 A6] [A5 A6]/16 [A5 A6]~ } | [A5 A6]/16 E6 F C E [A5 F6]/8 [Fb5 A5]/16~ | [Fb5 A5]/16 B5 [Fb5 Cb6] A5 B [E5 C=6]/8 A5/16 | [E5 C6]/16 A5 [E5 B5]/8 [E5 A5] r/16 [A4 A5]~ | [A4 A5]/8 [A4 A5] [A4 A5] [A4 A5]/16 [A4 A5]~ | [A4 A5]/16 E5 [A4 F5] C5 E [A4 F5]/8 [Fb4 A4]/16~ | [Fb4 A4]/16 B4 [Fb4 Cb5] A4 B [E4 C=5]/8 A4/16 | ending 1 { [E4 C5]/16 A4 [E4 B4]/8 [E4 A4] r :| } ending 2 { [E4 C5]/16 A4 [E4 B4]/8 [E4 A4] r }
    pno.lh: clef treble mf cresc { [D=4 F4 A4 B=4]/8 [D4 F4 A4 B4] [D4 F4 A4 B4] [D4 F4 A4 B4] } | [E4 A4 C5]/8 [E4 A4 C5] [E4 A4 C5] [E4 A4 C5] | [Fb4 A4 Cb5]/8 [Fb4 A4 Cb5] [E4 A4 C=5] [E4 A4 C5] | [E4 A4 C5]/8 [E4 G4 D5] [A4 C5] r | clef bass [D=3 F3 A3 B=3]/8 [D3 F3 A3 B3] [D3 F3 A3 B3] [D3 F3 A3 B3] | [E3 A3 C4]/8 [E3 A3 C4] [E3 A3 C4] [E3 A3 C4] | [Fb3 A3 Cb4]/8 [Fb3 A3 Cb4] [E3 A3 C=4] [E3 A3 C4] | [E3 A3 C4]/8 [E3 G3 D4] [A3 C4] [E2 E3] | [E3 A3 C4]/8 [E3 G3 D4] [A3 C4] [A=2 A=3]
  }
  block 18..21 {
    pno.rh: |: f "stacc." r/16 G5 [E5 E6] G5 B [D=5 D=6]/8 G5/16 | [Db5 Db6]/16 G5 B [C5 C6]~ [C5 C6] E5 [B4 B5] E5 | r/16 C5 [A4 A5] C5 E [F4 F5]/8 C5/16 | [A4 A5]/16 C5 E [F4 F5]~ [F4 F5] C5 [F4 F5]/8
    pno.lh: f [B2 B3]/8 [E3 G3 D4] [E2 E3] [E3 G3 D4] | [B2 B3]/8 [E3 G3 D4] [E2 E3] [G2 G3] | [A2 A3]/8 [E3 A3 C4] [E2 E3] [E3 A3 C4] | [A2 A3]/8 [E3 A3 C4] [A2 A3] [A=2 A=3]
  }
  block 22..25 {
    pno.rh: r/16 E5 [G4 G5] B4 D5 [F4 F5]/8 E5/16 | [G4 G5]/16 B4 D5 [F4 F5]~ [F4 F5] D5 [F4 F5]/8 | r/16 C5 [A4 A5] C5 E [F4 F5]/8 C5/16 | [A4 A5]/16 C5 E [F4 F5]~ [F4 F5] C5 [F4 F5]/8
    pno.lh: [B2 B3]/8 [E3 G3 D4] [E2 E3] [E3 G3 D4] | [B2 B3]/8 [E3 G3 D4] [B2 B3] [B=2 B=3] | [C3 C4]/8 [E3 A3 C4] [E2 E3] [E3 A3 C4] | [A2 A3]/8 [E3 A3 C4] [A2 A3] [A=2 A=3]
  }
  block 26..29 {
    pno.rh: r/16 G5 [E5 E6] G5 B [D=5 D=6]/8 G5/16 | [Db5 Db6]/16 G5 B [C5 C6]~ [C5 C6] E5 [B4 B5] E5 | r/16 C5 [A4 A5] C5 E [F4 F5]/8 C5/16 | [A4 A5]/8 [A4 A5] [G4 G5] [Gb4 Gb5]
    pno.lh: [B2 B3]/8 [E3 G3 D4] [E2 E3] [E3 G3 D4] | [B2 B3]/8 [E3 G3 D4] [E2 E3] [G2 G3] | [A2 A3]/8 [E3 A3 C4] [E2 E3] [E3 A3 C4] | [A2 A3]/8 [A2 A3] [G2 G3] [Gb2 Gb3]
  }
  block 30..34 {
    pno.rh: r/16 F4 A= C5 F C A=4 F | r/16 F4 B D5 [F4 F5]/8 [F4 B4 D5] | [D=4 F4 A4 C5]/8 r/16 [D4 F4 A4 C5] r [Db4 B4]/8 E4/16 | ending 1 { [C4 A4]/8 [E4 E5] [E4 E5] [E4 E5] :| } ending 2 { r/16 A4 C5 E [A4 A5]/8 r }
    pno.lh: [F2 F3]/8 [F2 F3] [A=2 A=3] [A2 A3] | [B2 B3]/8 [F3 B3 D4] [F3 B3 D4] [F3 B3 D4] | [B2 F3 B3]/8 [B2 F3 B3] [E2 E3] [G2 G3] | [A2 A3]/8 [E3 A3 C4] [E3 A3 C4] [A=2 A=3] | [A2 A3]/8 [A3 C4 E4] [A3 C4 E4] [E2 E3]
  }
  block 35..40 {
    pno.rh: f r/16 A4 [E4 E5] A4 C5 [E4 E5]/8 G4/16 | [E4 E5]/16 G4 B [E4 E5]~ [E4 E5]/4 | r/16 A4 [E4 E5] A4 C5 [E4 E5]/8 G4/16 | [E4 E5]/16 G4 B [E4 E5]~ [E4 E5]/8 r/16 [E4 E5] | r/16 A4 Cb5 [Fb4 Fb5] r [E4 E5] r [E4 E5] | r/16 A4 Cb5 [Fb4 Fb5] r [E4 E5] r/8
    pno.lh: f [A2 A3]/8 [E3 A3 C4] [E3 A3 C4] [A=2 A=3] | [B2 B3]/8 [E3 G3 D4] [E3 G3 D4] [E2 E3] | [A2 A3]/8 [E3 A3 C4] [E3 A3 C4] [A=2 A=3] | [B2 B3]/8 [E3 G3 D4] [E3 G3 D4] [E2 E3] | [Fb2 Fb3]/4 [Eb2 Eb3]/8 [E2 E3] | [Fb2 Fb3]/4 [Eb2 Eb3]/8 r
  }
  block 41 {
    pno.rh: R
    pno.lh.1: p r/16 (A2 Cb3 A3) r (A Cb4 A4)
    pno.lh.2: A1/8 r A2 r
  }
  block 42 {
    pno.rh: p r/16 (A4 Cb5 A5) r (A5 Cb6 A6)
    pno.lh: p A3/8 r A4 r
  }
  block 43..50 {
    pno.rh: mf cresc { [A5 A6]/8 [A5 A6] [A5 A6] [A5 A6]/16 [A5 A6]~ } | [A5 A6]/16 E6 [A5 F6] C6 E [A5 F6]/8 [Fb5 A5]/16~ | [Fb5 A5]/16 B5 [Fb5 Cb6] A5 B [E5 C=6]/8 A5/16 | [E5 C6]/16 A5 [E5 B5]/8 [E5 A5] r/16 [A4 A5]~ | [A4 A5]/8 [A4 A5] [A4 A5] [A4 A5]/16 [A4 A5]~ | [A4 A5]/16 E5 [A4 F5] C5 E [A4 F5]/8 [Fb4 A4]/16~ | [Fb4 A4]/16 B4 [Fb4 Cb5] A4 B [E4 C=5]/8 A4/16 | [E4 C5]/16 A4 [E4 B4]/8 [E4 A4] [A4 A5]
    pno.lh: clef treble mf cresc { [D=4 F4 A4 B=4]/8 [D4 F4 A4 B4] [D4 F4 A4 B4] [D4 F4 A4 B4] } | [E4 A4 C5]/8 [E4 A4 C5] [E4 A4 C5] [E4 A4 C5] | [Fb4 A4 Cb5]/8 [Fb4 A4 Cb5] [E4 A4 C=5] [E4 A4 C5] | [E4 A4 C5]/8 [E4 G4 D5] [E4 A4 C5] r | clef bass [D=3 F3 A3 B=3]/8 [D3 F3 A3 B3] [D3 F3 A3 B3] [D3 F3 A3 B3] | [E3 A3 C4]/8 [E3 A3 C4] [E3 A3 C4] [E3 A3 C4] | [Fb3 A3 Cb4]/8 [Fb3 A3 Cb4] [E3 A3 C=4] [E3 A3 C4] | [E3 A3 C4]/8 [E3 G3 D4] [A3 C4] r
  }
}
key Db major {
  block 51..54 {
    pno.rh: |: [A4 C5 E5 A5]/8. [B4 C5 E5 A5]/16~ [B4 C5 E5 A5] [C5 E5] B4/8 | [A4 C5 E5 A5]/8. [B4 C5 E5 A5]/16~ [B4 C5 E5 A5] [C5 E5] B4 [C5 E5] | A4/16 D5 B4 D5 F A4 D5 F | B4/16 D5 F A4~ A F5 B4 F5
    pno.lh: [E2 E3]/8 [A3 C4 G4] [G2 G3] [A3 C4 G4] | [F2 F3]/8 [A3 C4 G4] [E2 E3] [C2 C3] | [D2 D3]/8 [A3 D4 F4] [A2 A3] [A3 D4 F4] | [F2 F3]/8 [A3 D4 F4] [D2 D3] [D=2 D=3]
  }
  block 55..58 {
    pno.rh: [A4 C5 E5 A5]/8. [B4 C5 E5 A5]/16~ [B4 C5 E5 A5] [C5 E5] B4/8 | [A4 C5 E5 A5]/8. [B4 C5 E5 A5]/16~ [B4 C5 E5 A5] [C5 E5] B4 [C5 E5] | A4/16 D5 B4 D5 F A4 D5 F | B4/16 D5 F A4~ A F5 A=4 [E5 F5]
    pno.lh: [E2 E3]/8 [A3 C4 G4] [G2 G3] [A3 C4 G4] | [F2 F3]/8 [A3 C4 G4] [E2 E3] [C2 C3] | [D2 D3]/8 [A3 D4 F4] [A2 A3] [A3 D4 F4] | [F2 F3]/8 [A3 D4 F4] [D2 D3] [C2 C3]
  }
  block 59..62 {
    pno.rh: [B4 D=5 F5 B5]/8. [C5 D5 F5 B5]/16~ [C5 D5 F5 B5] [D5 F5] C5/8 | [B4 D=5 F5 B5]/8. [C5 D5 F5 B5]/16~ [C5 D5 F5 B5] [D5 F5] C5 [D5 F5] | r/16 E5 [B4 B5] E5 G [C5 C6]/8 E5/16 | [B4 B5]/16 E5 G [C5 C6]~ [C5 C6] E5 [B4 B5]/8
    pno.lh: [B1 B2]/8 [B3 D=4 A4] [D=2 D=3] [B3 D4 A4] | [F2 F3]/8 [B3 D=4 A4] [B2 B3] [B3 D4 A4] | [E2 E3]/8 [B3 E4 G4] [G2 G3] [B3 E4 G4] | [E2 E3]/8 [B3 E4 G4] [G2 G3] [B3 E4 G4]
  }
  block 63..67 {
    pno.rh: [D5 Fb5 D6]/8 [D5 Fb5 D6] [C5 Fb5 C6] [B4 Fb5 B5] | [A4 F=5]/16 D5 E [B4 G5]~ [B4 G5] B4 [A4 F5]/8 | [G=4 F5]/16 D5 E [Gb4 F5]~ [G4 F5] C5 [G4 E5] [F4 D5]~ | ending 1 { [F4 D5]/16 [A4 A5]/8 F5/16 [A4 A5] F5 [A4 A5] F5 :| } ending 2 { [F4 D5]/16 D5 F A [D5 D6]/8 r }
    pno.lh: G=3/16 B/8 D4/16 Fb D4 B3 G | [A2 A3]/8 [A3 D4 F=4] B2 [A3 B3 D=4] | [E3 B3 Db4]/8 [E3 B3 D4] [A3 C4] [A3 C4] | [D3 D4]/8 [A3 D4 F4] [A3 D4 F4] [D=2 D=3] | [D3 D4]/8 [A2 A3] [D2 D3] [C3 C4]
  }
}
key Ab major {
  block 68..71 {
    pno.rh: |: [A4 A5]/8 [A4 F5] [A4 A5] [A4 F5] | [F5 A5]/8 [F5 B5]/16 [F5 C6]~ [F5 C6] B5 A F | E5/16 F/8 [A4 C5]/16~ [A4 C5]/4 | r/16 E5 [A4 F5] C5 E [A4 F5]/8 C5/16
    pno.lh: [D3 D4]/8 [A3 D4 F4] [A3 D4 F4] [C3 C4] | [D3 D4]/8 [A3 D4 F4] [B2 B3] [B=2 B=3] | [C3 C4]/8 [A3 C4 E4] [A3 C4 E4] [E2 E3] | [A2 A3]/8 [E3 A3 C4] [E2 E3] [A=2 A=3]
  }
  block 72..75 {
    pno.rh: [G4 E5]/8 F5/16 [G4 B4]~ [G4 B4]/4 | r/16 D5 [G4 F5] B4 D5 [G4 F5]/8 [A4 C5]/16~ | [A4 C5]/16 E5 [A4 F5] C5 E [A4 F5]/8 [A4 C5]/16~ | [A4 C5]/16 E5 [A4 F5] C5 E [A4 F5]/8 E5/16
    pno.lh: [B2 B3]/8 [E3 G3 D4] [E2 E3] [A=2 A=3] | [B2 B3]/8 [E3 G3 D4] [E2 E3] [G2 G3] | [A2 A3]/8 [E3 A3 C4] [E2 E3] [E3 A3 C4] | [A2 A3]/8 [E3 A3 C4] [B2 B3] [C3 C4]
  }
  block 76..84 {
    pno.rh: [A4 A5]/8 [A4 F5] [A4 A5] [A4 F5] | [F5 A5]/8 [F5 B5]/16 [F5 C6]~ [F5 C6] B5 A F | A5/8 F E/16 A/8 [A4 C5]/16~ | [A4 C5]/16 E5 [A4 F5] C5 E [A4 F5]/8 [F4 A4]/16~ | [F4 A4]/16 B4 [F4 A4]/8 [Fb4 A4] [F4 B4]/16 [E4 A4]~ | [E4 A4]/16 B4 [E4 C5] A4 B [E4 C5]/8 [D=4 A4]/16~ | [D4 A4]/16 B4 [D=4 C5] A4 r [Db4 B4]/8 E4/16 | ending 1 { [C4 A4]/8 [E4 E5] [E4 E5] [E4 E5] :| } ending 2 { [C4 A4]/8 [G4 D5 E5] [A4 C5 E5 A5] }
    pno.lh: [D3 D4]/8 [A3 D4 F4] [A3 D4 F4] [C3 C4] | [D3 D4]/8 [A3 D4 F4] [B2 B3] [B=2 B=3] | [C3 C4]/8 [A3 C4 E4] [A3 C4 E4] [E2 E3] | [A2 A3]/8 [E3 A3 C4] [E2 E3] [E3 A3 C4] | [D2 D3]/8 [D2 D3] [B1 B2] [D=2 D=3] | [E2 E3]/8 [E3 A3 C4] [E2 E3] [E=2 E=3] | [F2 F3]/8 [F2 F3] [G2 G3] [G2 G3] | [A2 A3]/8 [E3 A3 C4] [B2 B3] [C3 C4] | [A2 A3]/8 [E2 E3] [A1 A2]
  }
}
```

**093a**

```
title "Lágrima"
time 3/4
tempo 4=76 "Andante"
part gt guitar
key E major {
  block 1..8 {
    gt.1: |: G4/4 A B | [D3 F4]/2. | G4/4 A B | [D3 F4]/2. | E5/4 D C | B4/4 rit { C4/8 E F A | G/4 C4/8 F B2 [A=3 D4] | [G3 E4]/2 r/4 } fine :|
    gt.2: E3/8 B F B G B | _/8 B A B B2 B3 | E3/8 B F B G B | _/8 B A B B2 B3 | C4/8 E B3 E4 A3 F4 | B3/8 G4 C/2 | B3/8 E4 A#3/4 _ | E3/4 E2 r
  }
}
key E minor {
  block 9..16 {
    gt.1: |: a-tempo G4/8 (C5 B4) E [A3 D#4 F4] G | [E2 E4]/2 _/4 | [G3 B3]/8 E5 A3 C5 F3 A4 | [B2 D#4 F4]/2 B3/8 F4 | G4/4 A B | (D5/8 C) B4 A G F | rit { E/4 F B3/8 A | [G3 E4]/2 r/4 } dc-al-fine :|
    gt.2: [E2 B3]/2 B2/4 | _/8 [A3 C4] [G3 B3] [F3 A3] [E3 G3] [F3 A3] | E2/4 A3 F | _/8 (B3 C4) B3 _/4 | E3/8 B F B G B | A2/2. | E4/8 [G3 B3] F4 [A3 C4] B2 D#3 | E3/4 E2 _
  }
}
```

**094a**

```
title "Clair de lune"
style romantic
final-rit on
time 9/8
tempo 4.=48 "Andante très expressif"
part pno piano
key Db major {
  block 1..14 {
    pno.rh.1: pp "con sordina" r/4 ([F5 Ab5]/8~ [F5 Ab5]/4. [Db5 F5]~ | [Db5 F5]/8) ([C5 Eb5] [Db5 F5] [C5 Eb5]/2.~ | [C5 Eb5]/8) ([Bb4 Db5] [C5 Eb5] tuplet 2:3 { Db5/8 F5~ F5 Db5~ } | Db5/8 [Ab4 C5] [Bb4 Db5] [Ab4 C5~]/2. | C5/8) (Bb4 C5 Bb4 Eb5 Bb4 Ab4 Bb4 Ab4~ | Ab4/8 Gb4 Ab4 Gb4/4. F4/4.~ | F4/8) (F4 Gb4 F4 Bb4 F4 Eb4 F4 Eb4~ | Eb4/8 Db4 Eb4 Db4/4. C4/4. | r/4. [F5 Ab5]/4. [Db5 F5]~ | [Db5 F5]/8) (Eb5 F5 Eb5/2.~ | Eb5/8) ([Db4 Db5] [Eb4 Eb5] [Ab4 Db5 Ab5]/4. [F4 Db5 F5~] | F5/8) (Eb5 F5 Eb5/4. Db5~ | Db5/8) (cresc { [Db4 Db5] [Eb4 Eb5] } tuplet 2:3 { [Bb4 Bb5]/8 [Ab4 Ab5]~ [Ab4 Ab5] [F4 F5~] } | F5/8 Eb5 F5 dim { tuplet 2:3 { Eb5/8 Db5~ Db5 Bb4) } }
    pno.rh.2: _/2. _/4. | _/2. _/4. | _/4. Bb4/2.~ | Bb4/8 _/1 | Gb4/2. Gb4/4. | Eb4/2. Eb4/4. | Db4/2.~ Db4/4. | Bb3/2. Ab3/4. | _/2. _/4. | r/8 [Gb4 Bb4]/4~ [Gb4 Bb4]/2. | _/8 Ab4/4 _/2. | r/8 [Gb4 Bb4]/4~ [Gb4 Bb4]/2. | _/8 Ab4/4 F5/2. | r/8 [F4 Bb4]/4~ [F4 Bb4]/2.
    pno.lh.1: clef treble pp r/8 [F4 Ab4]/4~ [F4 Ab4]/2. | [Gb4 A=4]/2.~ [Gb4 A4]/4. | [F4 Ab4]/2.~ [F4 Ab4]/4. | [Eb4 Gb4]/2.~ [Eb4 Gb4]/4. | Eb4/2. Eb4/4. | Db4/2. C4/4. | clef bass Bb3/2.~ Bb3/4. | Ab3/2. Gb3/4. | _/4 clef treble _/8 _/2. | clef bass r/8 [Db3 Gb3 Bb3 Db4]/4~ [Db3 Gb3 Bb3 Db4]/2. | r/8 ([F3 Ab3]/4 [Db4 F4]/4. [Ab3 Db4]) | r/8 [Db3 Gb3 Bb3 Db4]/4~ [Db3 Gb3 Bb3 Db4]/2. | r/8 cresc { [F3 Cb4]/4 } [Cb4 Db4 F4]/4.~ [Cb4 Db4 F4]/8 r r | r/8 Eb4/4~ dim { tuplet 2:3 { Eb4/8 Db4~ } Db4/4. }
    pno.lh.2: _/2. _/4. | _/2. _/4. | _/2. _/4. | _/2. _/4. | Db4/2. C4/4. | Bb3/2. A=3/4. | Ab3/2. Gb3/4. | F3/2. tuplet 2:3 { Eb3/8 Ab2~ } | ped ([Db2 Ab2]/8 [F3 Ab3] [F4 Ab4]~ [F4 Ab4]/2.) | ped [Gb2 Db3]/2. _/4. | ped [F2 Db3]/2. _/4. | ped [Gb2 Db3]/2. _/4. | ped Ab2/2.~ Ab2/4. | ped Bb2/8 [F3 Bb3]/4~ [F3 Bb3]/2.
  }
  block 15..24 {
    pno.rh.1: tempo 4.=48 "Tempo rubato" pp tuplet 2:3 { r/8 ([F5 Bb5 F6]-~ } [F5 Bb5 F6]/8 [Eb5 Bb5 Eb6]- [Eb5 Bb5 Eb6]- [Eb5 Bb5 Eb6]- [Db5 Bb5 Db6]- [Db5 Bb5 Db6]- | [Db5 Bb5 Db6]/8- [C5 Gb5 Bb5 C6]- [C5 Gb5 Bb5 C6]- tuplet 2:3 { [C5 Gb5 Bb5 C6]- [Db5 Bb5 Db6]- } [Bb4 Gb5 Bb5]/4.-) | tuplet 2:3 { r/8 ([F5 Bb5 F6]-~ } [F5 Bb5 F6]/8 [Gb5 Bb5 Gb6] [F5 Bb5 F6] [Eb5 Bb5 Eb6] [F5 Bb5 F6] [Eb5 Bb5 Eb6] | [Db5 Bb5 Db6]/8 [Eb5 Bb5 Eb6] [Db5 Bb5 Db6] tuplet 2:3 { [C5 Bb5 C6] acciaccatura { Eb6 } [Db5 Bb5 Db6] } [Bb4 Gb5 Bb5]/4.~ | accel "peu à peu cresc. et animé" { cresc { tuplet 6:9 { [Bb4 Gb5 Bb5]/8) ([Gb4 Gb5] [Ab4 Eb5 Ab5] [C5 C6] [Bb4 Gb5 Bb5] [Gb4 Gb5]) } | r/8 ([Gb4 C5 Eb5 Gb5]- [Gb4 C5 Eb5 Gb5]- [Gb4 C5 Eb5 Gb5]- [Gb4 C5 Eb5 Gb5]- [Ab4 C5 Eb5 Ab5]- [Gb4 C5 Eb5 Gb5]/4.-) } | cresc { tuplet 6:9 { r/8 ([Gb4 Gb5] [Ab4 Ab5] [Db5 Db6] [Bb4 Bb5] [Gb4 Gb5]) } | r/8 ([Gb4 Bb4 Eb5 Gb5]- [Gb4 Bb4 Eb5 Gb5]- [Gb4 Bb4 Eb5 Gb5]- [Gb4 Bb4 Eb5 Gb5]- [Ab4 C5 F5 Ab5]- [Gb4 Bb4 Eb5 Gb5]/4.-) } | cresc { tuplet 6:9 { r/8 ([Gb4 Gb5] [Ab4 Ab5] [Eb5 Eb6] [Db5 Db6] [Bb4 Bb5]) } | r/8 ([Bb4 Gb5 Bb5] [Bb4 Gb5 Bb5] [Bb4 Gb5 Bb5] [Bb4 Gb5 Bb5] [C5 Ab5 C6] [Bb4 Gb5 Bb5] [Db5 Bb5 Db6] [Eb5 Bb5 Eb6]) } }
    pno.rh.2: _/2. _/4. | _/2. _/4. | _/2. _/4. | _/2. _/4. | _/2. _/4. | _/2. _/4. | _/8. Db5/4. _/8. Gb5/4. | _/2. _/4. | _/8. [Bb4 Db5]/4. _/8. [Gb5 Bb5]/4. | _/2. _/4.
    pno.lh.1: pp tuplet 2:3 { r/8 clef treble ([F4 Gb4 Bb4]-~ } [F4 Gb4 Bb4]/8 [Eb4 Gb4 Bb4]- [Eb4 Gb4 Bb4]- [Eb4 Gb4 Bb4]- [Db4 Gb4 Bb4]- [Db4 Gb4 Bb4]- | [Db4 Gb4 Bb4]/8- [C4 Gb4 Bb4]- [C4 Gb4 Bb4]- tuplet 2:3 { [C4 Gb4 Bb4]- [Db4 Gb4 Bb4]- } [Bb3 Db4 Gb4]/4.-) | clef bass tuplet 2:3 { r/8 clef treble [F4 Gb4 Bb4]~ } [F4 Gb4 Bb4]/8 [Gb4 Bb4 Eb5] [F4 Gb4 Bb4] [Eb4 Gb4 Bb4] [F4 Gb4 Bb4] [Eb4 Gb4 Bb4] | [Db4 Gb4 Bb4]/8 [Eb4 Gb4 Bb4] [Db4 Gb4 Bb4] tuplet 2:3 { [C4 Gb4 Bb4] [Db4 Gb4 Bb4] } [Bb3 Eb4 Gb4]/4. | clef bass cresc { tuplet 6:9 { r/8 (Gb3 [Ab3 C4 Eb4] C4 [Bb3 Eb4 Gb4] Gb3) } | r/8 ([Gb3 C4 Eb4] [Gb3 C4 Eb4] [Gb3 C4 Eb4] [Gb3 C4 Eb4] [Ab3 C4 Eb4] [Gb3 C4 Eb4]/4.) } | cresc { tuplet 6:9 { r/8 ([Gb3 Bb3 Db4] Ab3 Db4 [Bb3 Db4 Gb4] Gb3) } | r/8 ([Gb3 Bb3 Eb4]- [Gb3 Bb3 Eb4]- [Gb3 Bb3 Eb4]- [Gb3 Bb3 Eb4]- [Ab3 C4 F4]- [Gb3 Bb3 Eb4]/4.-) } | cresc { tuplet 6:9 { r/8 ([Gb3 Bb3 Db4] Ab3 Eb4 [Db4 Gb4 Bb4] Bb3) } | r/8 [Bb3 Db4 Gb4] [Bb3 Db4 Gb4] [Bb3 Db4 Gb4] [Bb3 Db4 Gb4] [C4 Eb4 Ab4] [Bb3 Db4 Gb4] clef treble [Db4 Gb4 Bb4] [Eb4 Gb4 Bb4] }
    pno.lh.2: ped [Eb1 Eb2]/2. _/4. | _/2. _/4. | ped [Eb1 Eb2 Bb2]/2. _/4. | _/2. _/4. | ped [Ab1 Ab2]/2. _/4. | ped [A=1 A=2]/2. _/4. | ped [Bb1 Bb2]/2. _/4. | ped [C2 C3]/2. _/4. | ped [Db2 Db3]/2. _/4. | ped [Eb2 Eb3]/2. _/4.
  }
  block 25..26 {
    pno.rh: "dim. molto" dim { 8va { [Ab5 Db6 Ab6]/2.- [Ab5 Db6 Ab6]/4.- | [Ab5 Db6 Ab6]/2.- } [Ab4 Eb5 Ab5]/4. }
    pno.lh: dim { ped ([F4 Ab4 Db5 F5]/2.- ped [Fb4 Ab4 Bb4 Db5 Fb5]/4.- | ped [Eb4 Gb4 Ab4 Db5 Eb5]/2.-) ped [Ab3 Eb4 Gb4 C5]/4. }
  }
  block 27..36 {
    pno.rh.1: tempo 4.=56 "un poco mosso" pp ([F4 Ab4]/2. [Ab4 Cb5]/4 Db5/8) | ([F4 Ab4]/2. [Ab4 Cb5]/4 Ab4/8) | cresc { ([F4 Db5]/4 [Ab4 Eb5]/8 [Db5 F5]/4. [F4 Db5]/4 [Db5 F5]/8) } | ([Eb5 G=5]/8 [Db5 F5] [Bb4 Db5] [Bb4 Db5]/4.) _/4. | p (Bb4/2. cresc { C5/4 F5/8) } | p (Bb4/2. cresc { C5/4 F5/8) } | (Gb5/4.~ tuplet 4:6 { Gb5/8 F5 D=5 Eb5 } | Bb5/2. Ab5/4.) | cresc { ([F5 Ab5]/2. [Ab5 Cb6]/4 Db6/8) | ([F5 Ab5]/2. [G#5 B=5]/4 G#5/8) }
    pno.rh.2: _/2. _/4. | _/2. _/4. | _/2. _/4. | _/4. (G=4/8 F4 Db4 Db4/8. Bb3) | _/2. _/4 Ab4/16 F4 | _/2. _/4 Ab4/16 F4 | _/4. Gb5/16 Gb4 Bb4 F5 Gb4 Bb4 D=5 Gb4 Bb4 Eb5 Gb4 Bb4 | _/2. _/4. | _/2. _/4. | _/2. _/4.
    pno.lh.1: clef bass pp (Db2/16 Ab2 Db3 F3 Ab3 Db4) (F2 C3 F3 Ab3 C4 F4) (Ab2 Fb3 Ab3 Cb4 Fb4 Ab4) | (Db2/16 Ab2 Db3 F3 Ab3 Db4) (F2 C3 F3 Ab3 C4 F4) (Ab2 Fb3 Ab3 Cb4 Ab4 Fb4) | cresc { (Db2/16 Ab2 Db3 F3 Ab3 Db4 F4 Ab4 F4 Db4 Ab3 F3 Ab3 F3 Db3 Ab2 Db3 Ab2) } | (Eb2/16 Bb2 Eb3 G=3 Bb3 Eb4 G=4 Eb4 Bb3 G=3 Eb3 Bb2 Eb2 Bb2 Eb3 G=3 Eb3 Bb2) | p (Ab2/16 Eb3 Gb3 Bb3 C4 Gb4) (Gb2 Db3 Gb3 Bb3 Db4 Gb4) cresc { (F2 C3 F3 Ab3 C4/8) } | p (Ab2/16 Eb3 Gb3 Bb3 C4 Gb4) (Gb2 Db3 Gb3 Bb3 Db4 Gb4) cresc { (F2 C3 F3 Ab3 C4/8) } | (Eb2/16 Bb2 Eb3 Gb3 Bb3 Eb4) _/2. | clef treble (D=4/16 Gb4 Bb4 Bb4 Gb5 Bb5) (Eb4 Gb4 Bb4 Bb4 Gb5 Bb5) (C4 E=4 Ab4 C5 E=5 Ab5) | clef bass cresc { (Db3/16 Ab3 Db4 F4 Ab4 Db5) (Ab3 C4 F4 Ab4 C5 F5) (Cb4 Fb4 Ab4 Cb5 Fb5 Ab5) | (Db3/16 Ab3 Db4 F4 Ab4 Db5) (Ab3 C4 F4 Ab4 C5 F5) (B=3 E=4 G#4 B=4 G#5 E=5) }
    pno.lh.2: ped Db2/4. ped F2 ped Ab2 | ped Db2/4. ped F2 ped Ab2 | ped _/2. _/4. | ped _/2. _/4. | ped Ab2/4. ped Gb2 ped F2 | ped Ab2/4. ped Gb2 ped F2 | ped Eb2/4. ped tuplet 4:6 { (Gb4/8 F4 D=4 Eb4) } | ped D=4/4. ped Eb4 ped Ab3 | ped Db3/4. ped F3 ped Ab3 | ped Db3/4. ped F3 ped G#3
  }
}
key C# minor {
  block 37..42 {
    pno.rh.1: accel "En animant" { "più cresc." cresc { (C#6/4 G#5/8) (E6/4 C#6/8) (G#6/4 E6/8) | (G#6/4. F#6/2.) | (F#6/2. A6/4 C#7/8) | (F#5/2. A5/4 C#6/8) } } | f ([C#6 E6]/8 [B5 D#6] [A5 C#6] tuplet 2:3 { [G#5 B5] [F#5 A5]~ } [F#5 A5]/8 [E5 G#5] [D#5 F#5]) | "dim." dim { ([C#5 E5]/8 [B4 D#5] [A4 C#5] [G#4 B4] [F#4 A4] [E4 G#4]~ [E4 G#4] [D#4 F#4] [C#4 E4]) }
    pno.rh.2: C#6/8. C#5/16 G#5 E5 E6/8. E5/16 C#6 G#5 G#6/8. G#5/16 E6 B5 | _/2. _/4. | _/2. _/4. | _/2. _/4. | _/2. _/4. | _/2. A3/4.
    pno.lh.1: clef treble cresc { (C#4/16 E4 G#4 B4/8.) (E4/16 G#4 B4 C#5/8.) (G#4/16 B4 C#5 E5/8.) | (G#4/16 A4 C#5 G#5 C#6 A5) (F#4/16 A4 C#5 F#5 C#6 A5) (F#4/16 A4 C#5 F#5 C#6 A5) | (F#4/16 A4 C#5 F#5 C#6 A5) (F#4/16 A4 C#5 F#5 C#6 A5) (E4/16 A4 C#5 E5 C#6 C#5) | (B3/16 D#4 F#4 F#4 C#5 A4) (A3 C#4 E4 F#4 C#5 A4) (G#3 C#4 E4 A4 E5 A5) } | f (F#3/16 C#4 E4 F#4 A4 C#5 E5 F#5 E5 C#5 A4 F#4) (E4 F#4 E4 C#4 A3 F#3) | clef bass dim { (F#2/16 C#3 E3 F#3 A3 C#4 E4 C#4 A3 F#3 E3 C#3) (F#2 C#3 F#2 C#3 F#2 C#3) }
    pno.lh.2: ped B3/4. ped C#4 ped E4 | ped G#4/4. ped F#4 ped E#4 | ped E=4/4. ped D#4 ped C#4 | ped B3/4. ped A3 ped G#3 | ped F#3/2.~ F#3/4. | ped _/2. _/4.
  }
}
key Db major {
  block 43..50 {
    pno.rh.1: tempo 4.=50 "Calmato" pp ([Db4 Eb4]/2. [Eb4 Gb4]/4 [Eb4 Gb4 Bb4]/8) | ([Db4 Eb4]/2. [Eb4 Gb4]/4 [Eb4 Gb4~ Bb4~]/8 | [Db4 Gb4 Bb4]/8) ([Ab4 C5 F5] [Gb4 Bb4 Eb5] [Gb4 Bb4]/4. [Gb4 Ab4]) | ([Db4 Gb4 Bb4]/8 [Ab4 C5 F5] [Gb4 Bb4 Eb5] [Gb4 Bb4]/4. [Gb4 Ab4]) | (Eb5/2. Gb5/4 Bb5/8) | (Eb5/2. Gb5/4 Bb5/8) | (Eb6/2.~ Eb6/4.~ | Eb6/4. Db6 Eb6)
    pno.rh.2: (Gb3/4 Ab3/8 Bb3/4 Db4/8 C4/4.) | (Gb3/4 Ab3/8 Bb3/4 Db4/8 C4/4.) | _/4. Db4/8 Bb3 Db4 Bb3 C4 Eb4 | _/4. Db4/8 Bb3 Db4 Bb3 C4 Eb4 | Eb5/16 (Eb4 Gb4 Bb4 Gb4 Eb4) r (Eb4 Gb4 Bb4 Gb4 Eb4) _/4. | Eb5/16 (Eb4 Gb4 Bb4 Gb4 Eb4) r (Eb4 Gb4 Bb4 Gb4 Eb4) _/4. | _/2. _/4. | _/2. _/4.
    pno.lh.1: pp (Ab2/16 Eb3 Ab2 Eb3 Ab2 Eb3 Ab2 Eb3 Ab2 Eb3 Ab2 Eb3 Ab2 Eb3 Ab2 Eb3 Ab2 Eb3 | Ab2/16 Eb3 Ab2 Eb3 Ab2 Eb3 Ab2 Eb3 Ab2 Eb3 Ab2 Eb3 Ab2 Eb3 Ab2 Eb3 Ab2 Eb3) | (Ab2/16 Eb2 Ab2 Eb3 Ab2 Eb3 Ab3 Eb3 Ab3 Eb4 Ab3 Eb3 Ab3 Eb3 Ab2 Eb3 Ab2 Eb2) | (Ab2/16 Eb2 Ab2 Eb3 Ab2 Eb3 Ab3 Eb3 Ab3 Eb4 Ab3 Eb3 Ab3 Eb3 Ab3 Eb3 Ab3 Eb3) | Db4/2. (C4/16 Eb4 Gb4 Bb4 C5 Eb5) | Db4/2. (C4/16 Eb4 Gb4 Bb4 C5 Eb5) | clef treble (Gb4/16 Bb4 Db5 Eb5 Gb5 Bb5) (Gb4 Bb4 Db5 Eb5 Gb5 C6) (Gb4 Bb4 Db5 Eb5 Gb5 Bb5) | (Gb4/16 A=4 Db5 Eb5 Gb5 A=5) (Gb4 A=4 Db5 Eb5 Gb5 Cb6) (Gb4 A=4 Db5 Eb5 Gb5 A=5)
    pno.lh.2: ped _/2. _/4. | ped _/2. _/4. | ped _/2. _/4. | ped _/2. _/4. | ped (Gb3/4 Ab3/8 Bb3/4 Db4/8 C4/4.) | ped (Gb3/4 Ab3/8 Bb3/4 Db4/8 C4/4.) | ped Gb4/2.~ Gb4/4. | ped Gb4/2. Gb4/4.
  }
  block 51..54 {
    pno.rh: tempo "Tempo I" ppp r/4 r/8 8va { ([F6 Ab6]/4. F6~ | F6/8 [C6 Eb6] [Db6 F6] [C6 Eb6]/2.~ | [C6 Eb6]/8) ([Bb5 Db6] [C6 Eb6] tuplet 2:3 { [Bb5 Db6] [Db6 F6]~ [Db6 F6] [Bb5 Db6]~ } | [Bb5 Db6]/8 [Ab5 C6] [Bb5 Db6] [Ab5 C6]/2.) }
    pno.lh.1: ppp (F4/16 Ab4 C5 F5 Ab5 C6) r/4 r/8 r/4 r/8 | (F4/16 A=4 C5 Eb5 F5 A=5) r/4 r/8 r/4 r/8 | (F4/16 Ab4 Bb4 Db5 F5 Ab5) r/4 r/8 r/4 r/8 | (Eb4/16 Gb4 Ab4 C5 Eb5 Gb5) r/4 r/8 r/4 r/8
    pno.lh.2: ped F4/2.- F4/4.- | ped F4/2.- F4/4.- | ped F4/2.- F4/4.- | ped Eb4/2.- Eb4/4.
  }
  block 55..65 {
    pno.rh.1: r/8 ([Gb5 Bb5] [Ab5 C6] Bb5 Eb6 Bb5 Ab5 Bb5 Ab5~ | Ab5/8) ([Eb5 Gb5] [F5 Ab5] [Eb5 Gb5]/4. [A=4 F5~] | F5/8) ([Db5 F5] [Eb5 Gb5] F5 Bb5 F5 Eb5 F5 Eb5~ | Eb5/8 [Bb4 Db5] [C5 Eb5] [Bb4 Db5]/4. [Ab4 C5]) | pp r/4 r/8 ([F5 Ab5]/4. [Db5 F5]~ | [Db5 F5]/8) (Eb5 F5 Eb5/2.~ | Eb5/8) ([Db4 Db5] [Eb4 Eb5] [Ab4 F5 Ab5]/4. [F4 Db5 F5~] | F5/8) (Eb5 F5 Eb5/4. Db5) | r/8 (Db4 Eb4 [F4 Bb4]/4. [Ab3 Db4 F4]) | r/8 (Gb4 Ab4 [Bb4 Db5]/4. [Db4 Gb4 Bb4]) | r/8 (Bb4 C5 [C5 F5]/4. [C4 Gb4 Ab4])
    pno.rh.2: _/4. Gb5/4. F5~ | F5/8 _/1 | _/4. Db5/4. Db5 | _/2. _/4. | _/2. _/4. | r/8 [Gb4 Bb4]/4~ [Gb4 Bb4]/2. | _/8 Ab4/4 _/2. | r/8 [F4 Bb4]/4~ [F4 Bb4]/2. | _/8 (Ab3/4 Db4/4.) _/4. | _/8 ([Bb3 Db4]/4 Gb4/4.) _/4. | _/8 ([C4 Gb4]/4 Ab4/4.) _/4.
    pno.lh.1: (Db4/16 Eb4 Gb4 Bb4 Db5 Eb5) r/4 r/8 [C4 Eb4 F4 Ab4 C5]/4. | clef bass (C3/16 Gb3 Bb3 C4 Eb4 Gb4) Bb4/4. [C4 Eb4]/4. | clef treble (Ab3/16 Bb3 Db4 F4 Ab4 Bb4) r/4 r/8 [Gb3 Bb3 Db4 Eb4]/4. | clef bass (F3/16 Ab3 Bb3 Db4 F4 Ab4) r/4 r/8 [Gb3 C4]/4. | pp [Db2 Ab2]/8 [F3 Ab3] clef treble [F4 Ab4]~ [F4 Ab4]/2. | clef bass r/8 [Db3 Gb3 Bb3 Db4]/4~ [Db3 Gb3 Bb3 Db4]/2. | r/8 [F3 Ab3]/4 [Db4 F4]/4. Db4 | r/8 Eb4/4~ Eb4/4. Db4 | _/2. _/4. | _/4. (Eb3 Eb4) | (tuplet 2:3 { Ab2/8 Eb3 } clef treble Ab5/4. clef bass Ab3)
    pno.lh.2: ped (Db4/2. ped C4/4.) | ped (C3/2. ped F3/4.) | ped (Ab3/2. ped Gb3/4.) | ped F3/2. ped tuplet 2:3 { Eb3/8 Ab2 } | ped _/4. Cb4/2.!accent | ped [Gb2 Db3]/2. _/4. | ped Ab2/4. Cb4/2. | ped Bb2/8 [F3 Bb3]/4~ [F3 Bb3]/2. | ped F2/2.~ F2/4. | ped Eb2/2. _/4. | ped Ab2/2. _/4.
  }
  block 66..72 {
    pno.rh.1: pp "morendo jusqu'à la fin" R | r/4 r/8 (Cb5/4. Db5) | R | r/4 r/8 (Cb6/4. Db6) | dim { (Cb6/4. Db6 Fb6) | [F6 Ab6]/2.~ [F6 Ab6]/4. } | ppp [Ab5 Db6 F6 Ab6]/2. r/4 r/8
    pno.rh.2: _/2. _/4. | _/4. Ab4/4. Fb4 | _/2. _/4. | _/4. Ab5/2. | Ab5/2. _/4. | _/2. _/4. | _/2. _/4.
    pno.lh.1: pp (Db2/16 Ab2 Db3 F3 Ab3 Db4) (F2 C3 F3 Ab3 C4 F4) (Db2 Ab2 Db3 F3 Ab3 Db4) | (F2/16 C3 F3 Ab3 C4 F4) (Ab2 Fb3 Ab3 Cb4 Fb4 Gb4 Ab4/4.) | (Db3/16 Ab3 Db4 F4 Ab4 Db5) (F3 C4 F4 Ab4 C5 F5) (Db3 Ab3 Db4 F4 Ab4 Db5) | (F3/16 C4 F4 Ab4 C5 F5) clef treble (Ab3 Cb4 Fb4 Ab4 Cb5 Fb5~ Fb5/4.) | dim { (Ab3/16 Cb4 Fb4 Ab4 Cb5 Fb5~ Fb5/4.) clef bass Ab2/4. | (Db2/16 Ab2 Db3 F3 Ab3 Db4 clef treble F4/8 Ab4 Db5 F5 Ab5 Db6) } | ppp [Db4 Ab4 Db5 F5]/2. r/4 r/8 *
    pno.lh.2: ped Db2/4. ped F2 ped Db2 | ped F2/4. ped Ab2/2. | ped Db3/4. ped F3 ped Db3 | ped F3/4. ped Ab3/2. | ped Ab3/2. _/4. | ped Db2/2. _/4. | ped _/2. _/4.
  }
}
```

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
| `tools/oracle.py` (F120) | a key that two voices strike was the upper voice's, however long the lower one held it; a key that both hands strike was expected twice in the loudness of the MIDI file | it belongs to the voice that holds it longer, and is expected once, as loud as the louder hand's (0.12, D3 and Q17) |
| "Try this music" in the playground | the *Maple Leaf Rag* without its repeats | the texts above, and *Lágrima* |
| Core IR invariants on bars | every bar is full, or free | also an upbeat, and short bars where the joins fit (D3) |
| Playground tests that read "Bar 5 of 28" or the heading | one pass; 0.12 | with the pass, where there is one; 0.13 |
| Fixtures and snapshots of E0120, which lists the marks | ten marks | also `!marcato` and `!staccatissimo` (D10) |
| Snapshots of tied trills | *tr* | *tr* and the wavy line (D9) |

`compile(source)` keeps its form. No other approved score or sound changes.

## 7. Done means

F108 to F120 pass `./verify` with evidence; the evaluator's findings are fixed or accepted by Marshall; `VERIFY.md` is written; Marshall finds the scores right, apart from the differences listed, and the performances musical, and approves 0.13 at Gate B in their own words.
