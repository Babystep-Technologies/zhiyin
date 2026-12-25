# Version 0.9 contract: expression

**Status:** approved by Marshall at Gate A on 2026-12-24 ("approve"), with the recommendations of `QUESTIONS.md` Q2 to Q9 as drafted. Q1: a dynamic sets both hands, and Marshall asked for a way to set one hand only: `p:rh` and `p:lh` (Q10, D5). Q11: a tied note has only one of staccato, tenuto and portato (D3). The four expected results that follow from Q10 were approved the same day ("approve, continue with F66").

**Process:** the same loop as 0.1 to 0.8: a contract approved by Marshall (Gate A), one feature per session checked by `./verify`, an independent evaluation, then `VERIFY.md` and Gate B. Scope: iteration 14 of the implementation plan (version 0.9; white paper, "Tempo", "Dynamics" and "Articulation and legato"; the grammar document's "Fingering, dynamics and marks"). **Gate A approves F65 to F72 in full, the Core IR change (D13), and the changes to approved tests and tools listed in section 6.**

## 1. Goal

A person writes how the notes are played, in the words and signs a printed score uses. `p` and `f` set the loudness, `cresc { }` grows, `( )` is a slur, `C5/4'` is staccato, `!accent` stresses one note, and `rit { }`, `a-tempo` and `!fermata` bend the time. The score prints each mark, and the sound follows it.

A piece that uses none of the new marks keeps its score and its sound: every existing snapshot and fixture stays as it is, except the ones section 6 lists.

## 2. In scope

- **Marks on one note** (D1 to D3): `'` staccato, `-` tenuto, `-'` portato, `!accent`, `!sfz`, `!fermata`.
- **Dynamics** (D4 to D6): the eight words from `ppp` to `fff`, and the hairpins `cresc { }` and `dim { }`.
- **Slurs** (D7, D8): `( )`, across barlines and blocks.
- **Tempo** (D9 to D12): a word and a metronome mark, a new tempo inside the piece, `rit { }`, `accel { }`, `a-tempo`, and the hold of a fermata.
- **The Core IR** (D13), **score** (D14), **errors** (D15), **playground and Spotlight** (D16).

## 3. Out of scope (later versions)

The four performance rules, and a small gap between plain notes (0.10, Q4); a slur inside a slur, and one note that ends a slur and starts the next; a slur from a grace note to its main note; `!fp`, the strong accent (^ on paper), the staccato wedge; `legato { }` and `stacc { }` for a passage; *cresc.* written as a word; a hairpin or `rit` that goes on into the next line of text; a swell on one held note of a violin, flute or cello (a hairpin sets the loudness at which each note starts); choosing the side a mark prints on; `perform` settings that change the numbers in this contract; a chosen strength for `rit` other than arriving at a tempo; swing; *rubato* (1.6). No tutorial lessons (Marshall, 2026-12-23: every lesson waits until V1 is ready).

**Known limit, not new:** when both hands of a piano play the same key at once, the MIDI file has one key for both, and the first hand to let go ends the sound. Staccato in one hand can now cut the other hand's note short.

## 4. Decisions needed at Gate A

| # | Decision | Proposal |
| --- | --- | --- |
| D1 | Writing a mark on one note (Q5) | Right after the note and its length, with no space, like the ornaments: `C5/4'` staccato (a dot), `C5/4-` tenuto (a line), `C5/4-'` portato (dot and line), `C5/4!accent`, `C5/4!sfz`, `C5/4!fermata`. They work on a note, a chord (after the `]`), a named chord, `q` and a `let` name; `!fermata` also on a rest. One note may have several (`C5/4-!accent^3`), in any order, with `~` after them all and `)` last. A `-` cannot stand right after a finger number, where it is a finger change (0.8). Marks are never carried, and `q` repeats a chord without them |
| D2 | Marks on one note: sound (Q3) | **Staccato:** half the length. **Portato:** three quarters. **Tenuto:** full length, a little louder (+8). **`!accent`:** +16, about one dynamic word louder. **`!sfz`:** +32. The number is the MIDI loudness, 1 to 127, and never passes 127. The rest of the bar does not move. An ornament fills the shortened length and all its notes take the note's loudness. Grace notes keep the plain loudness |
| D3 | Marks and ties | Accent, `!sfz` and tenuto belong to the start of a sound, so they go on the **first** note of a tie. Staccato, portato and `!fermata` belong to its end, so they go on the **last**: `C5/2!accent~ C5/8'` lasts a half and a sixteenth. Staccato halves only that last written note. A tied note is one sound, so it has at most one of staccato, tenuto and portato over the whole tie: `C5/2-~ C5/8'` is an error (E0216, Q11). Anywhere else is an error that says where to write it (E0324, E0326) |
| D4 | Dynamics (Q3) | `ppp pp p mp mf f ff fff`, a word on its own in the bar, before the note, chord, rest or grace notes it starts on. It lasts until the next one, through barlines, blocks and key changes. Before the first one, a part plays at `mf`, exactly as loud as every piece until now. The MIDI loudness is 30, 40, 52, 66, 80, 96, 112, 127. The usual numbers (16, 33, 49 …) were measured on our piano: `ppp` is 28 decibels below `mf`, close to silence |
| D5 | Who a dynamic belongs to (Q1) | The **part**. The violin's `p` leaves the cello alone. On the piano, a dynamic written in either hand sets **both** hands from that moment, as a *p* between the staves does. When both hands have a dynamic at the same moment, each hand takes its own. A hairpin works the same way; while a hand has a hairpin of its own, it follows that one. **One hand only (Q10):** `p:rh` on the right hand's line, `p:lh` on the left hand's, and `cresc:rh { }`, `dim:lh { }`. It sets that hand and leaves the other as it was; the next plain dynamic, in either line, sets both again. It prints above the right hand's staff or below the left hand's. On a part with one staff, or with the other hand's name, it is an error (E0219) |
| D6 | Hairpins | `cresc { … }` and `dim { … }` around the notes, with barlines inside if wanted; the braces close on the same line of text. The loudness of each note rises or falls evenly with its place in the hairpin, rounded down. It arrives at the dynamic written right after the `}` (a barline may stand between, and at the end of a line no note need follow: Q14), and otherwise one word louder or softer than it began, and stays there. If the dynamic after a `cresc` is not louder, the `cresc` still grows by one word and the new dynamic then starts suddenly: `cresc { C5/2 D } \| p E5/1`; the same the other way for `dim`. Notes held through the hairpin do not change |
| D7 | Writing a slur | `(` before the first note and `)` after the last: `(C5/8 D E F)`. It may cross barlines, and may close on a later line of the same staff, in another block. It holds two notes or more, starts and ends on a note or chord, and may contain rests, grace notes, dynamics and hairpins; it and a hairpin may overlap in any way. One slur at a time on a staff. On tied notes it starts on the first note of the tie and ends on the last |
| D8 | Slur: sound (Q4) | Inside the slur every note lasts until the next, as plain notes already do. At the end the hand lifts: the last note stops early by a quarter of its last written length, at most 1/8 of a second. In a slur of exactly **two** notes the second is also softer (-8): lean, then release. Staccato notes under a slur sound as portato, three quarters, which is what dots under a slur mean on paper. If the last note has a staccato, portato or tenuto mark, the mark decides its length and there is no extra lift |
| D9 | The tempo line (Q7) | `tempo 112` keeps its meaning and prints nothing, as now. New: `tempo 4=112` prints ♩ = 112; `tempo 4=112 "Allegretto"` prints the word too; the beat may be `2`, `2.`, `4`, `4.`, `8` or `8.`, so `tempo 4.=60` counts dotted quarters. `tempo "Andante"` prints the word and plays at the usual number for it, with a hint that says which: Largo 50, Larghetto 63, Adagio 70, Andante 92, Moderato 108, Allegretto 116, Allegro 138, Vivace 160, Presto 184. The first word decides (`"Allegro con brio"`), and an unknown word plays at 120 |
| D10 | A new tempo inside the piece (Q2) | The same words in a bar, before the note they start on: `C5/2 tempo 4=60 D5/2`. In a bar `tempo 60` prints ♩ = 60 as well, because the player must see it. The tempo belongs to **everyone**: it is written once, on any staff, and moves all of them. Two staves that change the tempo at the same place, or overlap a `rit`, are an error (E0327) |
| D11 | `rit { }`, `accel { }`, `a-tempo` (Q2, Q6) | Written like a hairpin: `rit { E5/4 D C5 B4 }`. The tempo slows along the curve the white paper chose (Friberg and Sundberg, *q* = 3) to **two thirds** of what it was; `accel` rises to **four thirds**. A `tempo` right after the `}` is where it arrives instead, if it lies in the right direction. `a-tempo`, before a note, returns to the last tempo written with `tempo`. Without either, the piece stays at the tempo it arrived at. `rit` and `accel` may hold a hairpin, or be inside one, but not each other. Grace notes and ornaments take their speed from the tempo where they start |
| D12 | `!fermata` (Q6) | The note under it lasts twice as long, but never more than 2 seconds longer. Everyone waits: the extra time falls after the last note that starts, on any staff, while the held note sounds, so a moving left hand plays on and then waits too. Fermatas on several staves that end together make one hold. A trill under a fermata goes on at its usual speed |
| D13 | The Core IR (needs approval, Q8) | **On events:** `Note`, `Chord` and `Rest` gain `marks: Vec<Mark>`, with `Mark` one of `Staccato`, `Tenuto`, `Portato`, `Accent`, `Sforzando`, `Fermata`. **On `Staff`:** `dynamics: Vec<Dynamic { at, level, one_hand }>` (`one_hand` for `p:rh`, Q10), `hairpins: Vec<Hairpin { from, to, kind, one_hand }>`, `slurs: Vec<Slur { first, last }>`, where a slur names its two events. **On `Piece`:** `tempo` becomes an exact number (`tempo 8=75` is 37½ quarters; whole numbers are written as before), and `tempo_mark` (the beat, number and word to print) and `tempo_changes: Vec<TempoChange { at, kind }>` are added. All are left out of the JSON when empty, so no existing snapshot changes. The Core IR holds what is written; only the sound reading works out loudness, lengths and seconds. **Invariant 15:** each mark at most once on an event, never two of staccato, tenuto and portato, only `Fermata` on a rest, and none that D3 forbids. **16:** dynamics are in order, one at a time on a staff, each where an event starts or a hairpin ends (Q14). **17:** hairpins are not empty and do not overlap on a staff. **18:** a slur's events are two different notes or chords in order on its staff, and slurs do not overlap. **19:** tempo changes are in order, do not overlap, and lie inside the piece. `compile(source)` keeps its signature |
| D14 | MusicXML and MIDI | Articulations in `<articulations>`, `<slur>` and `<fermata>` in `<notations>`; Verovio puts dots, lines, accents and slurs on the correct side of the note by itself, so no side is written. Dynamics, `sfz` and hairpins are `<direction>`s below the staff, which on the piano is between the staves. When the two hands have **different** dynamics at one moment, the right hand's prints above the top staff and the left hand's below the bottom one; the same dynamic in both hands prints once. Tempo words, *rit.*, *accel.* and *a tempo* are above the top staff. **MIDI:** notes keep their places in ticks and the tempo track does the bending: during a `rit` it has one tempo for every thirty-second note, each the exact average of the curve there. Checked with Verovio 6.4.1 on 2026-12-24: every sign draws in the right place and the file passes the MusicXML 4.0 schema. *rit.* prints without a dashed line, because Verovio draws only a stray dash |
| D15 | Errors | New: **E0218** a slur never closed, closed twice, inside another, on one note, or starting or ending on a rest or on the wrong note of a tie. **E0219** a dynamic or `a-tempo` with no note after it in the bar (but a dynamic may stand where a hairpin ends, Q14), one before a note a tie holds (Q12), two dynamics in one place, a `:rh` or `:lh` that is not this line's hand (D5), or one inside a chord or grace braces, or between grace notes and their note. **E0220** `cresc`, `dim`, `rit` or `accel` without braces, not closed on its line, empty, or inside one of its own kind. **E0221** `tempo` in a bar written wrongly. **E0326** staccato, portato or a fermata on a note that is tied on. **E0327** two staves that change the tempo together. **H0203** a tempo word without a number. Wider: **E0120** any mark with a space before it or misspelled, and `!p`; **E0216** a mark on a rest or inside a chord, the same mark twice, two of staccato, tenuto and portato on one note or one tie, a mark before the length; **E0324** an accent, `!sfz` or tenuto on a note held by a tie. `a-tempo` joins the words that cannot name a chord (E0118) or a part (E0323). One error per mistake, no second error after it |
| D16 | Playground | All syntax gains a 0.9 section (F72). **Spotlight** counts seconds with one tempo today; it must follow the tempo changes and holds (F69 to F71, in `crates/zy-wasm`). A printed note stays lit until the next one starts, even when it sounds short |

## 5. Features

| ID | Feature | Fixtures and tests | Depends on |
| --- | --- | --- | --- |
| F65 | Marks on one note except `!fermata` (D1 to D3): syntax, Core IR marks, invariant 15, MusicXML, lengths and loudness; the new check `expected.loudness`; one selftest case | `048a` to `048f`, all `048-E…`, `031c-E0208-mark`, `042-E0208-caret` (changed), selftest `000-harness-broken-loudness` | none |
| F66 | Dynamics (D4, D5): invariant 16, both hands, several parts; the new check `expected.directions`; the listening check for soft notes | `049a` to `049h`, all `049-E…`, `042-E0208-dynamic`, `042-E0208-bang-dynamic`, `042-E0323`, `042-E0118-dynamic`, `043-E0320-dynamic` (changed) | F65 |
| F67 | Hairpins (D6): invariant 17 | `050a` to `050f`, all `050-E…` | F66 |
| F68 | Slurs (D7, D8): invariant 18 | `051a` to `051h`, all `051-E…`, `031d-E0208-slur` (changed) | F67 |
| F69 | Tempo marks and a new tempo inside the piece (D9, D10): invariant 19, the tempo track, the new check `expected.tempo`, Spotlight's seconds; one selftest case | `052a` to `052f`, `052-E…`, `011-E0203-tempo` (changed), a `zy-wasm` test, selftest `000-harness-broken-tempo` | F66 |
| F70 | `rit`, `accel`, `a-tempo` (D11) | `053a` to `053d`, `053-E…`, a `zy-wasm` test | F67, F69 |
| F71 | `!fermata` (D12) | `054a` to `054e`, `054-E0326`, a `zy-wasm` test | F65, F69 |
| F72 | Playground: All syntax for 0.9, browser tests P47 to P53; `tools/verify.py` requires P1 to P5 and P7 to P53 | P7 (changed), P47 to P53 | F65 to F71 |

## 6. Expected results (to be approved)

Every fixture is `melody:` on the default part, 4/4 and ♩ = 120 unless it says otherwise. ⏎ is a new line. `expected.notes` lists what sounds, as before, so a staccato quarter has the length 1/8.

**Three new files**, each needed wherever the score or sound has something for it, and read from the outputs by `tools/oracle.py` on its own:

- `expected.loudness`: `staff bar start pitch loudness`, for every note of a piece in which one is not 80.
- `expected.directions`: `staff bar start mark place`, for dynamics, hairpins, tempo words and metronome marks (`melody 1 0 p below`; `cresc` and `cresc-end`).
- `expected.tempo`: `start seconds`, for the places the table gives, to within 1 thousandth of a second; needed in every piece with a tempo change or a fermata.

`expected.marks` (0.8) gains `staccato`, `tenuto`, `portato`, `accent`, `sfz`, `fermata`, `slur-start` and `slur-end`; where zhiyin leaves the side to the engraver, its place is `-`.

### 048 marks on one note (F65)

| Fixture | Input | Notes (start length pitch), then loudness |
| --- | --- | --- |
| 048a staccato | `melody: C5/4' D' E' F'` | 0 1/8 C5; 1/4 1/8 D5; 1/2 1/8 E5; 3/4 1/8 F5. All 80. Marks: four `staccato` |
| 048b tenuto and portato | `melody: C5/4- D-' E r` | 0 1/4 C5 (88); 1/4 3/16 D5 (80); 1/2 1/4 E5 (80) |
| 048c accent and `!sfz` | `melody: C5/4!accent D E!sfz F` | 1/4 each: C5 (96), D5 (80), E5 (112), F5 (80) |
| 048d a chord and `q` | `melody: [C4 E4 G4]/2' q` | 0 1/4 C4, E4, G4; 1/2 1/2 C4, E4, G4. One dot |
| 048e a tie | `melody: C5/2!accent~ C5/8' r/8 r/4` | 0 9/16 C5 (96). Marks: 0 C5 accent; 1/2 C5 staccato |
| 048f with a trill and a finger | `melody: C5/4!tr'^3 r/4 r/2` | from 0, 1/32 each: D5 C5 D5 C5. Marks: tr, staccato, finger=3 |

| Fixture | Input | Diagnostics |
| --- | --- | --- |
| 048-E0120-spelling | `melody: C4/1!acent` | E0120 1:13 "`!acent` is not a mark of zhiyin", help "did you mean `!accent`?" |
| 048-E0120-space | `melody: C4/1 '` | E0120 1:14 "`'` goes right after its note, with no space", help "`C4/1'`" |
| 048-E0216-rest | `melody: r/1'` | E0216 1:12 "a rest cannot be staccato" |
| 048-E0216-order | `melody: C4/1'-` | E0216 1:14 "dot and line together are written `-'`", help "`C4/1-'`" |
| 048-E0216-tie | `melody: C4/2-~ C4/2'` | E0216 1:20 "this tied note already has `-` on its first note", help "keep one of the two" |
| 048-E0324 | `melody: C4/2~ C4/2!accent` | E0324 1:19 "this note is held by a tie, so it cannot be accented", help "write it on the first note of the tie" |
| 048-E0326 | `melody: C4/2'~ C4/2` | E0326 1:13 "this note is tied on, so it cannot be staccato", help "write `'` on the last note of the tie" |

### 049 dynamics (F66)

| Fixture | Input | Loudness; directions |
| --- | --- | --- |
| 049a `p` then `f` | `melody: p C5/4 D f E F` | 52, 52, 96, 96; `p` at 0 below, `f` at 1/2 below |
| 049b all eight | `melody: ppp C5/8 pp C p C mp C mf C f C ff C fff C` | 30, 40, 52, 66, 80, 96, 112, 127 |
| 049c over a barline and a block | `block 1 {` ⏎ `melody: f C5/1` ⏎ `}` ⏎ `block 2 {` ⏎ `melody: D5/1` ⏎ `}` | 96, 96; one `f` |
| 049d one word, both hands | `part pno piano` ⏎ `pno.rh: p C5/2 D` ⏎ `pno.lh: C3/1` | all 52; `pno.rh` `p` at 0 below |
| 049e different hands | `part pno piano` ⏎ `pno.rh: f C5/2 mp D` ⏎ `pno.lh: p C3/2 D` | rh 96, 66; lh 52, 66. `pno.rh` `f` at 0 above, `pno.lh` `p` at 0 below, `pno.rh` `mp` at 1/2 below |
| 049f two parts | `part vn violin` ⏎ `part vc cello` ⏎ `vn: p C5/1` ⏎ `vc: f C3/1` | vn 52; vc 96 |
| 049g with a grace note and an accent | `melody: pp acciaccatura { D5 } C5/4!accent r/4 r/2` | 0 1/32 D5 (40); 1/32 7/32 C5 (56) |
| 049h the same in both hands | `part pno piano` ⏎ `pno.rh: p C5/1` ⏎ `pno.lh: p C3/1` | all 52; one `p`, `pno.rh` at 0 below |
| 049i one hand | `part pno piano` ⏎ `pno.rh: p:rh C5/2 D` ⏎ `pno.lh: C3/2 f D` | rh 52, 96; lh 80, 96. `pno.rh` `p` at 0 above, `pno.rh` `f` at 1/2 below |

| Fixture | Input | Diagnostics |
| --- | --- | --- |
| 049-E0219-end | `melody: C4/1 p` | E0219 1:14 "`p` has no note after it in this bar", help "a dynamic goes before the note it starts on: `p C4/1`" |
| 049-E0219-two | `melody: p f C4/1` | E0219 1:11 "this note already has a dynamic, `p`" |
| 049-E0219-no-hands | `melody: p:rh C4/1` | E0219 1:9 "`p:rh` is for one hand of a piano, and this line has no hands", help "write `p`" |
| 049-E0219-other-hand | `part pno piano` ⏎ `pno.rh: p:lh C5/1` | E0219 2:9 "`p:lh` is for the left hand, and this is the right hand's line", help "write `p:rh`, or `p:lh` on the `pno.lh` line" |
| 049-E0219-in-chord | `melody: [C4 p E4]/1` | E0219 1:13 "a dynamic goes before the chord", help "`p [C4 E4]/1`" |

### 050 hairpins (F67)

| Fixture | Input | Loudness |
| --- | --- | --- |
| 050a to a word | `melody: p cresc { C5/4 D E F } \| f G5/1` | 52, 63, 74, 85, 96. Directions: `p`, `cresc` at 0, `cresc-end` at 1, `f` at 1 |
| 050b with no word | `melody: cresc { C5/4 D E F } \| G5/1` | 80, 84, 88, 92, 96 |
| 050c the word right after the brace | `melody: f dim { C5/4 D E F } pp \| G5/1` | 96, 82, 68, 54, 40; `pp` prints at 1 |
| 050d a swell over barlines | `melody: p cresc { C5/2 D \| E5/2 F } \| dim { G5/2 F } \| E5/1` | 52, 55, 59, 62, 66, 59, 52 |
| 050e sudden `p` | `melody: cresc { C5/2 D } \| p E5/1` | 80, 88, 52 |
| 050f both hands | `part pno piano` ⏎ `pno.rh: p cresc { C5/2 D } \| f E5/1` ⏎ `pno.lh: C3/4 D E F \| C3/1` | rh 52, 74, 96; lh 52, 63, 74, 85, 96 |
| 050g one hand | `part pno piano` ⏎ `pno.rh: cresc:rh { C5/2 D } \| f E5/1` ⏎ `pno.lh: C3/1 \| D3/1` | rh 80, 88, 96; lh 80, 96. `pno.rh` `cresc` at 0 and `cresc-end` at 1 above, `f` at 1 below |
| 050h a word at the end (Q14) | `melody: f dim { C5/4 D E F } pp` | 96, 82, 68, 54. Directions: `f` and `dim` at 0; `dim-end` and `pp` at 1, all below |

| Fixture | Input | Diagnostics |
| --- | --- | --- |
| 050-E0220-braces | `melody: cresc C5/1` | E0220 1:9 "`cresc` needs braces around its notes", help "such as `cresc { C5/4 D E F }`" |
| 050-E0220-open | `melody: cresc { C5/1` | E0220 1:15 "this `{` is not closed on its line" |
| 050-E0220-inside | `melody: cresc { C5/2 dim { D5 } }` | E0220 1:22 "a hairpin cannot start inside another" |
| 050-E0220-empty | `melody: cresc { } C5/1` | E0220 1:9 "`cresc { }` has no notes in it" |

### 051 slurs (F68)

| Fixture | Input | Notes (start length pitch), then loudness |
| --- | --- | --- |
| 051a a slur | `melody: (C5/4 D E F) \| G5/1` | 0 1/4 C5; 1/4 1/4 D5; 1/2 1/4 E5; 3/4 3/16 F5; 1 1 G5. All 80. Marks: 0 C5 slur-start; 3/4 F5 slur-end |
| 051b two notes | `melody: (E5/4 D) C5/2` | 0 1/4 E5 (80); 1/4 3/16 D5 (72); 1/2 1/2 C5 (80) |
| 051c over a barline | `melody: C5/2 (D \| E5/2) F` | 0 1/2 C5 (80); 1/2 1/2 D5 (80); 1 7/16 E5 (72); 3/2 1/2 F5 (80) |
| 051d over a block | `block 1 {` ⏎ `melody: (C5/2 D` ⏎ `}` ⏎ `block 2 {` ⏎ `melody: E5/2 F)` ⏎ `}` | 0 1/2 C5; 1/2 1/2 D5; 1 1/2 E5; 3/2 7/16 F5 |
| 051e dots under a slur | `melody: (C5/4' D' E') r` | 0 3/16 C5; 1/4 3/16 D5; 1/2 3/16 E5. Marks: three `staccato`, slur-start, slur-end |
| 051f ending on a tie | `melody: (C5/2 D/4 E~ \| E5/4) r/4 r/2` | 0 1/2 C5; 1/2 1/4 D5; 3/4 7/16 E5. slur-end at 1 |
| 051g Clara Schumann, Polonaise Op. 1 No. 1, bars 34 and 35 (music21 corpus): a slur over the barline, an accent, a hairpin inside a slur | `time 3/4` ⏎ `part pno piano` ⏎ `key Eb major {` ⏎ `block 1..2 {` ⏎ `pno.rh: D5/16 E Db G4 B/4.!accent (B=/8 \| B/16) C5 B4 A (G A C5 E cresc { A C6 } B5 A)` ⏎ `pno.lh: [G3 Db4]/8 [E3 E4] [G3 Db4] [E3 E4] [G3 Db4] [E3 E4] \| [A3 C4]/8 [E3 E4] [A3 C4] [E3 E4] [A3 C4] [E3 E4]` ⏎ `}` ⏎ `}` | pno.rh: from 0, 1/16 each: D5 Eb5 Db5 G4 (80); 1/4 3/8 Bb4 (96); 5/8 1/8 B4 (80); bar 2: 3/4 3/64 Bb4 (72); from 13/16, 1/16 each: C5 Bb4 Ab4 G4 Ab4 C5 Eb5 Ab5 (80), C6 (88), Bb5 (96); 23/16 3/64 Ab5 (96). pno.lh: 1/8 each as written, 80, and 96 for the last chord |
| 051h Robert Schumann, *Dichterliebe* No. 2, bars 2 and 3, the piano's right hand (music21 corpus): dots under a slur, an accent, a two-chord slur | `time 2/4` ⏎ `key A major` ⏎ `melody: p [A4 C5]/8 (q' q' q') \| ([F4 A4 D5]/4!accent [E4 A4 C5]/8) r` | 0 1/8 A4, C#5 (52); 3/32 each at 1/8, 1/4, 3/8: A4, C#5 (52); 1/2 1/4 F#4, A4, D5 (68); 3/4 3/32 E4, A4, C#5 (44) |

| Fixture | Input | Diagnostics |
| --- | --- | --- |
| 051-E0218-open | `melody: (C4/2 D4` | E0218 1:9 "this slur is never closed", help "write `)` after its last note" |
| 051-E0218-close | `melody: C4/2 D4)` | E0218 1:16 "there is no slur to close here" |
| 051-E0218-one | `melody: (C4/1)` | E0218 1:9 "a slur needs two notes or more" |
| 051-E0218-inside | `melody: (C4/4 D (E F)` | E0218 1:17 "a slur is already open", help "close it first with `)`" |
| 051-E0218-rest | `melody: (r/2 C4/2)` | E0218 1:9 "a slur starts on a note, not on a rest" |
| 051-E0218-tie | `melody: (C4/4 D/4~) D/2` | E0218 1:19 "a slur ends on the last note of a tie" |

### 052 tempo (F69)

| Fixture | Input | Directions; seconds |
| --- | --- | --- |
| 052a word and number | `tempo 4=112 "Allegretto"` ⏎ `melody: C5/1` | `Allegretto` and `4=112` at 0 above; 0 0.000; 1 2.143 |
| 052b dotted beat | `tempo 4.=60` ⏎ `time 6/8` ⏎ `melody: C5/4. D` | `4.=60`; 0 0.000; 3/8 1.000; 3/4 2.000 |
| 052c a word alone | `tempo "Andante"` ⏎ `melody: C5/1` | `Andante`; 1 2.609. Hint H0203 1:7 "`Andante` has no number, so it plays at 92 quarter notes a minute", help "`tempo 4=92 \"Andante\"`" |
| 052d a new tempo | `melody: C5/2 tempo 60 D \| E5/1` | `4=60` at 1/2 above; 1/2 1.000; 1 3.000; 2 7.000 |
| 052e both hands follow | `part pno piano` ⏎ `pno.rh: C5/1 \| tempo 60 D5/1` ⏎ `pno.lh: C3/2 D \| E3/2 F` | 1/2 1.000; 1 2.000; 3/2 4.000; 2 6.000 |
| 052f a mordent after it | `melody: C5/4 tempo 60 D!mordent r/2` | Notes: 0 1/4 C5; 1/4 1/64 D5; 17/64 1/64 C5; 9/32 7/32 D5. 1/4 0.500; 1/2 1.500 |

| Fixture | Input | Diagnostics |
| --- | --- | --- |
| 052-E0221 | `melody: C4/2 tempo D4/2` | E0221 1:14 "`tempo` needs a number", help "such as `tempo 60` or `tempo 4=60`" |
| 052-E0327 | `part pno piano` ⏎ `pno.rh: C5/2 tempo 60 D` ⏎ `pno.lh: C3/2 tempo 60 D` | E0327 3:14 "`pno.rh` already changes the tempo here", help "the tempo is for everyone, so write it once" |

### 053 rit, accel, a-tempo (F70)

| Fixture | Input | Directions; seconds |
| --- | --- | --- |
| 053a *rit.*, *a tempo* | `melody: C5/4 D E F \| rit { E5/4 D C5 B4 } \| a-tempo C5/1` | `rit` at 1, `a-tempo` at 2, above; 1 2.000; 5/4 2.516; 3/2 3.070; 7/4 3.678; 2 4.368; 3 6.368 |
| 053b *accel.* to a tempo | `melody: accel { C5/4 D E F } \| tempo 180 G5/1` | `accel` at 0, `4=180` at 1; 1/4 0.460; 1/2 0.865; 3/4 1.235; 1 1.579; 2 2.912 |
| 053c *rit.* and nothing after | `melody: rit { C5/2 D } \| E5/1` | 1/2 1.070; 1 2.368; 2 5.368 (the last bar at ♩ = 80) |
| 053d with a hairpin | `melody: rit { dim { C5/4 D E F } } \| p G5/1` | Loudness 80, 73, 66, 59, 52; 1/2 1.070; 1 2.368 |

| Fixture | Input | Diagnostics |
| --- | --- | --- |
| 053-E0220 | `melody: rit C5/1` | E0220 1:9 "`rit` needs braces around its notes", help "such as `rit { C5/4 D E F }`" |
| 053-E0219 | `melody: C5/1 a-tempo` | E0219 1:14 "`a-tempo` has no note after it in this bar", help "it goes before the note it starts on: `a-tempo C5/1`" |

### 054 fermata (F71)

| Fixture | Input | Seconds |
| --- | --- | --- |
| 054a a held note | `melody: C5/2 D!fermata \| E5/1` | 1/2 1.000; 1 3.000; 2 5.000 |
| 054b the left hand plays on, then waits | `part pno piano` ⏎ `pno.rh: C5/1!fermata \| D5/1` ⏎ `pno.lh: C3/4 D E F \| G3/1` | 1/4 0.500; 1/2 1.000; 3/4 1.500; 1 4.000; 2 6.000 |
| 054c on a rest | `melody: C5/2 r!fermata \| D5/1` | 1/2 1.000; 1 3.000; 2 5.000 |
| 054d with a trill | `melody: C5/2!tr!fermata r/2` | Notes: from 0, 1/48 each, 24 notes: D5 C5, twelve times. 1/2 2.000; 1 3.000 |
| 054e in both hands | `part pno piano` ⏎ `pno.rh: C5/1!fermata` ⏎ `pno.lh: C3/1!fermata` | 1 4.000. Two signs, one hold |

| Fixture | Input | Diagnostics |
| --- | --- | --- |
| 054-E0326 | `melody: C4/2!fermata~ C4/2` | E0326 1:13 "this note is tied on, so it cannot have a fermata", help "write `!fermata` on the last note of the tie" |

**Selftests:** `000-harness-broken-loudness` (049a with 52 where `f` gives 96) and `000-harness-broken-tempo` (053a with the seconds of a piece that never slows). `./verify --selftest` must catch both (14 checks).

### Changed expectations (approved by this contract)

Each keeps its folder name.

| What | Before | After |
| --- | --- | --- |
| `011-E0203-tempo` (`tempo` twice in the header) | help "tempo changes arrive in 0.9" | help "to change it later, write it in a bar: `tempo 100 C4/4`" |
| `031c-E0208-mark` (`C4/1 !accent`) | E0208 "marks and slurs arrive in 0.9" | E0120 1:14 "`!accent` goes right after its note, with no space", help "`C4/1!accent`" |
| `031d-E0208-slur` (`(C4/2 D)`) | two E0208 | valid: 0 1/2 C4 (80); 1/2 7/16 D4 (72); a slur |
| `042-E0208-dynamic` (`p C4/1`) | E0208 | valid: 0 1 C4 (52); `p` below |
| `042-E0208-bang-dynamic` (`C4/1 !p`) | E0208 "…; they arrive in 0.9" | E0120 1:14 "dynamics are written without `!`: `p`", help "before the note they start on: `p C4/1`" |
| `042-E0208-caret` (`C4/1^`), and the same help in `crates/zhiyin/tests/evaluation_0_8.rs` | help "an accent will be `!accent` (0.9)" | help "an accent is `!accent`" |
| `042-E0118-dynamic` (`let f = …`) | "`f` is kept for dynamics, which arrive in 0.9" | "`f` is a dynamic, so it cannot name a chord" |
| `042-E0323` (`part mf flute`) | "`mf` is kept for dynamics, which arrive in 0.9" | "`mf` is a dynamic, so it cannot name a part" |
| `043-E0320-dynamic` (`acciaccatura { D4 } p r/1`) | E0208 and E0320 | E0320 1:9 only |
| Browser test **P40** (Q13) | asks for "dynamics" in the message | asks for "dynamic" |
| Browser test **P7** | requires the 0.8 topics | also requires `dynamics`, `hairpin`, `slur`, `articulation`, `tempo-change`, `fermata` |
| `tools/oracle.py` | loudness and tempo not checked | works out lengths and loudness from the printed marks by D2 to D8, and the three new files |
| `tools/verify.py` | required browser tests P1 to P5, P7 to P46; 12 selftest checks; the listening check asks the same loudness of every note | P1 to P5 and P7 to P53; 14 checks; a note softer than `mf` may be as much quieter as its loudness number says |
| `spec/grammar-and-core-ir.md` | expression "arrives in 0.9" | the 0.9 grammar, D1 to D13, invariants 15 to 19, the new codes |

### Playground browser tests

| # | Steps | Expected |
| --- | --- | --- |
| P47 | Open All syntax | A 0.9 section above 0.8 with items `dynamics`, `hairpin`, `slur`, `articulation`, `tempo-change`, `fermata`; each example compiles with no errors |
| P48 | Type the 050a text | One `p`, one `f` and one hairpin under the staff; the MIDI file's loudness is 52, 63, 74, 85, 96 |
| P49 | Type the 051a text | One slur; four notes and a whole note |
| P50 | Type `melody: C5/4' D- E-' F!accent` | A dot, a line, a dot with a line, and an accent |
| P51 | Type the 053a text and play it | *rit.* and *a tempo* above the staff; the sound lasts 6.368 s and its last note starts at 4.368 s |
| P52 | Play 053a with Spotlight on | At 4.2 s the B is lit, at 4.5 s the last C |
| P53 | Type `melody: (C4/2 D4` after a good score | One error E0218 at 1:9; the last good score stays |

### All syntax for 0.9 (F72)

A section `0.9`, summary "Expression: loud and soft, joined and short, faster and slower." with six items: `dynamics` ("Loud and soft": "p is soft and f is loud. A dynamic goes before a note and lasts until the next one, for both hands of a piano.", example `melody: p C5/4 D E F | f G5/1`), `hairpin` ("Growing and fading": "cresc { } gets louder note by note, dim { } softer, up to the dynamic that follows.", example `melody: p cresc { C5/4 D E F } | f G5/2 dim { F5/4 E } | p D5/1`), `slur` ("Slur": "( ) joins notes in one breath. The last one lifts a little early.", example `melody: (E5/4 D) (C5 B4) | (C5/8 D E F G5/2)`), `articulation` ("Short, held, stressed": "' is staccato, - is tenuto, -' is portato and !accent stresses one note. They touch the note.", example `melody: C5/4' D' E- F- | G5/4-' A-' G5/2!accent`), `tempo-change` ("Slower and faster": "rit { } slows down, accel { } speeds up, and a-tempo returns to the main tempo.", example `melody: C5/4 D E F | rit { E5/4 D C5 B4 } | a-tempo C5/1`), `fermata` ("Fermata": "!fermata holds a note about twice as long, and everyone waits.", example `melody: C5/4 E G5/2!fermata | C5/1`).

## 7. Done means

F65 to F72 pass `./verify` with evidence; the evaluator's findings are fixed or accepted by Marshall; `VERIFY.md` is written; Marshall completes it at Gate B; the version is set to 0.9.0 in the same commit as their approval, the playground builds to `/v0.9/`, and the tag `v0.9.0` is made when Marshall asks.
