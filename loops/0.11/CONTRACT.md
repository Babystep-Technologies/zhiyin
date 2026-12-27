# Version 0.11 contract: beams, and two complete pieces

**Status: APPROVED at Gate A (2026-12-27).** Marshall: "approve both texts and 0.12 plan, start on the beams". Before that Marshall approved the recommendations of `QUESTIONS.md`, Q1 to Q7, and chose four pieces: "let's do Beethoven Fur Elise, Chopin Nocturne in Eb major, Bach Invention, and Mozart Sonata facil". Bach and Mozart are here. Für Elise and the Nocturne need notation planned for 0.12 and are the two pieces that version must deliver (Q8).

**Revision 1 (2026-12-27), approved by Marshall:** "approve the test changes and beam details, continue with F84". (a) On a piano a dynamic or hairpin belongs to the hand that writes it, and the score shows whose it is (D8, new feature F90; the rule, its fixtures 068a to 068d and every changed test are in `QUESTIONS.md`, Q10). The Mozart text writes its dynamics in both hands. (b) Three details of the beam rules (Q9): `/32` and `/64` have beats as `/16` has; a note belongs to the beat it starts in; "nothing shorter or dotted" counts rests.

**Revision 2 (2026-12-27), asked for by Marshall:** a player in the playground (D9, new feature F91). "I want to be able to pause playing, and have a line tracker to show me where the score is at", "select a place in either score or zhiyin code, and hit play and start playing there", "highlight a section either in score or in code, and just play the highlighted part", and "a play mode where, as the play progress, the screen automatically scrolls up and down based on where it's being played". Of three sketches Marshall chose the player along the bottom: "build B", "and yes, this goes into 0.11". The language, the scores and the sound files do not change.

**Revision 3 (2026-12-27), approved by Marshall:** "approve all three message changes, continue with F89" (`QUESTIONS.md`, Q13). Every `zy` command prints a message's advice on a second line. E0206 and E0321 have advice. E0320 says "grace notes need a note after them in the bar". Changed with it: `038-E0320-end`, `038-E0320-rest`, `038-E0321`, `041-E0206-use`, `043-E0320-dynamic` and their snapshots.

**Revision 4 (2026-12-27), approved by Marshall:** "yes, print `sfz` once when both hands have it", and "approve all" for `QUESTIONS.md`, Q14 and Q15. (a) `!sfz` on a piano is placed as D8 places a dynamic: once between the staves when both hands have it at one moment, above for the right hand alone, below for the left alone; side by side with a dynamic only when both are for the same hand or hands. Fixtures 069a to 069c; `tools/oracle.py` reads it so; two counts in `playground/tests/evaluation-0-9.spec.mjs` change from 5 and 6 to 2 and 3. The sound does not change. (b) The player: an edit forgets the place, the part and the pause at the first key, and while the text has an error Play and the slider work on the last good score; a rectangle in the score chooses a part with Highlight off too; a click in the source leaves Follow on. (c) `spec/errors.md` explains E0102 and E0303 for all their messages. (d) Two more selftest cases, 19 in all: a missing final barline, and a dynamic for the wrong hand.

**Revision 5 (2026-12-27), asked for by Marshall at Gate B:** "Make sure that it's still the same instrument, but sound softer. The `p, pp, ppp` / `f, ff, fff` should have consistency", and after listening: "yes it sounds like one piano now, approve 0.11" (`QUESTIONS.md`, Q16). The piano keeps one tone from `ppp` to `fff`: each step up is louder and never duller. Only the synthesizer changes (`crates/zy-synth`), not the score, the MIDI files or the loudness numbers.

**Renumbered on 2026-12-27.** This was first drafted as 1.0. Marshall: "change the version to 0.11 instead of 1.0 … all the known feature should be pre 1.0 (0.11, 0.12, etc.)". The planned versions 1.1 to 1.8 are now 0.12 to 0.19. What only makes sense at 1.0 left this contract: the line `zhiyin 1.0` and its promise, and the public release with its installing lines. Their design is kept in the implementation plan, "1.0".

**Process:** the same loop as 0.1 to 0.10: a contract approved by Marshall (Gate A), one feature per session checked by `./verify`, an independent evaluation, then `VERIFY.md` and Gate B. Scope: "0.11" of the implementation plan. **Gate A approves F83 to F89 in full, the change to every approved score snapshot (D3), and the changes to tests and tools listed in section 6.**

## 1. Goal

Two complete pieces, Bach's Invention No. 1 and the first movement of Mozart's Sonata K. 545, look like a printed edition and sound played. Every error of the compiler is written down with an example.

**What a trial showed (December 27).** Both pieces already compile with 0.10, with no new syntax. Their scores do not look like an edition for one reason: **zhiyin draws no beams**, so every eighth and sixteenth has a flag of its own. The plan says zhiyin decides beaming; no version ever listed it. The last barline is also a plain one. With beams and a final barline added by a script, Verovio drew them close to the printed pages.

## 2. In scope

- **Beams** (D1) and the **final barline** (D2).
- **The new version numbers** in the compiler's messages (D4).
- **The two pieces**, note for note against a free edition (D5).
- **Every error with an example** (D6).
- **Playground** for 0.11 (D7), with a **player** (D9).

## 3. Out of scope (later versions)

Everything in the plan's 0.12 to 0.19, in particular two voices, tuplets, pedal and free bars, and with them Für Elise and the Nocturne in E flat (0.12, Q8), repeat signs (0.13, Q2), the formatter and click-to-source (0.16). The version line, the stability promise, the public release, the installing lines, the announcement, the language reference and the conformance suite (1.0, Q7). Also: clef changes (Q4); notes after a trill, which the Mozart would use (section 6); a `composer` line; choosing beams by hand; beams across a barline or between staves; stem directions, which Verovio chooses; the tutorial and the website; the lossless syntax tree and lasting note IDs (Q6).

## 4. Decisions

| # | Decision | Proposal |
| --- | --- | --- |
| D1 | Beams (Q3) | The rules below. The score alone changes; the sound, the Core IR and the text do not |
| D2 | The final barline | The last bar of every piece ends with a thin and a thick line, on every part |
| D3 | Approved scores change | D2 changes all 280 score snapshots, and D1 those with short notes that join (at most 42). A script compares each old and new snapshot: they may differ only by added `<beam>` and `<barline>` elements. Its result goes in the commit |
| D4 | Version numbers in messages | Tuplets and hidden rests "arrive in 0.12" instead of 1.1. Fingering for other instruments has no version yet, so "comes after 1.0" becomes "comes in a later version". Nothing else in a message changes |
| D5 | The two pieces (Q1, Q2, Q4) | Section 6 has their text and where each comes from. The notes, lengths, ornaments and small notes are the printed edition's. The Mozart has the dynamics of its 1878 edition, all of them and no others: Marshall asked for "more dynamics in the piece". The Bach has none, as it has none in print. No slurs, staccato dots or fingers. Nothing is copied from an encoding with a licence of its own: such files were only compared with |
| D6 | The errors | `spec/errors.md`: every code the compiler can give, with an example, its message and its help. A test fails if a code is missing or an example gives anything else. Marshall reads this list once, as the plan's "pass over error messages"; each wording they change is a revision of this contract. The texts in `spec/` are under CC BY 4.0, said in `spec/LICENSE`; the code and the fixtures stay MIT (Q5) |
| D7 | Playground | The heading says 0.11; What's new gains a 0.11 section. Old versions stay at their addresses, and old share links open as before |
| D8 | One hand or both (Q10) | A dynamic or hairpin is for the hand whose line it is in. In the right hand only, it prints above the upper staff; in the left hand only, below the lower staff; the same in both at one moment, once, between the staves |
| D9 | The player | The rules below. Playground only; the compiler's timeline says in addition which words each performed note sounds |

**The player (D9).** It stays at the bottom of the window: back to the start, Play, the bar the music is at, a slider over all bars, and the Follow switch.

1. **Pause** keeps the place and Resume goes on from there. A line over the score shows the place, over every staff, and moves as the music is heard, so it slows down with a `rit`.
2. **A place.** A click on a note in the score or on a word in the source is where the next Play starts; a dashed line shows it. A click beside a word takes the next word on that line. Typing chooses no place. The slider does the same, and moves the music at once when it is playing.
3. **A part.** Selected words, or a rectangle in the score, are the part: Play sounds exactly those notes, so one hand alone when only one is selected, and then stops. A tied note sounds whole. "Clear part" or Escape takes it away.
4. Choosing a place or a part while it plays does not interrupt; the next Play uses it. An edit forgets the place, the part and the pause.
5. **Follow** scrolls the page to the line of the score that sounds and the source to its word. Scrolling by hand or typing puts it aside until the switch or the next Play. The browser remembers the switch.

**The beam rules (D1).** They choose what most editions do and always let the reader see the beat.

1. Notes shorter than a quarter, next to each other on one staff and in one bar, are joined when they lie in the same beat. A rest, a quarter or a longer note ends the beam. A note alone keeps its flag. Each written piece of a tied note counts as a note; a chord counts as one.
2. The beat is a quarter in `/1`, `/2` and `/4`. In `/8` and `/16` with a multiple of 3 above, it is three of them. In the other `/8` it is two eighths, and in the other `/16` two sixteenths; with an odd number above, the last beat has three (5/8 is 2 + 3).
3. Plain eighths join across beats. In 2/4, 4/4 and every `/2`, neighbouring beats of nothing shorter or dotted join within each half note. In 3/4 they join across the whole bar, but only whole beats, so that `C/4. D/8 E F` does not look like 6/8.
4. Sixteenths have a second line, 32nds a third, 64ths a fourth. Where a neighbour in the beam has no such line, it is a short hook, by the rule already used for grace notes.
5. Grace notes between two notes do not break their beam, and keep their own.

## 5. Features

| ID | Feature | Fixtures and tests | Depends on |
| --- | --- | --- | --- |
| F83 | Beams (D1); the oracle works out the beams of every fixture by itself; one selftest case | `065a` to `065n`, selftest `000-harness-broken-beams` | none |
| F84 | The final barline (D2); the oracle checks it on every fixture | every fixture | F83 |
| F85 | Version numbers in messages (D4) | the seven changed fixtures of section 6 | none |
| F86 | Bach, Invention No. 1 | `066a` | F84 |
| F87 | Mozart, Sonata K. 545, first movement | `067a` | F84 |
| F88 | Every error with an example (D6) | a test over `spec/errors.md` | F85 |
| F89 | Playground for 0.11 (D7); `tools/verify.py` requires the new tests | P61 to P64 | F87 |
| F91 | The player (D9), built before F85 | P65 to P72 | F84 |
| F90 | A dynamic belongs to the hand that writes it (D8); built after F83 | `068a` to `068d`, and the changed tests of Q10 | F83 |

## 6. Expected results (approved)

### 065 beams (F83)

A new file, `expected.beams`, has one line for each bar and staff. Square brackets hold the notes under one beam. Every fixture is `melody:` on the default part.

| Fixture | Time | Bar | Beams |
| --- | --- | --- | --- |
| 065a 4/4 eighths | 4/4 | `C4/8 D E F G F E D` | `[C D E F] [G F E D]` |
| 065b after a rest | 4/4 | `r/8 D4 E F G/4 A` | `r [D E F] G A` |
| 065c off the beat | 4/4 | `C4/4. D/8 E F G/4` | `C D [E F] G` |
| 065d none to join | 4/4 | `C4/8 D/4 E/8 F/2` | `C D E F` |
| 065e mixed lengths, hooks | 4/4 | `C4/16 D E F G/8 F E/8. D/16 C D/8 E/16` | `[C D E F] [G F] [E D] [C D E]` |
| 065f 3/4 | 3/4 | `C4/8 D E F G A` | `[C D E F G A]` |
| 065g 3/4, not 6/8 | 3/4 | `C4/4. D/8 E F` | `C D [E F]` |
| 065h 6/8 | 6/8 | `C4/8 D E F/4 G/8` | `[C D E] F G` |
| 065i a siciliano | 6/8 | `G4/8. F/16 E/8 D/8. C/16 D/8` | `[G F E] [D C D]` |
| 065j 5/8 | 5/8 | `C4/8 D E F G` | `[C D] [E F G]` |
| 065k 2/2 | 2/2 | `C4/8 D E F G F E D` | `[C D E F] [G F E D]` |
| 065l a chord, a tie, a grace note | 4/4 | `[C4 E4]/8 D~ D acciaccatura { F4 } E C/2` | `[[C E] D D E] C`; the tie is drawn inside the beam |
| 065m sixteenths and 32nds | 4/4 | `C4/8 D/16 E/32 F G/4 C/2` | `[C D E F] G C`; line 1 on all four, line 2 on D E F, line 3 on E F |
| 065n two staves | 4/4 | `pno.rh: C5/8 D E F G/2`, `pno.lh: C3/4 D/8 E F/2` | rh `[C D E F] G`; lh `C [D E] F` |

Selftest: `000-harness-broken-beams` is 065a with a beam across the middle of the bar. `./verify --selftest` must catch it (17 checks).

### 066 and 067, the two pieces (F86, F87)

`expected.notes` is written from the editions below, not from the compiler's output. Each fixture also has `expected.beams`. Each half is written once, without repeat signs (Q2). Marshall compares each score with its edition at Gate B, and listens.

| Fixture | Piece | Edition followed | How the text was checked |
| --- | --- | --- | --- |
| 066a | Bach, Invention No. 1, BWV 772, 22 bars | Bach-Gesellschaft, through two encodings | All 458 notes agree with the Humdrum encoding in pitch, place and length. The ornaments are those of the Mutopia encoding |
| 067a | Mozart, Sonata K. 545, first movement, 73 bars | Breitkopf & Härtel, *Mozarts Werke*, series 20 no. 15, 1878 | 1,277 of 1,278 notes agree with the Humdrum encoding; the other, G sharp in bar 23, is as the print has it. The small notes and bars 31 and 32, where the encodings differ, follow the print |

**Where the score will differ from the print, because the language cannot write it yet:**

- **Mozart:** *cresc.* and *decresc.* are drawn as hairpins, not as words with dashes. The left hand stays in the bass clef. The two small notes that end the trills of bars 25 and 70 are missing.
- **Bach:** ledger lines instead of a change of clef.

**066a**

```
title "Invention No. 1"
tempo 72
part pno piano
block 1..6 {
  pno.rh: r/16 C4 D E F D E C G4/8 C5 B4!prall C5 | D5/16 G4 A B C5 A4 B G D5/8 G F!prall G | E5/16 A G F E G F A G F E D C E D F | E5/16 D C B4 A C5 B4 D5 C B4 A G F# A G B | A4/8 D C5/8.!mordent D/16 B4 A G F# E G F# A | G4/16 B A C5 B4 D5 C E D B4/32 C5 D/16 G B4/8!prall A/16 G
  pno.lh: r/2 r/16 C3 D E F D E C | G3/8 G2 r/4 r/16 G3 A B C4 A3 B G | C4/8 B3 C4 D E G3 A B | C4/8 E3 F# G A B C4/4~ | C4/16 D3 E F# G E F# D G3/8 B2 C3 D | E3/8 F# G E B2/8. C3/16 D/8 D2
}
block 7..14 {
  pno.rh: G4/8 r r/4 r/16 G4 A B C5 A4 B G | F#4/8!prall r r/4 r/16 A4 B C5 D B4 C5 A4 | B4/8 r r/4 r/16 D5 C B4 A C5 B4 D5 | C5/8 r r/4 r/16 E5 D C B4 D5 C# E | D5/8 C# D E F A4 B C#5 | D5/8 F#4 G# A B C5 D/4~ | D5/16 E4 F# G# A F# G# E E5 D C E D C B4 D5 | C5/16 A5 G# B A E F D G#4 F5 E D C/8 B4/16 A
  pno.lh: r/16 G2 A B C3 A2 B G D3/8 G F# G | A3/16 D E F# G E F# D A3/8 D4 C D | G3/16 G4 F E D F E G F4/8 E F D | E4/16 A G F E G F A G4/8 F G E | F4/16 Bb A G F A G Bb A G F E D F E G | F4/16 E D C B3 D4 C E D C B3 A G# B A C4 | B3/8 E D4/8.!mordent E/16 C B3 A G F# A G# B | A3/16 C4 B3 D4 C E D F E/8 A3 E4 E3
}
block 15..22 {
  pno.rh: A4/16 A5 G F E G F A G/2~ | G5/16 E F G A F G E F/2~ | F5/16 G F E D F E G F/2~ | F5/16 D E F G E F D E/2~ | E5/16 C D E F D E C D E F G A F G E | F5/16 G A B C6 A5 B G C6/8 G5 E D/16 C | C5/16 Bb4 A G F A G Bb A B= C5 E4 D C5 F4 B | [E4 G4 C5]/1!fermata
  pno.lh: A3/8 A2 r/4 r/16 E4 D C B3 D4 C# E | D4/2~ D/16 A3 B C4 D B3 C4 A3 | B3/2~ B/16 D4 C B3 A C4 B3 D4 | C4/2~ C/16 G3 A Bb C4 A3 Bb G | A3/8 Bb A G F D4 C Bb3 | A3/8 F4 E D E/16 D3 E F G E F D | E3/8 C D E F/16 D E F G/8 G2 | [C2 C3]/1!fermata
}
```

**067a**

```
title "Sonata in C, K. 545, first movement"
tempo 132
part pno piano
block 1..8 {
  pno.rh: p C5/2 E/4 G | B4/4. C5/16 D C/4 r | A5/2 G/4 C6 | G5 F/8!tr E/16 F E/4 r | A4/8 B/16 C5 D E F G A G F E D C B4 A | G/8 A/16 B C5 D E F G F E D C B4 A G | F/8 G/16 A B C5 D E F E D C B4 A G F | E/8 F/16 G A B C5 D E D C B4 A G F E
  pno.lh: p C4/8 G E G C G E G | D G F G C G E G | C A4 F A C4 G E G | B3 G4 D G C G E G | F/4 r r [F3 C4] | [E3 C4] r r [E3 C4] | [D3 C4] r r [D3 B3] | [C3 C4] r r [C3 E]
}
block 9..16 {
  pno.rh: cresc { D4/8 E/16 F G A B C#5 D A4 B C5 D E F G | A B C6 B5 A G F E F G A G F E D C } | f B4/8 G5 E C D G E C | D/4 [B4 D5 G] G4 r | p r/1 | D6/8 B5 G/4. A/16 B A/8 G | G/8.!tr F#/16 F/4 r/2 | D6/8 B5 G/4. A/16 B A/8 G
  pno.lh: cresc { [F3 A]/1 | F/4. G/8 A/4. F#/8 } | f G2/16 B D3 G G2 C3 E G G2 B D3 G G2 C3 E G | G2/4 G3 G2 r | p C#4/16 D C D C D C D C= D C D C D C D | B3 D4 B3 D4 B3 D4 B3 D4 B3 D4 B3 D4 B3 D4 B3 D4 | C D B3 D4 A3 D4 B3 D4 C D B3 D4 C D A3 D4 | B3 D4 B3 D4 B3 D4 B3 D4 B3 D4 B3 D4 B3 D4 B3 D4
}
block 17..25 {
  pno.rh: G5/8.!tr F#/16 F/4 r/2 | D6/4 r/16 D B5 G E/4 r/16 E G E | C6/4 r/16 C A5 F# D/4 r/16 D F D | B5/4 r/16 B G E C/4 r/16 C E C | A5/4 r/16 A F# D B4/4 r/16 G5 D B4 | cresc { A/2 B/16 C5/8. D#/16 E/8. | G#/16 A/8.~ A/8 B/32 A G A C6/8 A5 C6 A5 | B G D6/2 C/16 B5 A G | A5/1!tr }
  pno.lh: C4/16 D B3 D4 A3 D4 B3 D4 C D B3 D4 C D A3 D4 | r B3 D4 G B/4 r/16 C4 E G C5/4 | r/16 A3 C4 F# A/4 r/16 B3 D4 F B/4 | r/16 G3 B E4 G/4 r/16 A3 C4 E A/4 | r/16 F#3 A D4 F#/4 r/16 G3 B D4 G/4 | cresc { [C E]/8 [C E] [C E] [C E] [C E] [C E] [C E] [C E] | [C E] [C E] [C E] [C E] [C E] [C E] [C E] [C E] | D/16 B4 G B D4 B4 G B D4 B4 G B D4 B4 G B | D4/16 C5 F#4 C5 D4 C5 F4 C5 D4 C5 F4 C5 D4 C5 F4 C5 }
}
block 26..32 {
  pno.rh: f G5/4 G/16 D G B D6 B5 G B C6 A5 F# A | G/4 G4/16 D G B D5 B4 G B C5 A4 F# A | G/4 [D5 B5] [B4 G5] r | f G4 G5/16 D G Bb D6 B5 G B C6 A5 F# A | G/4 G4/16 D G Bb D5 B4 G B C5 A4 F# A | G/4 r r/16 G5 Bb A G F E D | C#/4 r r/16 C#6 E D C Bb5 A G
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
  pno.rh: E6/4 r/16 E C A5 F/4 r/16 F A F | D6/4 r/16 D B5 G E/4 r/16 C6 G5 E | D/2 cresc { C#/16 D/8. C/16 D/8. | A/2 G#/16 A/8. G/16 A/8. | G/8 A/16 B C6 D E D C B5 A G F E D C | D/1!tr } | f C/4 C/16 G4 C5 E G E C E F D B4 D5 | C/4 C4/16 G3 C4 E G E C E F D B3 D4 | C4/4 [E5 G C6] C5 r
  pno.lh: r/16 C4 E A C5/4 r/16 D4 F A D5/4 | r/16 B3 D4 G B/4 r/16 C4 E G C5/4 | r/8 [F4 A] [F A] [F A] cresc { [F A] [F A] [F A] [F A] | r [F#3 C4 Eb] [F3 C4 E] [F3 C4 E] [F3 C4 E] [F3 C4 E] [F3 C4 E] [F3 C4 E] | G3/16 E4 C E G3 E4 C E G3 E4 C E G3 E4 C E | G3 F4 B3 F4 G3 F4 B3 F4 G3 F4 B3 F4 G3 F4 B3 F4 } | f [C E]/4 r r [G3 D4 F] | [C E] r r [G2 D3 F] | [C3 E]/4 [C C4] [C2 C3] r
}
```

### 069 `sfz` on a piano (Revision 4)

After `part pno piano`. A plain note is 80, `!sfz` adds 32; under `p` they are 52 and 84.

| Fixture | Source | Signs in the score | Loudness |
| --- | --- | --- | --- |
| 069a both hands | `pno.rh: C5/2!sfz D` ⏎ `pno.lh: C3/2!sfz D` | one `sfz`, between the staves | rh 112, 80; lh 112, 80 |
| 069b one hand | `pno.rh: C5/2!sfz D` ⏎ `pno.lh: C3/2 D!sfz` | above the right hand's C5, below the left hand's D3 | rh 112, 80; lh 80, 112 |
| 069c with a dynamic | `pno.rh: p C5/4!sfz p D!sfz p E!sfz p F` ⏎ `pno.lh: p C3/4!sfz p D E!sfz p F!sfz` | beat 1: `p sfz` between; beat 2: `p` between, `sfz` above; beat 3: `p` above, `sfz` between; beat 4: `p` between, `sfz` below | rh 84, 84, 84, 52; lh 84, 52, 84, 84 |

### Changed expectations (approved by this contract)

| What | Before | After |
| --- | --- | --- |
| Every score snapshot | flags, a plain last barline | D1 to D3 |
| `003c`, `012-length-leading-zero`, `036-E0103-chord-length` and their snapshots | "tuplets arrive in 1.1" | "tuplets arrive in 0.12" |
| `018-E0208-hidden`, `020-E0208-hidden-length` and their snapshots | "hidden rests arrive in 1.1" | "hidden rests arrive in 0.12" |
| `046-E0325`, `056-E0325-finger` and their snapshots | "fingering for the violin comes after 1.0" (the guitar in 056) | "fingering for the violin comes in a later version" |
| 049d, 049e, 049i, 050f, 050g, 051g, 060c, their snapshots, 049h's, `crates/zhiyin/tests/arrival.rs` | one dynamic for both hands | written in both hands (Q10). No expected note, loudness or sign changes |
| `tools/oracle.py` | does not read beams or barlines | works out both by itself and compares; reads `expected.beams` |
| `tools/verify.py` | browser tests to P60; 16 selftest checks | to P72; 17 checks |
| `spec/grammar-and-core-ir.md`, `spec/cli.md` | up to 0.10 | D1, D2 and D4 |

Every sound and Core IR snapshot, and every other diagnostics snapshot, stays as it is.

### Playground browser tests (F89)

| # | Steps | Expected |
| --- | --- | --- |
| P61 | Open All syntax | A 0.11 section above 0.10 with the item `beams`; its example compiles with no errors |
| P62 | Type the 066a text | No errors; two staves, beams, a final barline; Play sounds |
| P63 | Highlight: select a note under a beam in the source, then click another in the score | The right note lights each time |
| P64 | Play 065a with Spotlight on | Each note under a beam lights in its turn |
| P65 | Play, Pause, Resume | The place is kept and the music goes on from it |
| P66 | Look at the line on two staves at several moments | On the note that sounds, between two notes in between, over both staves |
| P67 | Click a note, then a word, then "back to the start"; also with Highlight off | Play starts there each time; after typing alone, at the start |
| P68 | Select words of the left hand, then of both hands | Only those notes sound, and only they light up; "Clear part" brings all back |
| P69 | Draw a rectangle in the score; press Escape | Only its notes sound; then the whole piece again |
| P70 | Click the slider of a piece of 60 bars, stopped and playing | The music and the bar number go there |
| P71 | Play far into a long piece with Follow on; scroll by hand; press Follow | The line stays in view; left alone after scrolling; in view again |
| P72 | Pause a part, then edit | Play starts at the beginning, with every note |

What's new for 0.11, summary "Scores now have beams and a final barline, as in print.": `beams` ("Beams": "Eighths and shorter notes are joined, beat by beat. There is nothing to write.", example `melody: C5/8 D E F G/16 F E D C/4`).

## 7. Done means

F83 to F91 pass `./verify` with evidence; the evaluator's findings are fixed or accepted by Marshall; `VERIFY.md` is written; Marshall finds both scores right against the editions, apart from the differences listed in section 6, and the performances musical, and completes `VERIFY.md` at Gate B; the version is set to 0.11.0 in the same commit as their approval, the playground builds to `/v0.11/`, and the tag `v0.11.0` is made when Marshall asks.
