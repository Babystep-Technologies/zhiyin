# Version 0.14 contract: rolled chords, and a piece built from named blocks

**Status: APPROVED (Gate A), Marshall, 2027-01-01:** "approve Q10 and the 0.14 contract, start with rolled chords". Q1 to Q10 in `QUESTIONS.md` are answered.

**Process:** the same loop as 0.1 to 0.13: a contract approved by Marshall (Gate A), one feature per session checked by `./verify`, an independent evaluation, then `VERIFY.md` and Gate B. After Gate B come the release and the docs. Scope: "0.14" of the implementation plan.

## 1. Goal

Two things a musician misses in 0.13:

1. **A rolled chord.** The wavy line before a chord, and the sound of its notes one after another. *Clair de lune* has it in bars 25, 26, 55, 57 and 72.
2. **A section written once and used again.** A song is a verse and a chorus in some order, and often the last chorus is a step higher. Today each time has to be typed out.

**The principle.** A `form` line means exactly what its blocks mean typed out in that order. This is also the main test: each fixture has a written-out twin, and the two must sound the same. A mistake in a block is reported once, where it is written.

**What a trial showed (January 1).** A MusicXML file made by hand, drawn with Verovio 6.4.1:

- One wavy line before the chord of each hand is drawn correctly, but only if the two hands are numbered apart. Without the numbers, Verovio joins them into one long line, which means something else: one roll through both hands.
- Section names in a box and a key change in the middle are drawn correctly. No new dependency is needed.
- Verovio does not print how often a section is played. *3×* written as a word is drawn correctly.
- The bar-repeat sign `%` is drawn in a bar so narrow that it touches both barlines, with a number over it that nobody asked for (Q7).

## 2. In scope

- **Rolled chords**, `!arpeggio` (D1), and *Clair de lune* with them (D2).
- **Named blocks and `form`** (D3), **section names** on the page (D4), and **ties between blocks** (D5).
- **`times`**: a section played twice, three times or more (D6).
- **`transpose`** by an interval (D7).
- **A complete piece** (D8) and the **playground** for 0.14 (D9).

## 3. Out of scope (later versions)

`zy learn`, which is 0.15 (Q1), and the bar-repeat sign `%`, which is 0.17, with drums and grooves (Q7). One long wavy line through both hands; an arpeggio from the top down; a bracket that forbids a roll. Composition operations other than these, such as `with`, `invert` and `augment`; layers of one section in several blocks; a named block with an upbeat of its own; a change of time signature inside a piece; a named block from another file (0.16).

## 4. Decisions

| # | Decision | What |
| --- | --- | --- |
| D1 | Rolled chords (Q2) | `[C4 E G]/2!arpeggio`, a mark that touches the chord, beside the others (`/2.-!arpeggio`). The score draws a wavy line before the chord of that hand. The notes enter from the lowest to the highest and all last to the end of the chord. The rules are below |
| D2 | *Clair de lune* | The chords that have the wavy line in the print get `!arpeggio`. Nothing else in the piece changes |
| D3 | Named blocks (Q3) | `block verse { … }` has a name in place of bar numbers. One line, `form verse verse chorus`, gives the order. The bars are numbered as the form prints them |
| D4 | Section names (Q4) | `block chorus print "Chorus" { … }` prints *Chorus* in a box over its first bar, each time. Without `print` nothing is printed |
| D5 | Ties between blocks | A `~` at the end of a line goes to the first note of the next block on that staff. It is checked at each place where two blocks meet. A slur that ends on that note is closed after the sign, `D5/2.~)`, and is drawn to where the tie ends (Q10) |
| D6 | `times` (Q5) | `form verse times 2 chorus` prints the verse once between repeat signs. From three on, the score says *3×* over the sign. In the music itself, `:\| times 3` means the same |
| D7 | `transpose` (Q6) | `form chorus (chorus transpose up whole-step)` plays the chorus a whole step higher, in its new key. The rules are below |
| D8 | The piece (Q8) | Satie, *Gymnopédie No. 1*, complete |
| D9 | Playground (Q9) | The heading says 0.14, and All syntax has a 0.14 section. A note typed once may stand in several places on the page: Highlight then marks all of them, and Spotlight marks the one that sounds, and its text |

**Rolled chords (D1).**

1. The lowest note sounds on the beat, and each next one 1/16 of a second later. All of them together enter in the first half of the chord; where there is less time, they are closer together.
2. With `ornaments modern`, the highest note is on the beat and the others come before it, as an acciaccatura does in that setting.
3. Two hands that roll at the same moment start together, because the print has a line for each.
4. It is for a chord: listed, named (`[C4 maj7]/2!arpeggio`), a `let` name or `q`. `q` does not take the mark along; it is written again. On one note it is an error.
5. On a tied chord it stands on the first. It goes with a dot, a line, an accent and a fermata. With a trill, mordent, prall or turn on the same chord it is an error.
6. The loudness is that of the chord.

**Named blocks and `form` (D3, D5).**

1. `form` stands once, on a line of its own outside the blocks. With it, every block has a name, and no name is used twice. An upbeat block may come first, and is not named in the form.
2. Without `form`, named blocks are played in the order they are written.
3. A block that the form never uses gives a hint. A name that no block has is an error, which offers the closest one.
4. A block keeps the key of the `key { }` it is written in, wherever the form puts it.
5. What is in force goes on as in music typed out: a block that begins without a dynamic is as loud as what came before it. The same holds for the tempo and the clef.
6. A slur, a hairpin and a repeated section begin and end in the same named block. Only a slur that ends on a note tied into the next block goes on with the tie (D5). A pedal that is down at its end comes up there.
7. `segno`, `coda`, `fine` and the *D.C.* and *D.S.* words do not go together with `form`, because both say the order.
8. A message about a bar names the block: "bar 2 of `chorus` is a quarter note short".
9. `form`, `times` and `transpose` are words of zhiyin only where these lines need them. A `let` with such a name still works.

**`times` (D6).**

1. It belongs to the name just before it. For several, use brackets: `(verse chorus) times 2`.
2. `verse verse` prints the bars twice; `verse times 2` prints them once, between repeat signs. Both sound the same.
3. Where a block has repeat signs of its own, signs around it would be a repeat inside a repeat, so the score prints it out in full.
4. The number is how often the music is played in all, from 2. `:| times 3` cannot close a section with endings, because there the endings say how often.

**`transpose` (D7).**

1. Intervals are written in words, after `up` or `down`: `minor-second`, `major-second`, `minor-third`, `major-third`, `perfect-fourth`, `perfect-fifth`, `minor-sixth`, `major-sixth`, `minor-seventh`, `major-seventh`, `octave`, and the rare `augmented-fourth` and `diminished-fifth`. `half-step` is the same as `minor-second`, and `whole-step` as `major-second`. The short forms of theory books, such as `M2`, are an error whose message gives the words.
2. Like `times`, it belongs to the name before it or to a group in brackets. The brackets may be left out for one name.
3. Notes, chord names, trill neighbours and grace notes move, and so does the key signature. Spelling follows the interval: F sharp up a major second is G sharp.
4. If the new key would need more than six sharps or flats, it gets its other name, and the notes with it: D flat major up a minor second is D major, and B major up a major second is D flat major.
5. Clefs, fingerings and touch stay as they are. A note that leaves the range of its instrument gives the message it gives today, and says which block was transposed.

## 5. Features

| ID | Feature | Fixtures and tests | Depends on |
| --- | --- | --- | --- |
| F121 | Rolled chords (D1); the oracle checks the line in the score and each start in the sound; one selftest case | `095a` to `095e` | none |
| F122 | *Clair de lune* with its rolled chords (D2) | `094a` | F121 |
| F123 | Named blocks and `form` (D3); each fixture compared with its written-out twin; one selftest case | `096a` to `096d` | none |
| F124 | Section names (D4) | `096e` | F123 |
| F125 | Ties between blocks (D5) | `096f`, `096g`, `096h` | F123 |
| F126 | `times`, and `:\| times 3` (D6); one selftest case | `097a` to `097e` | F123 |
| F127 | `transpose` (D7); one selftest case | `098a` to `098e` | F123 |
| F128 | The playground with notes that stand in several places (D9) | P89 to P91 | F126, F127 |
| F129 | Satie, *Gymnopédie No. 1* (D8) | `099a` | F125 |
| F130 | `spec/errors.md` has every new code; All syntax and the heading for 0.14 (D9) | P92, P93 | F121 to F129 |

Each new rule also gets one fixture for each mistake it can catch. Its code and message are written with the feature, in the style of `spec/errors.md` and in musicians' words, and shown to Marshall before the feature is closed.

**Laws, tested with random pieces:** `form a b` sounds as the bars of `a` and `b` typed out; `(a b) c` is `a (b c)`; `a times 2` sounds as `a a`; transposing a group is transposing each block in it; up an interval and down the same interval gives the same sound as before.

## 6. Expected results

All are in 4/4 at the usual tempo, 120, unless they say otherwise. Starts and lengths are in whole notes, from the beginning of the sound. At 120, 1/16 of a second is 1/32.

| Fixture | Source | Sound | Score |
| --- | --- | --- | --- |
| 095a a rolled chord | `melody: [C4 E G]/1!arpeggio` | C4 0 1; E4 1/32 31/32; G4 1/16 15/16 | a wavy line before the chord |
| 095b both hands | piano, `pno.rh: [C5 E G]/1!arpeggio`, `pno.lh: [C3 G]/1!arpeggio` | C5 and C3 at 0; E5 and G3 at 1/32; G5 at 1/16 | two lines, one for each staff |
| 095c a short chord | `melody: [C4 E G]/16!arpeggio r r/8 r/4 r/2` | C4 0 1/16; E4 1/64 3/64; G4 1/32 1/32 | as 095a |
| 095d a chord name | `melody: [C4 maj7]/1!arpeggio` | C4 at 0, E4 at 1/32, G4 at 1/16, B4 at 3/32, all to 1 | as 095a |
| 095e before the beat | `ornaments modern`, `melody: C5/2 [C4 E G]/2!arpeggio` | C4 at 7/16, E4 at 15/32, G4 at 1/2, all to 1; C5 0 7/16 | as 095a |
| 096a a form | `block a { melody: C5/1 }`, `block b { melody: D5/1 }`, `form a b a` | C5 0 1, D5 1 1, C5 2 1 | bars 1 to 3 |
| 096b no form | 096a without its last line | C5 0 1, D5 1 1 | bars 1 and 2 |
| 096c two keys | `key C major { block a { melody: F5/1 } }`, `key G major { block b { melody: F5/1 } }`, `form a b a` | F5, F sharp 5, F5 | the signature of G at bar 2, and none again at bar 3 |
| 096d dynamics go on | `block a { melody: p C5/1 }`, `block b { melody: D5/1 }`, `block c { melody: f E5/1 }`, `form a b c b` | 52, 52, 96, 96 | one `p`, one `f` |
| 096e a section name | 096a with `block b print "Chorus"` | as 096a | *Chorus* in a box over bar 2 |
| 096f a tie between blocks | `block a { melody: C5/1~ }`, `block b { melody: C5/2 D }`, `form a b` | C5 0 3/2, D5 3/2 1/2 | a tie over the barline |
| 096g a tie that does not fit | 096f with `form a b a` | none: an error at the last `a`, whose tie has no note to join | |
| 096h a slur that ends on such a tie | `block a { melody: (C5/2 D5~) }`, `block b { melody: D5/2 E }`, `form a b` | C5 0 1/2, D5 1/2 1, E5 3/2 1/2; the D a little shorter at the end of the slur (R28) | the slur from C5 to the second D5, and a tie over the barline |
| 097a twice | 096a with `form a times 2 b` | C5 0 1, C5 1 1, D5 2 1 | bars 1 and 2, signs around bar 1 |
| 097b three times | 096a with `form a times 3 b` | C5 three times, D5 at 3 | as 097a, with *3×* over the sign |
| 097c a group | 096a with `form (a b) times 2` | C5, D5, C5, D5 | signs around bars 1 and 2 |
| 097d signs inside | `block a { melody: \|: C5/1 :\| D }`, `form a times 2` | C5 C5 D5 C5 C5 D5 | bars 1 to 4; signs around bar 1 and bar 3 |
| 097e in the music | `melody: \|: C5/1 :\| times 3 D` | C5 three times, D5 at 3 | as 097b |
| 098a up a major second | `key C major { block a { melody: C5/4 E G B } }`, `form a (a transpose up major-second)` | C5 E5 G5 B5, D5 F sharp 5 A5 C sharp 6 | two sharps from bar 2 |
| 098b down a minor third | 098a with `down minor-third` | bar 2: A4 C sharp 5 E5 G sharp 5 | three sharps from bar 2 |
| 098c the other name | `key Db major { block a { melody: Db5/4 F A C6 } }`, `form a (a transpose up half-step)` | bar 2: D5 F sharp 5 A5 C sharp 6 | five flats, then two sharps |
| 098d a chord name | `chord-symbols on`, `block a { melody: [C4 maj7]/1 }`, `form a (a transpose up whole-step)` | bar 2: D4 F sharp 4 A4 C sharp 5 | *Cmaj7*, *Dmaj7* |
| 098e a group, twice | 096a with `form ((a b) transpose up perfect-fifth) times 2` | G5 A5 G5 A5 | one sharp; signs around bars 1 and 2 |

### The pieces (F122, F129)

`expected.notes` is written from the texts and never from the compiler. Marshall compares each score with its edition at Gate B, and listens.

#### 094a, Debussy, *Clair de lune*

Read from the first edition, E. Fromont, Paris, 1905, and compared with the Mutopia encoding (public domain): both have the wavy line at the same chords. Twelve chords get `!arpeggio`, and nothing else changes.

| Bar | Right hand | Left hand |
| --- | --- | --- |
| 25, 26 | both chords of each bar | both chords of each bar |
| 55 | | `[C4 Eb4 F4 Ab4 C5]/4.!arpeggio` |
| 57 | | `[Gb3 Bb3 Db4 Eb4]/4.!arpeggio` |
| 72 | `[Ab5 Db6 F6 Ab6]/2.!arpeggio` | `[Db4 Ab4 Db5 F5]/2.!arpeggio` |

Bars 25 and 26:

```
pno.rh: "dim. molto" dim { 8va { [Ab5 Db6 Ab6]/2.-!arpeggio [Ab5 Db6 Ab6]/4.-!arpeggio | [Ab5 Db6 Ab6]/2.-!arpeggio } [Ab4 Eb5 Ab5]/4.!arpeggio }
pno.lh: dim { ped ([F4 Ab4 Db5 F5]/2.-!arpeggio ped [Fb4 Ab4 Bb4 Db5 Fb5]/4.-!arpeggio | ped [Eb4 Gb4 Ab4 Db5 Eb5]/2.-!arpeggio) ped [Ab3 Eb4 Gb4 C5]/4.!arpeggio }
```

#### 099a, Satie, *Gymnopédie No. 1*

**Source:** the original edition, in the scan at Wikimedia Commons (public domain, dated Paris, 1888), which prints all 78 bars. Every note was compared with the Mutopia encoding (public domain): there is no difference. Bars 40 to 69 have the same notes as bars 1 to 30, so they are written once, as `theme`. The first ending closes on D major and the second on D minor.

```
title "Gymnopédie No. 1"
style romantic
final-rit on
time 3/4
tempo 4=72 "Lent et douloureux"
part pno piano
key D major {
  block theme {
    pno.rh.1: pp R | R | R | R | pp r/4 cresc { (F#5 A5 | G5 F#5 C#5 | B4 C#5 } dim { D5 | A4/2.) } | f F#4/2.~ | F#4~ | F#4~ | F#4 | pp r/4 cresc { (F#5 A5 | G5 F#5 C#5 | B4 C#5 D5 } | dim { A4/2. | C#5 | F#5 } | E4~ | E4~ | E4) | p (A4/4 cresc { B4 C=5 | E5 D5 B4 | D5 C=5 B4 } | dim { D5/2.~ } | D5/2) cresc { (D5/4 | E5 F=5 G5 | A5 C=5 D5 } | dim { E5 D5 B4 | D5/2.~) }
    pno.rh.2: r/4 [D4 F#4]/2 | r/4 [C#4 F#4]/2 | r/4 [D4 F#4]/2 | r/4 [C#4 F#4]/2 | r/4 [D4 F#4]/2 | r/4 [C#4 F#4]/2 | r/4 [D4 F#4]/2 | r/4 [C#4 F#4]/2 | r/4 [D4 F#4]/2 | r/4 [C#4 F#4]/2 | r/4 [D4 F#4]/2 | r/4 [C#4 F#4]/2 | r/4 [D4 F#4]/2 | r/4 [C#4 F#4]/2 | r/4 [D4 F#4]/2 | r/4 [C#4 F#4]/2 | r/4 [C#4 F#4]/2 | r/4 [D4 F#4]/2 | _/2. | r/4 [D4 G4]/2 | r/4 D4/2 | r/4 [C=4 E4]/2 | r/4 E4/2 | r/4 E4/2 | _/4 D4/2 | _/4 D4/2 | r/4 [C=4 F=4]/2 | r/4 [C=4 E4]/2 | r/4 E4/2 | r/4 D4/2
    pno.lh.1: pp _/4 B3/2 | _/4 A3/2 | _/4 B3/2 | _/4 A3/2 | _/4 B3/2 | _/4 A3/2 | _/4 B3/2 | _/4 A3/2 | f _/4 B3/2 | _/4 A3/2 | _/4 B3/2 | _/4 A3/2 | pp _/4 B3/2 | _/4 A3/2 | _/4 B3/2 | _/4 A3/2 | _/4 A3/2 | _/4 B3/2 | r/4 [G3 B3]/2 | _/4 B3/2 | _/4 [F=3 A3]/2 | p _/4 A3/2 | _/4 [G3 B3]/2 | _/4 [D3 G3 B3]/2 | r/4 [C=3 E3 A3]/2 | r/4 [C=3 F#3 A3]/2 | _/4 A3/2 | _/4 A3/2 | _/4 [D3 G3 B3]/2 | _/4 [C=3 E3 A3]/2
    pno.lh.2: ped G2/2. | ped D2/2. | ped G2/2. | ped D2/2. | ped G2/2. | ped D2/2. | ped G2/2. | ped D2/2. | ped G2/2. | ped D2/2. | ped G2/2. | ped D2/2. | ped G2/2. | ped D2/2. | ped G2/2. | ped D2/2. | ped F#2/2. | ped B1/2. | ped E2/2. | ped E2/2. | ped D2/2. | ped A1/2. | ped D2/2. | ped D2/2. | ped D2/2. | ped D2/2. | ped D2/2. | ped D2/2. | ped D2/2. | ped D2/2.
  }
  block major-end {
    pno.rh.1: D5/2 cresc { (D5/4 | G5/2. | F#5 } | B4/4 A4 B4 | C#5 D5 E5 | C#5 dim { D5 E5 | F#4/2. } | [C=4 E4 A4 C=5]) | [D4 F#4 A4 D5]
    pno.rh.2: r/4 D4/2 | r/4 [E4 G4]/2 | r/4 [C#4 F#4]/2 | r/4 [D4 F#4]/2 | r/4 [C#4 E4 A4]/2 | r/4 [C#4 F#4 A4]/2 | r/4 D4 [D4 G4] | _/2. | _/2.
    pno.lh.1: _/4 [C=3 F#3 A3]/2 | _/4 B3/2 | _/4 A3/2 | _/4 B3/2 | _/2. | _/4 A3/2 | r/4 [B2 A3] [E3 B3] | _/2. | _/2.
    pno.lh.2: ped D2/2. | ped E2/2. | ped F#2/2. | ped B1/2. | ped E2/2. | ped E2/2. | ped E2/2. | ped [A2 G3]/2. | ped [D2 A2 D3]/2.
  }
  block minor-end {
    pno.rh.1: D5/2 cresc { (D5/4 | G5/2. | F=5 } | B4/4 C=5 F=5 | E5 D5 C=5 | E5 D5 C=5 | dim { F=4/2. | [C=4 E4 A4 C=5] } | [D4 F=4 A4 D5])
    pno.rh.2: r/4 D4/2 | r/4 [E4 G4]/2 | r/4 [D4 F=4 A4]/2 | r/4 [C=4 F=4]/2 | r/4 [C=4 E4 A4]/2 | r/4 [C=4 F=4 A4]/2 | r/4 D4 [D4 G4] | _/2. | _/2.
    pno.lh.1: _/4 [C=3 F#3 A3]/2 | _/4 B3/2 | _/4 A3/2 | _/4 A3/2 | _/2. | _/4 A3/2 | r/4 [B2 A3] [E3 B3] | _/2. | _/2.
    pno.lh.2: ped D2/2. | ped E2/2. | ped E2/2. | ped E2/2. | ped E2/2. | ped E2/2. | ped E2/2. | ped [A2 G3]/2. | ped [D2 A2 D3]/2.
  }
}
form theme major-end theme minor-end
```

Typed out in full, with the slurs over the two joins closed in the next bar (Q10), the same text compiles with 0.13 without errors or hints, and lasts 3 minutes 16 seconds.

**Where our score differs from the print:**

- The print gives the two halves slightly different slurs and hairpins. Ours are the same in both. The first slur ends at bar 8, as the second half has it. The long slur of bar 13 ends with the tied E, at bar 21, because a slur ends on the last note of a tie; the print ends it at bar 19, and in the second half at bar 59. The hairpins are those of the first half.
- The `f` of bars 9 and 48, the `pp` of bar 40 and the `p` of bar 61 stand before the second beat in the print. Ours are on the first beat, where the print has the same signs elsewhere.
- In the print, one stem joins the notes of a chord on both staves. Ours has a stem on each staff.
- In bars 37 and 76 the left hand has three lines. The two upper ones are written as chords.
- Ours are the tempo number, 72, the pedal in every bar (the print has none), and the slower end, `final-rit on`.

### Changed expectations

| What | Now | In 0.14 |
| --- | --- | --- |
| `094a` and its snapshots | plain chords | rolled chords (D2) |
| Fixtures and snapshots of E0120, which lists the marks | twelve marks | also `!arpeggio` |
| `022-E0313-block-end`: `C4/1~` in block 1, `C4/1` in block 2 | an error | correct: a tie from block to block (D5). The mistake gets a new fixture, where the next block starts with another note |
| `088-E0313-a-tie-out-of-the-upbeat`: `C5/4~`, then `C5/2.` in bar 1 | an error | correct, for the same reason |
| The fixtures of E0209 and E0412 with a word after `block` | "is no kind of block" and the like | a word that starts with a small letter is a name, except `free`, `upbeat` and `pickup`, which keeps its message. Which fixtures change, and to what, is shown to Marshall with F123 |

`compile(source)` keeps its form. Core IR gets a mark for rolled chords, a name for a section, and how often a repeated section is played. No other approved score or sound changes.

## 7. Done means

F121 to F130 pass `./verify` with evidence; the evaluator's findings are fixed or accepted by Marshall; `VERIFY.md` is written; Marshall finds the scores right, apart from the differences listed, and the performances musical, and approves 0.14 at Gate B in their own words. Then the tag, the installers and the docs, when Marshall asks for them.
