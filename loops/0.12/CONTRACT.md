# Version 0.12 contract: Für Elise, the Nocturne in E flat, and a piece each for cello and guitar

**Status: APPROVED by Marshall at Gate A on 2026-12-27** ("approve the 0.12 contract, start with tuplets"). Marshall answered Q1 to Q11 on December 27, "approve all recommendations, write the full texts of both pieces", and asked for a complete piece for cello and one for guitar. All four texts are in section 6. The choices made while writing them, Q12 to Q14, were answered the same day.

**Process:** the same loop as 0.1 to 0.11: a contract approved by Marshall (Gate A), one feature per session checked by `./verify`, an independent evaluation, then `VERIFY.md` and Gate B. Scope: "0.12" of the implementation plan.

## 1. Goal

Two complete pieces, Beethoven's *Für Elise* (WoO 59) and Chopin's Nocturne in E flat (Op. 9 No. 2), look like a printed edition and sound played. The version adds the notation they need and little else. Two more complete pieces test the other instruments: the Prelude of Bach's first cello suite, and the Mexican folk song *La Cucaracha* for guitar.

**What reading both scores showed (December 27).** The plan names tuplets, two voices, pedal, runs and free bars. The two scores also use four things no version had listed: `8va`, changes of clef, small notes that end a trill, and a turn with accidentals of its own. Bar numbers of the Nocturne in this table are the edition's; in our text they are one higher, because the upbeat is a bar of its own.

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
- **The four pieces** (D12) and the **playground** for 0.12 (D13).

## 3. Out of scope (later versions)

Repeat signs, first and second endings, D.C., D.S. and coda, and with them the upbeat: Marshall, 2026-12-27, "keep it in 0.13". So each repeated section of *Für Elise* is written once, and both pieces start with a full bar that begins with rests. Words such as *dolce* and *poco rubato* (0.13). Also: more than two voices on a staff; voices that cross from one hand's staff to the other; a slur inside another slur, or from one block to the next; the marcato sign (a wedge) and the staccatissimo stroke, which the Nocturne has in a few places (Q9); half pedal and the soft pedal; the wavy line of a long trill (Q10); a cresc. printed as a word; `sf` on a small note; fingers, which in both editions are the editor's.

## 4. Decisions

The spellings were approved with Q1 to Q8.

| # | Decision | What |
| --- | --- | --- |
| D1 | Tuplets (Q1) | `triplet { C5/8 D E }` is three in the time of two. Any other: `tuplet 5:4 { … }`, five in the time of four, the two numbers musicians say. The lengths inside are the printed ones, and carry in and out as usual. The rules are below |
| D2 | Runs (Q2) | `run 3/8 { E5 F G A … }`: the notes share the stated span evenly. No lengths inside: the compiler chooses the printed one, and prints the count. For runs whose number fits nothing |
| D3 | Two voices (Q3) | One line for each: `pno.lh.1:` is the upper voice, stems up, `pno.lh.2:` the lower, stems down. On a part with one staff, `melody.1:` and `melody.2:`. A block has `pno.lh:` or both numbered lines. Two voices at most |
| D4 | Hidden rests | `_` is silent and prints nothing; its length works as that of `r` does, carrying included. A bar in which one voice has only `_` prints like a bar with one voice. Only on a numbered line or in a free bar, where the Nocturne has one |
| D5 | Pedal (Q4) | `ped` presses the pedal and `*` lifts it, the two printed signs, each a word of its own before the note where it happens; `*` may also stand before a barline or at the end of the line. A `ped` while the pedal is down is a change: up and down again. Either hand may write it; it is for the whole piano |
| D6 | Free bars (Q5) | `block 32 free { … }`: its bars need not fill the time signature. The staves may differ in length; the bar is as long as the longest, and the last note of a shorter one sounds until then |
| D7 | Small notes (Q5) | `small { … }` prints its notes at the size of grace notes. They have their full length, unlike grace notes |
| D8 | `8va` (Q6) | `8va { … }` prints the notes an octave lower under the usual dashed line, and `8vb { … }` an octave higher. The text always names the notes that sound. The braces close on their line, and may stand inside a tuplet's. Two `8va` with no note or rest between them print as one line, also from block to block |
| D9 | Clefs (Q6) | `clef treble` or `clef bass`, before a note, holds on that staff until the next one. The notes in the text do not change |
| D10 | The end of a trill (Q7) | `F5/4.!tr trill-end { E5 F }`: one to four small notes that end it. They sound as fast as the trill, inside the note's own length, and the next note is on time. They are written notes for accidentals, as grace notes are |
| D11 | Ornaments with accidentals (Q8) | `C5/4!turn[Db B=]`: the note above, then the note below, printed as signs over and under the turn. `!tr[Eb]`, `!prall[Eb]` and `!mordent[B=]` take one. They must be the neighbouring letters. The signs are for the ornament alone: a later D in the bar is not flat |
| D12 | The four pieces (Q9, Q12, Q13) | Section 6. The piano pieces follow their editions: notes, lengths, ornaments, small notes, slurs, dynamics, hairpins and pedal; fingers are left out. As in 0.11, encodings are only compared with, not copied. The cello piece needs nothing new; the guitar piece has two voices |
| D13 | Playground | The heading says 0.12, All syntax gains a 0.12 section, and the four pieces join "Try this music". Highlight, Spotlight, the line and Follow work with every new sign |

**Tuplets (D1).**

1. Braces with notes of one written length may hold several groups: `triplet { A3/16 C4 E A C5 E D C B4 }` is three triplets, each with its number. With mixed lengths, one pair of braces is one group: `triplet { G5/4 F/8 }`.
2. The group must add up: three (or a multiple) of a written length for a triplet. If not, the message names what is missing, in lengths.
3. Rests, chords, ties, marks, ornaments, dynamics and grace notes work inside. A group stays inside one bar. Tuplets do not hold tuplets.
4. Each group has its own beam. It prints its number, and a bracket when no beam joins all its notes. Positions are exact fractions; only the MIDI file rounds, down to whole ticks, and no gap or overlap comes of it.

**Runs (D2).** The printed length is the one with which the notes, played as written, would take at least the span and less than twice it: 11 notes in `3/4` are eighths with an 11. A run whose notes fit exactly prints no number. 2 to 64 notes, no rests; a chord counts as one.

**Voices (D3).**

1. Each line reads by itself: its own running octave and length, `q`, ties, slurs and marks. A sign written on one line does not reach the other; the score prints every sign that a reader of the staff needs (this replaces rule A5, Q3b).
2. Dynamics, hairpins and `clef` belong to the staff and are written on line 1, where `_` can carry them: `p _/4`.
3. A key that both voices strike at one moment sounds once, as long as the longer note. A key struck in one voice while the other still holds it is handled as for the two hands today.
4. Stems point up for line 1 and down for line 2 only where both have a note or a printed rest. Where one has `_`, the other prints as if it were alone.
5. The voices of a hand are equally loud. A melody that a pianist would bring out waits for the performance release (0.17).

**Pedal (D5).** While it is down, every note of the part goes on sounding until the pedal comes up. The MIDI file says so with the usual pedal message (64), so other players follow it too. At one moment the order is: old notes end, pedal up, pedal down, new notes. A pedal still down at the end of the piece comes up there. Only for the piano. `*` may stand on the other hand's line, which bar 33 of the Nocturne needs: the left hand's text ends before the bar does.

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
| F102 | The Nocturne; the two trill endings of the Mozart (Q11) | `080a`, `067a` | F92, F94 to F100 |
| F103 | Bach, Prelude for cello | `081a` | none |
| F104 | La Cucaracha, for guitar | `082a` | F94 |
| F105 | `spec/errors.md` has every new code; the playground for 0.12 (D13) | P73 to P80 | F101 to F104 |
| F106 | Bug fix: a key that both hands strike at one moment sounds once (Q17) | `083a`, `083b` | none |
| F107 | `style romantic`, for the performance (D14 to D16, Q20, Q21) | `084a` to `084h`, `084-E0118`, `084-E0119`, `084-E0201`, `084-E0203`, `080a` | F102 |

Each new rule also gets one fixture for each mistake it can catch. Its code and message are written with the feature, in the style of `spec/errors.md`, and shown to Marshall before the feature is closed.

## 6. Expected results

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

### The four pieces (F101 to F104)

`expected.notes` is written from the texts and the prints below, not from the compiler's output. Marshall compares each score with its edition at Gate B, and listens.

| Fixture | Piece | Followed | How the text was checked |
| --- | --- | --- | --- |
| 079a | Beethoven, *Für Elise*, 104 bars | Breitkopf & Härtel, *Beethovens Werke*, series 25 no. 298, 1888 | Typed from the print. 889 of 890 notes agree with the Mutopia encoding (public domain) in pitch, place and length; the other, and one the encoding has and we do not, follow the print |
| 080a | Chopin, Nocturne Op. 9 No. 2, 35 bars | Schirmer, New York, 1881 (edited by Kullak), from the Library of Congress | Typed from the print. 1,216 of 1,231 notes agree with the Mutopia encoding, which was only compared with. The other 15 are explained below, after the first edition of 1833 |
| 081a | Bach, Cello Suite No. 1, Prelude, 42 bars | The notes on which the encodings agree; slurs after Schirmer, 1916, as encoded by Mutopia (public domain) | All 656 notes agree with Mutopia, 655 with a second, independent encoding; the other is the B flat in bar 26, which a third encoding also has. It compiles with 0.11 today, without errors or hints |
| 082a | *La Cucaracha*, traditional, 32 bars | The tune as printed in Carl Sandburg's *The American Songbag*, 1927 | The tune was read from the print, in its key. The second voice, bass and chords, is ours; the song is written twice, the second time with broken chords in the verse. A script found a fingering within the first five frets for every moment |

**Where the scores will differ from the prints:**

- **Both piano pieces:** each repeated section once, with its second ending; a full bar for the upbeat, and a full last bar in *Für Elise*; every triplet has its 3, where the print stops after the first few. The small notes that end a trill have no slur. A hairpin or accent sign that only the right hand has stands above it, not between the staves.
- **Für Elise:** the small B flat in bar 27 has the flags of a 64th, because an appoggiatura is shorter than its note.
- **Nocturne, words:** *espressivo dolce*, *poco rubato*, *sempre*, *dolcissimo*, *con forza*, *stretto*, *senza tempo*, *smorzando* and "Coda" are missing. *Più p* is `pp`; *poco ritard.* and *poco rall.* are `rit`; "Tempo I" is *a tempo*; *cresc.* and *dimin.* are part of the hairpins.
- **Nocturne, signs:** the marcato and staccatissimo signs are an accent and a staccato, and the staccatissimo in bar 31 is a staccato. `sf` stands on the note after the small ones. Where one slur lies inside another, or two share a note, only one is written there.
- **Nocturne, bar 25** (24 in the edition): both the 1881 print and the first edition have one 32nd too many in this bar. The last three small-beamed notes, G F E flat, are 64ths here, so every note stays and the bar is right.
- **Nocturne, bar 31** (30 in the edition): the last chord of the left hand has C natural. The print has no sign there, which would make it C flat against the C natural of the right hand; the same chord in bar 28 has C natural.
- **Cello:** the fermata of bar 22 is on the end of the tied D, as rule R31 has it. Bars 33 to 36 are written as one voice.

**079a**

```
title "Für Elise"
time 3/8
tempo 4=72 "Poco moto"
part pno piano
block 1..9 {
  pno.rh: pp r/4 E5/16 D# | E D# E B4 D=5 C | A4/8 r/16 C4 E A | B/8 r/16 E G# B | C5/8 r/16 E4 E5 D# | E D# E B4 D=5 C | A4/8 r/16 C4 E A | B/8 r/16 E C5 B4 | A/8 r/16 B C5 D
  pno.lh: pp r/4. | R | ped A2/16 E3 A r r/8 * | ped E2/16 E3 G# r r/8 * | ped A2/16 E3 A r r/8 * | R | ped A2/16 E3 A r r/8 * | ped E2/16 E3 G# r r/8 * | A2/16 E3 A r r/8
}
block 10..16 {
  pno.rh: E5/8. G4/16 F5 E | D/8. F4/16 E5 D | C/8. E4/16 D5 C | B4/8 r/16 E E5 r | r E E6 r r D#5 | E/8 r/16 D# E D# | E D# E B4 D=5 C
  pno.lh: ped C3/16 G C4 r r/8 * | ped G2/16 G3 B r r/8 * | ped A2/16 E3 A r r/8 | E2/16 E3 E4 r r clef treble (E | E5) r r D# E r * | r D# E r r/8 | R
}
block 17..23 {
  pno.rh: A4/8 r/16 C4 E A | B/8 r/16 E G# B | C5/8 r/16 E4 E5 D# | E D# E B4 D=5 C | A4/8 r/16 C4 E A | B/8 r/16 E C5 B4 | A/8 r/16 [E4 C5] [F4 C5] [E4 G4 C5]
  pno.lh: clef bass ped A2/16 E3 A r r/8 * | ped E2/16 E3 G# r r/8 * | ped A2/16 E3 A r r/8 * | R | ped A2/16 E3 A r r/8 * | E2/16 E3 G# r r/8 | A2/16 E3 A [Bb3 C4] [A3 C4] [G3 Bb3 C4]
}
block 24..30 {
  pno.rh: acciaccatura { F4 A } C5/4 F/16. E/32 | (E/8 D) Bb5/16. A/32 | (A/16 G F E D C) | Bb4/8 A appoggiatura { Bb4 } A/32 G A Bb | C5/4 D/16 D# | E/8. E/16 F A4 | C5/4 D/16. B4/32
  pno.lh: F3/16 A C4 A3 C4 A3 | F Bb D4 Bb3 D4 Bb3 | F E4 [F3 G Bb] E4 [F3 G Bb] E4 | F3 A C4 A3 C4 A3 | F A C4 A3 C4 A3 | E A C4 A3 [D3 D4] F3 | G E4 G3 F4 G3 F4
}
block 31..36 {
  pno.rh: C5/32 G G4 G5 A4 G5 B4 G5 C G D G | E G C6 B5 A G F E D G F D | C G G4 G5 A4 G5 B4 G5 C G D G | E G C6 B5 A G F E D G F D | E F E D# E B4 E5 D# E B4 E5 D# | E/8. B4/16 E5 D#
  pno.lh: clef treble [C4 E]/8 r/16 [F4 G] [E4 G] [D4 F G] | [C4 E G]/8 clef bass [F3 A] [G3 B] | clef treble C4/8 r/16 [F4 G] [E4 G] [D4 F G] | [C4 E]/8 clef bass [F3 A] [G3 B] | [G#3 B] r r | R
}
block 37..45 {
  pno.rh: E5/8. (B4/16 E5) (D# | E) (D# E) (D E) (D | E) D# E B4 D=5 C | A4/8 r/16 C4 E A | B/8 r/16 E G# B | C5/8 r/16 E4 E5 D# | E D# E B4 D=5 C | A4/8 r/16 C4 E A | B/8 r/16 E C5 B4
  pno.lh: R | R | R | A2/16 E3 A r r/8 | ped E2/16 E3 G# r r/8 * | ped A2/16 E3 A r r/8 * | R | ped A2/16 E3 A r r/8 * | ped E2/16 E3 G# r r/8 *
}
block 46..53 {
  pno.rh: A4/8 r/16 B C5 D | E/8. G4/16 F5 E | D/8. F4/16 E5 D | C/8. E4/16 D5 C | B4/8 r/16 (E E5) r | r (E E6) r r (D#5 | E) r r D# E D# | E D# E B4 D=5 C
  pno.lh: A2/16 E3 A r r/8 | ped C3/16 G C4 r r/8 * | G2/16 G3 B r r/8 | A2/16 E3 A r r/8 | ped E2/16 E3 E4 r r clef treble (E | E5) r r (D# E) r * | r (D# E) r r/8 | R
}
block 54..60 {
  pno.rh: A4/8 r/16 C4 E A | B/8 r/16 E G# B | C5/8 r/16 E4 E5 D# | E D# E B4 D=5 C | A4/8 r/16 C4 E A | B/8 r/16 E C5 B4 | A/8 r r
  pno.lh: clef bass A2/16 E3 A r r/8 | E2/16 E3 G# r r/8 | A2/16 E3 A r r/8 | R | A2/16 E3 A r r/8 | E2/16 E3 G# r r/8 | A2/16 A A A A A
}
block 61..68 {
  pno.rh: [E4 G Bb C#5]/4. | [F4 A D5]/4 [C#5 E]/16 [D5 F] | [G#4 D5 F]/4 [G#4 D5 F]/8 | [A4 C5 E]/4. | [F4 D5]/4 [E4 C5]/16 [D4 B4] | [C4 F# A]/4 [C4 A4]/8 | [C4 A4] [E4 C5] [D4 B4] | [C4 A4]/4.
  pno.lh: A2/16 A A A A A | A A A A A A | A A A A A A | A A A A A A | [D2 A] q q q q q | [D#2 A] q q q q q | [E2 A] q q q [E2 G#] q | [A1 A2] A2 A A A A
}
block 69..77 {
  pno.rh: [E4 G Bb C#5]/4. | [F4 A D5]/4 [C#5 E]/16 [D5 F] | [D5 F]/4 [D5 F]/8 | [D5 F]/4. | [G4 Eb5]/4 [F4 D5]/16 [Eb4 C5] | [D4 F Bb]/4 [D4 F A]/8 | [D4 F G#]/4 [D4 F G#]/8 | [C4 E= A]/4 r/8 | [E4 B] r r
  pno.lh: A2/16 A A A A A | A A A A A A | A A A A A A | Bb Bb Bb Bb Bb Bb | Bb Bb Bb Bb Bb Bb | Bb Bb Bb Bb Bb Bb | B= B B B B B | C3/4 r/8 | [E3 G#] r r
}
block 78..82 {
  pno.rh: pp triplet { A3/16 C4 E A C5 E D C B4 } | triplet { A C5 E A C6 E D C B5 } | 8va { triplet { A C6 E A C7 E D C B6 } } | 8va { triplet { Bb6 A G# } } triplet { 8va { G=6 } F# F= E D# D= } | triplet { C#6 C= B5 Bb A G# G= F# F= }
  pno.lh: pp ped A1/8 r [A3 C4 E] | [A3 C4 E] r [A3 C4 E] | [A3 C4 E] r [A3 C4 E] | [A3 C4 E] r r | R *
}
block 83..90 {
  pno.rh: E5/16 D# E B4 D=5 C | A4/8 r/16 C4 E A | B/8 r/16 E G# B | C5/8 r/16 E4 E5 D# | E D# E B4 D=5 C | A4/8 r/16 C4 E A | B/8 r/16 E C5 B4 | A/8 r/16 B C5 D
  pno.lh: R | ped A2/16 E3 A r r/8 * | ped E2/16 E3 G# r r/8 * | ped A2/16 E3 A r r/8 * | R | ped A2/16 E3 A r r/8 * | ped E2/16 E3 G# r r/8 * | A2/16 E3 A r r/8
}
block 91..97 {
  pno.rh: E5/8. G4/16 F5 E | D/8. F4/16 E5 D | C/8. E4/16 D5 C | B4/8 r/16 (E E5) r | r (E E6) r r (D#5 | E) r r D# E D# | E D# E B4 D=5 C
  pno.lh: ped C3/16 G C4 r r/8 * | ped G2/16 G3 B r r/8 * | ped A2/16 E3 A r r/8 * | ped E2/16 (E3 E4) r r clef treble (E | E5) r r (D# E) r * | r (D# E) r r/8 | R
}
block 98..104 {
  pno.rh: A4/8 r/16 C4 E A | B/8 r/16 E G# B | C5/8 r/16 E4 E5 D# | E D# E B4 D=5 C | A4/8 r/16 C4 E A | B/8 r/16 E C5 B4 | A/8 r r
  pno.lh: clef bass ped A2/16 E3 A r r/8 * | ped E2/16 E3 G# r r/8 * | A2/16 E3 A r r/8 | R | ped A2/16 E3 A r r/8 * | ped E2/16 E3 G# r r/8 * | [A1 A2]/8 r r
}
```

**080a**

```
title "Nocturne in E flat, Op. 9 No. 2"
time 12/8
tempo 8=132 "Andante"
part pno piano
key Eb major {
  block 1..5 {
    pno.rh: r/2. r/4. r/4 Bb4/8 | G5/4.~ G/8 (F G F/4. Eb/4) (Bb4/8 | G5/4 cresc { C/8!turn[Db B=] C6/4 } G5/8 Bb/4. Ab/4 G/8) | F/4. (G/4 D/8) Eb/4. C | f (Bb4/8 D6) (C Bb5/16 Ab G Ab) (C5 D Eb/4.) r/4 (Bb4/8
    pno.lh: R | ped Eb2/8' ([G3 Eb4] * [Bb3 Eb4 G4]) ped Eb3' ([Ab3 D4] * [Cb4 D4 Ab4]) ped Eb2' ([G3 Eb4] * [Bb3 Eb4 G4]) ped D2' ([G3 Eb4] * [Bb3 Eb4 G4]) | ped C2' ([G3 E=4] * [Bb3 E4 G4]) ped C3' ([G3 E4] * [C4 E4 Bb4]) ped F2' ([F3 Db4] * [Bb3 Db4 E4]) ped F2' ([F3 C4] * [Ab3 C4 F4]) | ped Bb2' ([F3 D4] * [Bb3 D4 Ab4]) ped B=2' ([G3 F4] * [D4 F4 G4]) ped C3' ([G3 Eb4] * [C4 Eb4 G4]) ped A=2' ([Gb3 Eb4] * [C4 Eb4 Gb4]) | f ped Bb2' ([F3 Eb4] * [Bb3 Eb4 Ab4]) ped Bb1' ([F3 D4] * [Bb3 Ab4]) ped Eb2' ([G3 Eb4] [Bb3 Eb4 G4]) Eb3' ([G3 Eb4] [Bb3 Eb4 G4])
  }
  block 6..9 {
    pno.rh: p G5/4. F/16) (G F!prall E= F G F/8') (Eb/4!accent~ Eb/16 F Eb!prall D Eb F | cresc { G) (B=4 C5) (Db!accent C) (F!accent E=) (Ab!accent G) (Db6 C) G5 } dim { (Bb/4. } Ab/4 G/8) | F/4.!tr trill-end { E=5 F } G/8' (G D) (Eb/4. C) | f (Bb4/8 D6') cresc { (C' Bb5/16' Ab' G' Ab' acciaccatura { Ab5 } C5 D) } Eb/4.~ Eb/8 D Eb
    pno.lh: p Eb3/8' ([G3 Eb4] * [Bb3 Eb4 G4]) ped Eb3' ([Ab3 D4] * [Cb4 D4 Ab4]) ped Eb3' ([G3 Eb4] * [Bb3 Eb4 G4]) ped D3' ([G3 Eb4] * [Bb3 Eb4 G4]) | ped C3' ([G3 E=4] [Bb3 E4 G4]) C3' ([G3 E4] * [C4 E4 Bb4]) ped F2' ([F3 Db4] * [Bb3 Db4 E4]) ped F2' ([F3 C4] * [Ab3 C4 F4]) | ped Bb2' ([F3 D4] * [Bb3 D4 Ab4]) ped B=2' ([G3 F4] * [D4 F4 G4]) ped C3' ([G3 Eb4] * [C4 Eb4 G4]) ped A=2' ([Gb3 Eb4] * [C4 Eb4 Gb4]) | f ped Bb2' ([F3 Eb4] * [Bb3 Eb4 Ab4]) ped Bb1' ([F3 D4] * [Bb3 Ab4]) ped Eb2' ([G3 Eb4] [Bb3 Eb4 G4]) Eb3' ([G3 Eb4] * [Bb3 Eb4 G4])
  }
  block 10..13 {
    pno.rh: p F5/4. dim { (G/4 F/8) } pp (F/4. C) | rit { (Eb/8' Eb' Eb' Eb') (D/16 Eb F/16. Eb/32) (Eb/4. Bb4) } a-tempo | f (Bb5/4. A=/4 G/8) [A=4 F5]/4. [Bb4 D5] | ([G4 Eb5]/4. [A=4 D5]/8' [A4 C5]' [A4 D5]') rit { ([F4 Bb4]' [F#4 B=4]' [E=4 B4]' [E4 Bb4 C5]' [F=4 A4 C5]' [Ab4 D5]') }
    pno.lh: p ped Bb2/8' ([F3 D4] [Bb3 D4 F4]) Bb2' ([F3 D4] * [Bb3 D4 F4]) pp ped A=2' ([F3 C4] [C4 F4]) A2' ([F3 C4] * [C4 F4]) | ped Ab2' ([Eb3 C4] [Ab3 C4 Eb4]) Ab1' ([Eb3 Cb4] * [Ab3 Cb4 Eb4]) ped Eb2' ([G3 Eb4] [Bb3 Eb4 G4]) Eb3' ([G3 Eb4] * [Bb3 Eb4 G4]) | f ped E=2' ([E=3 Db4] * [Bb3 Db4 G4]) ped E2' ([E3 C4] * [Bb3 C4 G4]) ped F2' ([F3 Eb4] * [C4 Eb4 F4]) ped G2' ([G3 D=4] * [Bb3 D4 G4]) | ped C2' ([G3 Eb4] * [C4 Eb4 G4]) ped F2' ([F3 Eb4] * [C4 Eb4 F4]) ([Bb3 D4]' [A=3 D#4]' G#3' G=3' [F3 C4 Eb4]' [Bb3 F4]')
  }
  block 14..17 {
    pno.rh: a-tempo p acciaccatura { G4 Bb Eb5 } G/4!sfz (A=4/16 Bb Cb5- Bb4 C#5 D G/16. F/32) F/4 (Eb/8!accent~ Eb/16 F Eb!prall D Eb F | G') cresc { (B=4 C5) (Db C) (F E=) (Ab G) (Db6 C G5) } (Bb/4. dim { Ab/4 G/8) } | p F/4.!tr trill-end { E=5 F } G/8' (G!accent D) Eb/4. C | f (Bb4/8 cresc { D6) (C#' C=/32' B=5' Bb' A=' Ab' F' D' Cb!accent) Bb4 D5 triplet { G F Eb } } Eb/4.~ Eb/8 D Eb
    pno.lh: p ped Eb2/8' ([G3 Eb4] * [Bb3 Eb4 G4]) Eb3' ([Ab3 D4] [Bb3 D4 Ab4]) Eb3' ([G3 Eb4] [Bb3 G4]) D3' ([G3 Eb4] [Bb3 Eb4 G4]) | C3' ([G3 E=4] [Bb3 E4 G4]) C3' ([G3 E4] [C4 E4 Bb4]) F2' ([F3 Db4] [Bb3 Db4 E4]) F2' ([F3 C4] [Ab3 C4 F4]) | p ped Bb2' ([F3 D4] * [Bb3 D4 Ab4]) ped B=2' ([G3 F4] * [D4 F4 G4]) ped C3' ([G3 Eb4] * [C4 Eb4 G4]) ped A=2' ([Gb3 Eb4] * [C4 Eb4 Gb4]) | f Bb2' ([F3 Eb4] [Bb3 Eb4 Ab4]) ped Bb1' * ([F3 D4] [Bb3 D4 Ab4]) ped Eb2' ([G3 Eb4] * [Bb3 G4]) Eb3' ([G3 Eb4] [Bb3 G4])
  }
  block 18..21 {
    pno.rh: p (F5/4. G/4 F/8) (F/4. C) | pp tuplet 4:3 { (Eb/8' Eb' Eb' Eb') } (Eb/8 D/16 Eb F/16. Eb/32) (Eb/4. cresc { Bb4) } | f (Bb5/4. A=/4 G/8) dim { ([A=4 F5]/4. } [Bb4 D5]) | ([G4 Eb5]/4. [A=4 D5]/8' [A4 C5]' [A4 D5]') rit { ([F4 Bb4]' [F#4 B=4]' [E=4 B4]' [E4 Bb4 C5]' [F=4 A4 C5]' [Ab4 D5]') }
    pno.lh: p Bb2/8' ([F3 D4] [Bb3 D4 F4]) Bb2' ([F3 D4] [Bb3 D4 F4]) A=2' ([F3 C4] [C4 F4]) A2' ([F3 C4] [C4 F4]) | pp Ab2' ([Eb3 C4] [Ab3 C4 Eb4]) ped Ab1' ([Eb3 Cb4] * [Ab3 Cb4 Eb4]) Eb2' ([G3 Eb4] [Bb3 Eb4 G4]) Eb3' ([G3 Eb4] [Bb3 Eb4 G4]) | f ped E=2' ([E=3 Db4] * [Bb3 Db4 G4]) E2' ([E3 C4] [Bb3 C4 G4]) ped F2' ([F3 Eb4] * [C4 Eb4 A=4]) ped G2' ([G3 D=4] * [Bb3 D4 Bb4]) | ped C2' ([G3 Eb4] * [C4 Eb4 G4]) F2' ([F3 Eb4] [C4 Eb4 F4]) ([Bb3 D4]' [A=3 D#4]' G#3' G=3' [F3 C4 Eb4]' [Bb3 F4]')
  }
  block 22..25 {
    pno.rh: a-tempo p acciaccatura { G4 Bb Eb5 } G/4!sfz (A=4/16 Bb Cb5!accent Bb4 C#5 D G/16.!accent F/32) dim { (F/4 Eb/8~ } Eb/16) (F Eb!tr D cresc { Eb F | G) } (B=4 C5) (Db!accent C) (F!accent cresc { E=) (Ab!accent G) (Db6 C G5) } acciaccatura { G5 } (Bb/4. Ab/4 G/8) | F/4.!tr trill-end { E=5 F } G/8' (G D) (Eb/4. C) | f (Bb4/16' D6/8' cresc { C#/16' C=/16.' B=5/32' Bb/16' A=') Ab/32' (A=4 Bb B= C5 C# D triplet { G/64 F Eb } } Eb/2.!accent)
    pno.lh: p ped Eb2/8' ([G3 Eb4] * [Bb3 Eb4 G4]) Eb3' ([Ab3 D4] [Bb3 D4 Ab4]) Eb3' ([G3 Eb4] [Bb3 Eb4 G4]) D3' ([G3 Eb4] [Bb3 Eb4 G4]) | C3' ([G3 E=4] [Bb3 E4 G4]) C3' ([G3 E4] [C4 E4 Bb4]) F2' ([F3 Bb3 Db4] [Bb3 Db4 E4]) F2' ([F3 C4] [Ab3 C4 F4]) | Bb2' ([F3 D4] [Bb3 D4 Ab4]) B=2' ([G3 F4] [D4 F4 G4]) C3' ([G3 Eb4] [C4 Eb4 G4]) A=2' ([Gb3 Eb4] [C4 Eb4 Gb4]) | f Bb2' ([F3 Eb4] [Bb3 Eb4 Ab4]) ped Bb1' ([F3 D4] * [Bb3 D4 Ab4]) ped Eb2' ([G3 Eb4] * [Bb3 Eb4 G4]) Eb3' ([G3 Eb4] [Bb3 Eb4 G4])
  }
  block 26..29 {
    pno.rh: p (Eb5/4. F/8 Eb F G/2.) | pp (Eb/4.~ Eb/16 F Eb F Eb F G/4) (Eb/8!turn Eb6' D' C') | pp (Bb5/4 A=/8 Ab C5 D) (Eb F/16 Eb!prall D Eb) acciaccatura { Eb5 } G6/8' (F/16' Eb' D' C' | Cb/8- Bb5- Bbb-) (Bbb/16 Ab) (Ab G) (G/16. F/32 Eb/2.!accent)
    pno.lh: p ped Eb2/8' ([Ab3 Cb4 Eb4] [Cb4 Eb4 Ab4]) Eb3' ([Ab3 Cb4 Eb4] * [Cb4 Eb4 Ab4]) ped Eb2' ([G3 Eb4] [Bb3 Eb4 G4]) Eb3' ([G3 Eb4] * [Bb3 Eb4 G4]) | pp ped Eb2' ([Ab3 Cb4 Eb4] [Cb4 Eb4 Ab4]) Eb3' ([Ab3 Cb4 Eb4] * [Cb4 Eb4 Ab4]) ped Eb2' ([G3 Bb3 Eb4] [Bb3 Eb4 G4]) Eb3' ([G3 Eb4] * [Bb3 Eb4 G4]) | pp ped Eb3' ([F3 D4] [Bb3 Ab4]) Eb3' ([F3 D4] * [Bb3 Ab4]) ped Eb3' ([G3 Eb4] * [Bb3 G4]) ped A=2' ([F3 Eb4] * [C4 Eb4 F4]) | ped Bb2' ([F3 Eb4] * [Bb3 Eb4 Ab4]) ped Bb1' ([F3 D4] * [Bb3 D4 Ab4]) ped Eb2' ([G3 Eb4] [Bb3 Eb4 G4]) Eb3' ([G3 Eb4] * [Bb3 Eb4 G4])
  }
  block 30..31 {
    pno.rh: p (Eb5/4.~ tuplet 8:6 { Eb/16 F Eb F Eb cresc { F Eb F } } G/4.) r/4 r/8 | Eb' (Ab4/16 Bb Ab!tr G Ab Cb5 Eb Ab Eb6) r/32 (F 8va { G/8 Eb) [Eb6 Eb7]/4!accent [D6 D7]/8 [C6 C7] }
    pno.lh: p ped Ab1/8' [Eb3 Ab3 Cb4] [Ab3 Cb4 Eb4] [Cb4 Eb4 Ab4] [Ab3 Cb4 Eb4] * [Eb3 Ab3 Cb4] ped Eb2' ([G3 Eb4] [Bb3 Eb4 G4]) Eb3' ([G3 Eb4] * [Bb3 Eb4 G4]) | Ab1' [Eb3 Ab3 Cb4] [Ab3 Cb4 Eb4] [Eb3 Ab3 Cb4] [Ab3 Cb4 Eb4] [Eb3 Ab3 Cb4] ped Eb2' ([G3 Eb4] * [Bb3 Eb4 G4]) ped A=2' ([F3 Eb4] * [C=4 Eb4 F4])
  }
  block 32 {
    pno.rh: 8va { [Cb6 Cb7]/8 [Bb5 Bb6] [Bbb5 Bbb6] [Ab5 Ab6] [G5 G6] [D5 D6] [Eb5 Eb6] [Eb6 Eb7]/4.!accent [F5 F6]/8 [C=6 C=7] }
    pno.lh.1: ped Bb2/8' ([F3 Bb3 Eb4] * [Bb3 Eb4 Ab4]) ped B=2' ([G3 F4] * [D4 F4 G4]) ped C3' ([G3 Eb4] * [C4 G4]) ped A=2' [C4 Eb4] * [C4 Eb4 F4]
    pno.lh.2: _/1 _/4 F3
  }
  block 33 free {
    pno.rh: ff 8va { [Cb6 Cb7]/2.!accent _/4 [Bb5 Bb6]/2.!accent!fermata } small { cresc { 8va { Cb7/16 Bb6 C=7 A=6 Cb7 Bb6 C=7 A6 Cb7 Bb6 C=7 A6 Cb7 Bb6 C=7 A6 Cb7 Bb6 C=7 A6 Cb7 Bb6 C=7 A6 Cb7 Bb6 C=7 A6 Cb7 Bb6 C=7 A6 } } 8va { Cb7 Bb6 C=7 A6 Cb7 Bb6 C=7 A6 Cb7 Bb6 C=7 A6 } dim { 8va { Cb7 Bb6 C=7 A6 Cb7 Bb6 D7 C=7 } rit { 8va { Bb6 A6 Ab6 G6 F6 (D6 Eb6 Cb6 } Bb5/8 Ab5 C5 D5) } } } *
    pno.lh: ff ped (Bb1/8 Bb2 F3 Ab3 D4 Bb3 clef treble F4 Ab4) D5/2.!fermata
  }
  block 34..35 {
    pno.rh: a-tempo pp ([G4 Eb5]/8 Bb4 G5 [G4 Eb5] Bb4 G5 [G4 Eb5] Bb4 G5 [G4 Eb5] Bb4 G5 | ppp [G4 Eb5]/4.) [G5 Eb6] [G3 Eb4]/2.!fermata
    pno.lh.1: clef bass pp _/8 Bb3/4 _/8 Bb/4 _/8 Bb/4 _/8 Bb/4~ | ppp [Eb3 Bb3]/4. clef treble [Eb4 Bb4] clef bass [Eb2 Bb2]/2.!fermata *
    pno.lh.2: ped (Eb2/8' Bb3 Bb2 Eb3 Bb3 Bb2) (Eb2' Bb3 Bb2 Eb3 Bb3 Bb2) | _/1.
  }
}
```

**081a**

```
title "Cello Suite No. 1, Prelude (Bach)"
tempo 72
part vc cello
key G major {
  block 1..4 {
    vc: (G2/16 D3 B3) A B D3 B3 D3 (G2 D3 B3) A B D3 B3 D3 | (G2 E3 C4) B3 C4 E3 C4 E3 (G2 E3 C4) B3 C4 E3 C4 E3 | (G2 F3 C4) B3 C4 F3 C4 F3 (G2 F3 C4) B3 C4 F3 C4 F3 | (G2 G3 B) A B G B G (G2 G3 B) A B G B F
  }
  block 5..8 {
    vc: (G2/16 E3 B) A B G F G E G F G B2 D3 C# B2 | (C#3 G A) G A G A G (C# G A) G A G A G | (F A D4) C# D A3 G A F A G A D F E D | (E2 B G3) F G B2 G3 B2 (E B G3) F G B2 G3 B2
  }
  block 9..12 {
    vc: (E2/16 C#3 D) E D C# B2 A (G3 F E) D4 C# B3 A G | (F E D) D4 A3 D4 F3 A (D E F) A G F E D | G# D (F= E F) D G# D B3 D3 (F E F) D G# D | (C E A) B C4 A3 E D (C E A) B C4 A3 F# E
  }
  block 13..16 {
    vc: (D#3/16 F D#) F A F A F (D# F D#) F A F A F | (G F E) G F G A F G F E D C B2 A G | (F C3 D) C D C D C (F2 C3 D) C D C D C | (G2 B F=3) E F B2 F3 B2 (G B F3) E F B2 F3 B2
  }
  block 17..20 {
    vc: (G2/16 C3 E) D E C E C (G2 C3 E) D E C E C | (G2 F3 C4) B3 C4 F3 C4 F3 (G2 F3 C4) B3 C4 F3 C4 F3 | (G2 D3 B3) A B G F E D C B2 A G F E D | (C#2 A2 E3) F G E F G (C#2 A2 E3) F G E F G
  }
  block 21..24 {
    vc: (C2/16 A2 D3) E F D E F (C2 A2 D3) E F D E F | (C2 A2 D3) F A C#4 D/8~ D/16!fermata A2 B C3 D E F G | A F D E F G A B C4 A3 F G A B C4 D | (Eb4 D C#) D (D C= B3) C4 C A3 F E D A2 B C3
  }
  block 25..28 {
    vc: (D2/16 A D3) F A B C4 A3 B G D C B2 G A B | (D2 G B) D3 G A B G (C#4 Bb3 A) Bb (Bb A G#) A | (A G= F) G G E C# B2 (A C#3 E) G A C#4 D C# | D A3 (F E F) A D F A2 D3 C# B2 A G F E
  }
  block 29..32 {
    vc: D2/8 (C4/16 B3 A G F E D) (C4 B3 A G F E D | C) (B3 A G F E D C B2) (A3 G F E D C B2 | A) (G3 F E) F A D A E A F A G A E A | F A D A G A E A F A D A G A E A
  }
  block 33..36 {
    vc: F3/16 A D A E A F A G A A A B A D A | A A B A C4 A3 D A B A C4 A3 D4 A3 B A | C4 A3 B A C4 A3 A A B A A A B A G A | A A G A A A F A G A F A G A E A
  }
  block 37..39 {
    vc: F3/16 A D E F= D F# D G D G# D A D Bb3 D3 | B=3 D3 C4 D3 C#4 D3 D4 D3 Eb4 D3 E=4 D3 F=4 D3 F#4 D3 | (G4 B3 D3) B3 G4 B3 G4 B3 (G4 B3 D3) B3 G4 B3 G4 B3
  }
  block 40..42 {
    vc: (G4/16 A3 D) A G4 A3 G4 A3 (G4 A3 D) A G4 A3 G4 A3 | (F4 C D3) C4 F C F C (F C D3) C4 F C F C | [G2 B3 G4]/1!fermata
  }
}
```

**082a**

```
title "La Cucaracha (traditional, Mexico)"
time 3/4
tempo 4=116 "Allegretto"
part gt guitar
block 1..8 {
  gt.1: mf G3/8 G C4 C E E | G/4 E/2 | G/8 G A G F E | F/4 D/2 | G3/8 G B B D4 D | F/4 D/2 | G/8 A G F E D | E/4 C/8 f G3 G G
  gt.2: C3/4 [E3 G3] q | G2 [E3 G3] q | C3 [E3 G3] q | B2 [F3 G3] q | G2 [F3 G3] q | B2 [F3 G3] q | G2 [F3 G3] q | C3 [E3 G3]/8 r r/4
}
block 9..16 {
  gt.1: C4/4 E/8. G3/16 G/8. G/16 | C4/4 E/2 | C/8 B3 C4 B3 C4 C# | D/4. G3/8 G G | B/4 D4/8. G3/16 G/8. G/16 | B/4 D4/2 | G/8 A G F E D | C/2.
  gt.2: C3/4 E3 G2 | C3 [E3 G3] q | C3 [E3 G3] A2 | G2 F3 r | G2 F3 r | B2 [F3 G3] q | G2 [F3 G3] q | C3 [E3 G3] r
}
block 17..24 {
  gt.1: p G3/8 G C4 C E E | G/4 E/2 | G/8 G A G F E | F/4 D/2 | G3/8 G B B D4 D | F/4 D/2 | G/8 A G F E D | E/4 C/8!fermata f G3 G G
  gt.2: C3/8 E G E G E | G2 E3 G E G E | C E G E G E | B2 F3 G F G F | G2 F3 G F G F | B2 F3 G F G F | G2 F3 G F G F | C/4 [E3 G3]/8 r r/4
}
block 25..32 {
  gt.1: C4/4 E/8. G3/16 G/8. G/16 | C4/4 E/2 | C/8 B3 C4 B3 C4 C# | D/4. G3/8 G G | B/4 D4/8. G3/16 G/8. G/16 | B/4 D4/2 | rit { G/8 A G F E D } | C/2.!fermata
  gt.2: C3/4 E3 G2 | C3 [E3 G3] q | C3 [E3 G3] A2 | G2 F3 r | G2 F3 r | B2 [F3 G3] q | G2 [F3 G3] q | [C3 E3 G3]/2.
}
```

### Bug fixes

Added on 2026-12-28 at Marshall's request ("fix the older loudness mismatch, and also documented as bugfix inside this version"; "approve Q17, finish the bug fix").

| Bug | Since | Now |
| --- | --- | --- |
| A key that both hands of a piano strike at one moment was struck twice in both MIDI files: almost twice as loud, and cut off when the first hand let go | 0.5 | It sounds once, as long as the longer note and as loud as the louder one, as D3 has it for two voices. Both notes are printed (F106) |

| Fixture | Source | Sound (start, length) | Score |
| --- | --- | --- | --- |
| 083a one key, both hands | piano, `pno.rh: C4/2 C5`, `pno.lh: C4/1` | one C4 0 1; C5 1/2 1/2. In the performance the C4 is 80 loud and 15/16 long | both C4 printed |
| 083b the other way | piano, `pno.rh: C4/1`, `pno.lh: C4/2 C3` | one C4 0 1; C3 1/2 1/2. In the performance the C4 is 80 loud and 15/16 long | both C4 printed |

A key that one hand strikes while the other already holds it stays as in 0.10: the first to let go ends it.

### The romantic style

Added on 2026-12-28 at Marshall's request ("approve Q20 with your recommendations"; "approve Q21, build F107"; the loudness of D16 changed with "approve Q22, finish F107", and the note of 084h with "approve Q23, finish F107").

**D14, the header line.** `style romantic`, once, before the music. It changes only the performance: the score and `score.mid` are the same with and without it, and nothing is printed. Without it every performance stays as it is. Any other value is E0119, a second line is E0203, one after the music starts is E0201, and `style` cannot name a chord (E0118), as for `ornaments` and `final-rit`. It stays usable as the name of a part. In the Core IR, `Piece` gains `style`, left out of the JSON when there is none.

**D15, leading in.** It works on each staff, on the written loudness, before marks, slurs and the rules of 0.10 are added.

- It happens where a dynamic is two words or more louder than the dynamic in force before it (`p` to `mf`, `mp` to `f`). *R* is the difference in loudness.
- It lasts half of the bar that ends there, or half of the bar the dynamic stands in when that is inside a bar. It starts no earlier than the dynamic before it, or the end of the hairpin before it.
- A note at the share *x* of that stretch (0 at its start, 1 at the new dynamic) is louder by 0.85 · *R* · *x*, rounded down.
- A hairpin that ends at the new dynamic and is at least as long as the stretch is the writer's own way, and the rule does nothing. A shorter one is replaced by the stretch.
- **Left hand of a piano:** where both hands get the same dynamic at that moment, the left hand goes toward 8 less, so *R* is 8 smaller. To the end of the bar in which the new dynamic starts it plays 16 softer than written, where the rule of 0.10 has 8. Where that rule steps aside, this does too.

**D16, a cadenza.** It works on small notes in a free bar, eight or more in a row on one staff. *d* is the dynamic in force at the first of them. The **top** is where the last `cresc` among them ends; without one it is halfway.

- **Loudness.** It goes evenly from 22 + 0.33 · *d* at the first note to 28 + 0.55 · *d* at the top and to 33 + 0.14 · *d* at the end, rounded down, in place of the dynamics and hairpins written there. Of each four notes of a sixteenth or shorter, counted from the first, the second and fourth are 3 · *d* / 28 softer and the third *d* / 16, rounded down (12 and 7 at `ff`, 7 and 4 at `mp`). Marks still add, and high notes are louder as everywhere else (0.10, D7). Nothing goes below 30.
- **Tempo.** Up to the end of the small notes, or to the first `rit` in them, the speed is 1 + 0.8 · sin²(90° · *u*) times what it was, where *u* goes evenly from 0 at the first note to 1 at the top and back to 0. The MIDI file has one tempo for each thirty-second note, from the middle of it. The free bar gets shorter by this. With a written `tempo`, `accel`, `a-tempo` or fermata before that point the tempo is the writer's, and only the loudness changes.

All fixtures begin with `style romantic` and `tempo 60`, unless they say otherwise.

| Fixture | Source | Loudness in the performance |
| --- | --- | --- |
| 084a leading in | `melody: p C4/8 C C C C C C C \| f C/1` | 52 52 52 52 52 61 70 80 \| 96 |
| 084b both hands | piano, `pno.rh: p C4/8 C C C C C C C \| f C/1`, `pno.lh: p C3/8 C C C C C C C \| f C/1` | right as 084a; left 38 38 38 38 38 45 53 60 \| 74 |
| 084c a long hairpin | `melody: p cresc { C4/8 C C C C C C C } \| f C/1` | 52 57 63 68 74 79 85 90 \| 96, as without the line |
| 084d a short hairpin | `melody: p C4/8 C C C C C C cresc { C } \| f C/1` | as 084a |
| 084e one word | `melody: mf C4/4 C C C \| f C/1` | 80 80 80 80 \| 96 |
| 084f a cadenza | `block 1 free { melody: ff small { cresc { C4/16 C C C C C C C } dim { C C C C C C C C } } }` | 58 50 59 58 74 66 74 73 89 72 72 62 69 52 51 41; notes 1, 5, 9 and 13 start at 0, 0.883, 1.491 and 2.098 s, and the bar ends at 2.981 s |
| 084g without the line | 084f without `style romantic` | as in 0.11 rules; the bar lasts 4 s |
| 084h at `mp` | 084f with `mp` for `ff` and C6 for C4 | 55 51 56 56 66 61 67 66 76 66 66 61 65 55 55 49; the times of 084f |

One fixture for each mistake: `084-E0119`, `084-E0203`, `084-E0201`, `084-E0118`.

### After the evaluation (Q25)

Approved by Marshall: "approve Q25, make all the fixes". `playground/tests/evaluation-0-12.spec.mjs` has the browser tests for E01, E02, E04 and E05.

| Fixture | Source | What it shows |
| --- | --- | --- |
| 085a a tied cadenza | `style romantic`, `tempo 60`, free, `melody: small { C5/16 D E F G A B C6~ } C/1` | D16 ends where the last small note does: 54 53 63 66 81 67 64 55, with D at 0.231 s (E03) |
| 085-H0101, 085-H0101-free | `!turn [Db B=]`, `!mordent [D#]` | a chord, and a hint that says so (E06) |
| 085-E0119-twice, 085-E0308-two-numbers, 085-E0209-free-twice, 085-E0207-brace | `style romantic romantic`; `melody.1.2:`; `free free`; an extra `}` | the new messages (E07, E10) |

### Playground browser tests

Written with F105, from D13 (Q24, approved by Marshall: "approve Q24, finish F105").

| Test | What it checks |
| --- | --- |
| P73 | The heading says 0.12. All syntax has a 0.12 section above 0.11 with triplets, runs, two voices, pedal, free bars, small notes, `8va`, clefs, trill ends, ornaments with signs and `style romantic`; every example compiles without a message and is drawn |
| P74 | Highlight, with each of these signs: a click on a note finds its word |
| P75 | Highlight, with each of these signs: a selected word finds its note |
| P76 | Spotlight, with each of these signs: each note and its word light up in their turn |
| P77 | The line, with each of these signs: it stands on each full-size note when it sounds and never goes back. It passes over grace notes, as in 0.11, and so over the notes that end a trill |
| P78 | *Für Elise*, the Nocturne, the cello Prelude and *La Cucaracha* are in "Try this music", the same texts as 079a to 082a, without a message |
| P79 | Through each of the four, the bar number never goes back, and Follow keeps the line in view |
| P80 | `style romantic` changes what Play plays, and not the score |

### Changed expectations

| What | Before | After |
| --- | --- | --- |
| `067a`, `input.zy` and `expected.notes`, and its snapshots (Q11) | bar 25: `A5/1!tr`; bar 70: `D/1!tr` | bar 25: `A5/1!tr trill-end { G5 A }`; bar 70: `D/1!tr trill-end { C5 D }`; nothing else |
| `003c`, `012-length-leading-zero`, `036-E0103-chord-length` | "tuplets arrive in 0.12" | a help line that shows `triplet { }` |
| `018-E0208-hidden`, `020-E0208-hidden-length` | "hidden rests arrive in 0.12" | `_` is for a staff with two voices |
| Core IR invariants 1, 2 and 3 | one voice; written lengths; a bar is full | for each voice; a tuplet's sounding lengths; a free bar has its own length |
| `tools/oracle.py`, `tools/verify.py` | one voice, no pedal | read all of the above by themselves; three more selftest cases, 22 |
| `066a`, its MIDI snapshot; `tools/oracle.py` (Q17) | the E4 in bar 13 that both hands strike is struck twice | struck once |
| `crates/zy-wasm`, unit test `each_struck_note_knows_its_words` (Q17) | one key in both hands is two notes | one note with the words of both |
| `080a`, `input.zy` and its `ir` snapshot; `tools/oracle.py` (Q21) | no style | `style romantic` in its second line; the oracle works out D15 and D16 |
| `playground/tests/beams.spec.mjs`, P61; `tools/verify.py` (Q24) | P61 checks that the heading says 0.11; P1 to P72 are required | P73 checks the heading; P1 to P80 are required |
| `043-E0215-nine` and its snapshot (Q25) | "write a longer run as ordinary notes" | "write a longer run in `small { }`, or with `run`" |
| `tools/verify.py`, selftest (Q25) | 22 cases | 27: `8va`, a clef, a small note, the end of a trill and `style romantic`, each broken on purpose |
| `spec/grammar-and-core-ir.md`, `spec/errors.md` | up to 0.11 | R34 onward, the new codes, A5 replaced (Q3b) |

No other approved score or sound changes.

## 7. Done means

F92 to F107 pass `./verify` with evidence; the evaluator's findings are fixed or accepted by Marshall; `VERIFY.md` is written; Marshall finds the four scores right, apart from the differences listed, and the performances musical, and approves 0.12 at Gate B in their own words.
