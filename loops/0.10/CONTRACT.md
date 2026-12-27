# Version 0.10 contract: performance and guitar

**Status:** approved by Marshall at Gate A on 2026-12-25 ("approve all recommendations, start with the guitar"), with the recommendations of `QUESTIONS.md` Q1 and Q3 to Q9 as drafted. Q2: no `perform plain`; the rules are on for every piece.

**Revision 1** (Marshall, 2026-12-25: "double the gap"): the gap of D6 is a quarter of the note, at most 1/8 of a second, instead of an eighth and 1/16. The lengths in the tables 058 to 060 follow from it.

**Revision 2** (Marshall, 2026-12-25, after the evaluation: "approve other suggestions", Q14, Q16, Q17 and Q18):

- **D3:** a hairpin's end and its dynamic stand at least 1/8 of a whole note before the barline (Q19: "approve Q19"; Q14 had 3/64), but always inside the hairpin. **057c** moves from 29/32 to 7/8. **057d**, `melody: p cresc { C5/2 D/4 E/8 F/16 G/32 F } fff | ppp G5/1`: 52, 89, 108, 117, 122, 124, 30; `cresc-end` and `fff` at 7/8.
- **D6:** when grace notes take part of a note's time, the gap is a quarter of what they leave.
- **D10:** a `rit` or `accel` that ends exactly where the last two bars begin is the writer's own ending too. **062e**, `melody: C4/1 | C | C | C | C | rit { C } | C | C`: 5 10.000; 6 12.368; 7 15.368; 8 18.368. **062f**, `melody: C4/1 | C | C | C | rit { C } | C | C | C`, slows again: 4 8.000; 5 10.368; 6 13.368; 7 16.774; 8 20.774.
- **D10:** a MIDI file cannot be slower than about 4 quarter notes a minute, so at `tempo 4` and `tempo 5` the final ritard cannot reach three quarters.

**Revision 3** (Marshall, 2026-12-25, at Gate B: "approve `final-rit`, add it to 0.10"): **D16** and **F82**. A header line, `final-rit off`, keeps the tempo of the performance to the end of the piece; `final-rit on` is the default (D10) (replaced by Revision 4: `final-rit off` is the default, and `final-rit on` asks for the final ritard). The other rules, and the writer's own `rit`, `tempo` and fermatas, are the same with both, and nothing is printed. This is the one exception to D5. The Core IR gains `Piece.final_rit`, a bool, left out of the JSON when true (Revision 4: when false, the default). New error E0121. All syntax gains a third item for 0.10, `final-rit`, and `tools/verify.py` requires P1 to P5 and P7 to P60.

| Fixture | Input | Seconds in the performance, or diagnostics |
| --- | --- | --- |
| 064a | `final-rit off` ⏎ 062a | 6 12.000; 7 14.000; 8 16.000 |
| 064b | `final-rit on` ⏎ 062a | as 062a: 6 12.000; 7 14.270; 8 16.937 |
| 064c | `final-rit off` ⏎ 062c | as 062c: 6 12.000; 7 14.368; 8 17.368 |
| 064d duration contrast stays (D9), now in the last two bars too | `final-rit off` ⏎ `melody: C5/1 \| C \| C \| C \| C \| C \| C/4 D/8 E F/2 \| G/1` | 6 12.000; 25/4 12.504; 51/8 12.743; 13/2 12.982; 7 14.000; 8 16.000 |
| 064-E0121 | `final-rit slow` | E0121 1:11 "`final-rit` is `on` or `off`", help "`final-rit off` keeps the tempo to the end" |
| 064-E0121-more | `final-rit off now` | the same at 1:15 |
| 064-E0121-nothing | `final-rit` | the same at 1:1 |
| 064-E0203-final-rit | `final-rit off` ⏎ `final-rit on` | E0203 2:1 "`final-rit` is already set" |
| 064-E0201-final-rit | the line after the music | E0201 2:1, as for every header line |
| 064-E0118-final-rit | `let final-rit = [C4 E4]` | E0118 1:5 |

| # | Steps | Expected |
| --- | --- | --- |
| P59 | Open All syntax | The 0.10 section also has `final-rit`; its example compiles with no errors |
| P60 | Type the 064a text and play it | The last note starts at 14.000 s, in what Play sounds, and Spotlight lights bar 8 at 14.1 s |

**Revision 4** (Marshall, 2026-12-26: "final-rit should be off by default"): the final ritard (D10) is only for a piece with `final-rit on`; `final-rit off` is the default. This replaces the default of Revision 3 and D5's "always on" for this one rule.

- **Fixtures:** `062a` to `062f`, `063a` and the selftest `000-harness-broken-ritard` start with the line `final-rit on` and keep their results. `064b` is now `064b-off-is-the-default`: 062a's melody without the line, 6 12.000; 7 14.000; 8 16.000. `064a`, `064c` and `064d` keep their text and results.
- **E0121** has the help "`final-rit on` slows down at the end of the piece".
- **The Core IR:** `Piece.final_rit` is false by default, and left out of the JSON when false.
- **P57 and P58** use 062a with its new first line; **P60** uses 064b.
- **All syntax:** the summary is "Every piece is now played with small gaps and a softer left hand, and can end more slowly. And there is a guitar.", and the example of `final-rit` has `final-rit on`.

**Revision 5** (Marshall, 2026-12-26: "remove the 8-bar limit"): with `final-rit on`, a piece of **two bars or more** slows down at its end (D10 had 8). One bar has no bar before the last, so it keeps its tempo. A `tempo` at the very start of a piece is its tempo and not the writer's own ending.

| Fixture | Input, after `final-rit on` | Seconds in the performance |
| --- | --- | --- |
| 062b seven bars (changed) | `melody: C4/1 \| C \| C \| C \| C \| C \| C` | 5 10.000; 6 12.270; 7 14.937 |
| 062g two bars | `melody: C4/1 \| C` | 1 2.270; 2 4.937 |
| 062h one bar | `melody: C4/1` | 1 2.000 |
| 062i a tempo at the start | `tempo 4=120 "Allegro"` ⏎ `melody: C4/1 \| C` | as 062g |

**Process:** the same loop as 0.1 to 0.9: a contract approved by Marshall (Gate A), one feature per session checked by `./verify`, an independent evaluation, then `VERIFY.md` and Gate B. Scope: version 0.10 of the implementation plan ("Performance and guitar"; white paper, "The performance model"). **Gate A approves F73 to F81 in full, the Core IR changes (D13), the second sound file (D4), and the changes to approved tests and tools listed in section 6.**

## 1. Goal

A piece sounds played, not typed. Plain notes get a small gap, high notes are a little louder, the pianist's left hand stays under the melody, long notes are a little longer than short ones, and a whole piece slows down as it ends. None of it changes the score. And there is a guitar: `part gt guitar`.

## 2. In scope

- **Guitar** (D1, D2): name, sound, clef.
- **"Grow to `ff`, then suddenly `p`"** (D3): `cresc { … } ff | p`.
- **The performance** (D4, D5): on for every piece, and kept apart from the written sound.
- **Five rules** (D6 to D10): the gap between plain notes, and the plan's four: high loud, the left hand under the melody, duration contrast, final ritard.
- **Core IR** (D13), **errors** (D14), **playground and Spotlight** (D15).

## 3. Out of scope (later versions)

Turning the rules off or changing their strength in the text (`perform` settings and presets, 1.6); phrase arch, punctuation, melodic charge, *rubato* and swing; a melody that starts earlier than its accompaniment (Q5); finding the melody inside a chord or in the left hand; balance between different instruments; guitar fingering, string numbers, plucking fingers, open strings, tablature, strumming, bends, a second voice, strings that ring on, and steel-string, electric or bass guitar; two dynamics in one place without a barline between them; the release dry run (Q9). No tutorial lessons (every lesson waits until V1 is ready).

## 4. Decisions (approved at Gate A)

| # | Decision | Proposal |
| --- | --- | --- |
| D1 | What a guitar's `E4` means (Q1) | The note you **hear**, as for every other instrument. `E4` is the open top string; the low open string is `E2`. The clef with the 8 puts it where guitarists read it, in the top space |
| D2 | The guitar | `part gt guitar`: one staff, printed as "Guitar", the nylon-string guitar (General MIDI program 25), a treble clef with a small 8 below. Chords, named chords, ties, grace notes, ornaments and the 0.9 marks work as on any one-staff part. A finger number is E0325, as on the violin. There is no check of what one hand can reach |
| D3 | `cresc { … } ff \| p` | A hairpin may have two dynamics after it if a barline (or the end of a block) stands between them: it arrives at the first, and the second starts suddenly on the next note. The same for `dim`, and for `cresc:rh`. The first must lie in the hairpin's direction. Without the barline, two dynamics in one place stay an error. In print the hairpin and its `ff` end a little before the barline: by three quarters of the last note's length, at least an eighth (Revision 2) and at most a dotted eighth. At the barline itself Verovio prints the two on top of each other |
| D4 | Two sound files | The **written** sound is today's `score.mid`, unchanged: every approved note, length and loudness stays as it is. The **performance** is a second MIDI file made from it by the rules. The playground's Play, `zy play` and `zy piece.zy` use the performance. The harness command `zy build <input> --out <dir>` keeps writing `score.mid` and adds `performance.mid`. For other music software, `zy piece.zy --written` writes the written sound as `piece.mid` instead of the performance. `compile(source)` keeps its signature; its `Output` gains `performance` beside `midi` |
| D5 | Always on (Q2) | Every piece is played with the rules, and the language has no word to turn them off: a `.zy` file describes the music, and a machine-like reading is a wish of tools, not of the piece. The writer still decides wherever a rule steps aside: tenuto and slurs (D6), different dynamics for the hands (D8), a written tempo or fermata (D9, D10) |
| D6 | Rule 1: the gap (Q3) | A plain note stops early by a **quarter** of its last written length, at most 1/8 of a second: as much as the end of a slur (0.9). Slurred notes stay joined, tenuto keeps its full length, staccato, portato and the end of a slur keep their own (0.9), and a note under a fermata has no gap. An accented note has the gap. On a tie only the end is shortened. An ornament fills the shortened note. Grace notes have no gap |
| D7 | Rule 2: high loud (Q4) | One step of MIDI loudness for every two semitones above C4, and one less for every two below, rounded toward C4: C5 +6, G5 +9, C3 -6. That is about 1 decibel an octave on our piano, a third of the published 3 |
| D8 | Rule 3: the left hand under the melody (Q5) | On a piano the left hand plays 8 steps softer, half a dynamic word, in every bar in which the right hand sounds. Where the two hands have different dynamics or hairpins (`p:lh`, or `f` in one and `p` in the other), the writer has set the balance and the rule steps aside. Other instruments are left alone |
| D9 | Rule 4: duration contrast (Q6) | Inside a bar, long notes get a little longer and short ones a little shorter; the bar keeps its length. All staves are read together: the bar is cut wherever a note starts, on any staff, and at its two ends. A piece of the bar that lasts 30, 200, 400 or 600 thousandths of a second changes by 0, -16.5, -10.5 or 0, with straight lines between and no change outside; then all the pieces are stretched evenly so that the bar lasts as long as before. The tempo track does the bending, so the hands stay together and no note moves in the bar. Even notes do not change. A bar with a `rit`, an `accel`, a fermata or a tempo that changes after the bar's start is left alone |
| D10 | Rule 5: final ritard (Q7) | A piece of **8 bars or more** slows over its next-to-last bar to three quarters of the tempo, along the curve of `rit` (*q* = 3), and the last bar stays there. If the last two bars hold any written `tempo`, `rit`, `accel`, `a-tempo` or fermata, or the piece is still inside a `rit`, the writer has decided the ending and the rule does nothing. In those two bars there is no duration contrast. It prints nothing |
| D11 | Order and limits | Loudness is the written one (dynamics, hairpins, marks, slurs), then D7, then D8. The rules never take a note below 30 or above 127; a note already softer than 30 keeps its loudness. "At most 1/8 of a second", and the speed of ornaments and grace notes, are measured at the written tempo. Grace and ornament notes each follow D7 with their own pitch, and D8 |
| D12 | The score | Nothing the rules do appears in the MusicXML, and the Core IR holds only what is written. Every existing score snapshot staying as it is shows this |
| D13 | The Core IR (needs approval) | `Clef` gains `TrebleOctaveDown`. `Hairpin` gains `arrives: Option<Level>`, used only when another dynamic starts where the hairpin ends (D3). Both are left out of the JSON when not used, so no snapshot changes. **Invariant 17** also says: `arrives` lies in the hairpin's direction and stands only where the staff has a dynamic at the hairpin's end. Invariant 16, one dynamic at a time, stays |
| D14 | Errors | No new codes. Wider: **E0219** a hairpin with two dynamics that cannot arrive at the first. **E0305** names the guitar in its help, and **E0323** suggests `gt` for one |
| D15 | Playground | Play sounds the performance and Spotlight follows its tempo. All syntax gains a 0.10 section |

**Where the rules come from.** D7, D9 and D10 follow the KTH rules ([Director Musices](https://www.diva-portal.org/smash/get/diva2:1246181/FULLTEXT01.pdf) lists them). The numbers of D9 are from Friberg's [formal description](https://www.researchgate.net/publication/239060393_Generative_Rules_for_Music_Performance_A_Formal_Description_of_a_Rule_System), read in an extract and not yet in the paper itself; F78 checks them against it first. D8 is our simple form of what pianists do: they play the melody louder ([Goebl 2001](https://iwk.mdw.ac.at/goebl/papers/Goebl_JASA2001_melodyLead.pdf)). The sizes in D6, D7, D8 and D10 are our own choices, to be judged by ear.

**Known limits.** In the Invention the left hand has the tune too, and D8 still keeps it under. A piece with a pickup counts it as a bar. As in 0.9, when both hands play one key at once, the first to let go ends it.

## 5. Features

| ID | Feature | Fixtures and tests | Depends on |
| --- | --- | --- | --- |
| F73 | Guitar (D1, D2): the third clef, MusicXML, sound, messages | `056a` to `056c`, all `056-E…`, `011-E0305`, `031e-E0305-piano` (changed) | none |
| F74 | Two dynamics after a hairpin (D3): invariant 17 | `057a` to `057c`, all `057-E…` | none |
| F75 | The performance file and the gap (D4 to D6, D11, D12), `--written`; the oracle works out the performance of every fixture; one selftest case | `058a` to `058d`, a `zy-cli` test, selftest `000-harness-broken-performance` | none |
| F76 | High loud (D7) | `059a` to `059c` | F75 |
| F77 | The left hand under the melody (D8) | `060a` to `060d` | F76 |
| F78 | Duration contrast (D9), Spotlight's seconds | `061a` to `061d`, a `zy-wasm` test | F75 |
| F79 | Final ritard (D10); one selftest case | `062a` to `062d`, a `zy-wasm` test, selftest `000-harness-broken-ritard` | F78 |
| F80 | All rules together on real music | `063a` | F73, F77, F79 |
| F81 | Playground: All syntax for 0.10, browser tests P54 to P58; `tools/verify.py` requires them | P54 to P58 | F73 to F80 |

## 6. Expected results (to be approved)

Every fixture is `melody:` on the default part, 4/4 and ♩ = 120 unless it says otherwise. ⏎ is a new line.

**Two new files**, read from `performance.mid`:

- `expected.performance`: `staff bar start length pitch loudness`, every note.
- `expected.performance-tempo`: `start seconds`, for the places the table gives, to within 1 thousandth of a second.

Besides these, for **every** fixture that makes sound, old or new, `tools/oracle.py` works out the performance from the printed score by D6 to D11 on its own and compares it with `performance.mid`. Each of F75 to F79 adds its rule there. The fixtures of F75 to F77 use only pitches and lengths that later rules leave alone, so no expectation changes from one feature to the next.

### 056 guitar (F73)

| Fixture | Input | Written notes (start length pitch) |
| --- | --- | --- |
| 056a "Greensleeves", as on the homepage | `time 6/8` ⏎ `tempo 90` ⏎ `key E minor` ⏎ `part gt guitar` ⏎ `gt: r/2 r/8 E4/8 \| G/4 A/8 B/8. C5/16 B4/8 \| A/4 F/8 D/8. E/16 F/8 \| G/4 E/8 E/8. D#/16 E/8 \| F/4. B3/4 E4/8 \| G/4 A/8 B/8. C5/16 B4/8 \| A/4 F/8 D/8. E/16 F/8 \| G/8. F/16 E/8 D#/8. C#/16 D#/8 \| E/4. E` | bar 1: 5/8 1/8 E4; bar 2: 3/4 1/4 G4; 1 1/8 A4; 9/8 3/16 B4; 21/16 1/16 C5; 11/8 1/8 B4; bar 3: 3/2 1/4 A4; 7/4 1/8 F#4; 15/8 3/16 D4; 33/16 1/16 E4; 17/8 1/8 F#4; bar 4: 9/4 1/4 G4; 5/2 1/8 E4; 21/8 3/16 E4; 45/16 1/16 D#4; 23/8 1/8 E4; bar 5: 3 3/8 F#4; 27/8 1/4 B3; 29/8 1/8 E4; bar 6: 15/4 1/4 G4; 4 1/8 A4; 33/8 3/16 B4; 69/16 1/16 C5; 35/8 1/8 B4; bar 7: 9/2 1/4 A4; 19/4 1/8 F#4; 39/8 3/16 D4; 81/16 1/16 E4; 41/8 1/8 F#4; bar 8: 21/4 3/16 G4; 87/16 1/16 F#4; 11/2 1/8 E4; 45/8 3/16 D#4; 93/16 1/16 C#4; 47/8 1/8 D#4; bar 9: 6 3/8 E4; 51/8 3/8 E4 |
| 056b chords, a tie, a named chord, a dynamic, a slur, a dot | `part gt guitar` ⏎ `gt: [E2 B2 E3 G3 B3 E4]/2~ [E2 B2 E3 G3 B3 E4]/4 [A3 m]/4 \| p (A3/4 C4 E4) A3'` | 0 3/4 E2, B2, E3, G3, B3, E4 (80); 3/4 1/4 A3, C4, E4 (80); 1 1/4 A3 (52); 5/4 1/4 C4 (52); 3/2 3/16 E4 (52); 7/4 1/8 A3 (52) |
| 056c beside a violin | `part vn violin` ⏎ `part gt guitar` ⏎ `vn: E5/1` ⏎ `gt: E4/1` | vn: 0 1 E5; gt: 0 1 E4. The two stand in the same place on their staves |

The snapshot of the score shows sign G, line 2 and `<clef-octave-change>-1</clef-octave-change>` for the guitar only, and MIDI program 25.

| Fixture | Input | Diagnostics |
| --- | --- | --- |
| 056-E0325 | `part gt guitar` ⏎ `gt: E4/1^1` | E0325 2:9 "fingering for the guitar comes after 1.0", help "`^` works for the piano" |

### 057 two dynamics after a hairpin (F74)

| Fixture | Input | Loudness; directions |
| --- | --- | --- |
| 057a | `melody: p cresc { C5/4 D E F } ff \| p G5/1` | 52, 67, 82, 97, 52. `p` and `cresc` at 0; `cresc-end` and `ff` at 13/16; `p` at 1; all below |
| 057b | `melody: f dim { C5/4 D E F } pp \| f G5/1` | 96, 82, 68, 54, 96. `f` and `dim` at 0; `dim-end` and `pp` at 13/16; `f` at 1; all below |
| 057c over a block, after an eighth | `block 1 {` ⏎ `melody: cresc { C5/2 D/4 E/8 F } ff` ⏎ `}` ⏎ `block 2 {` ⏎ `melody: p G5/1` ⏎ `}` | 80, 96, 104, 108, 52. `cresc` at 0; `cresc-end` and `ff` at 7/8 (Revision 2; before 29/32); `p` at 1; all below |

| Fixture | Input | Diagnostics |
| --- | --- | --- |
| 057-E0219-two | `melody: cresc { C5/2 D/4 } ff p E5/4` | E0219 1:31 "this note already has a dynamic, `ff`" |
| 057-E0219-way | `melody: cresc { C5/1 } p \| ff D5/1` | E0219 1:24 "a `cresc` that starts at `mf` cannot arrive at `p`", help "leave out one of the two dynamics" |

### 058 the performance and the gap (F75)

| Fixture | Input | Performance (start length pitch), then loudness |
| --- | --- | --- |
| 058a plain notes | `melody: C4/4 C C C \| C/8 C C C C C C C \| C/1` | from 0, 3/16 each at every quarter; from 1, 3/32 each at every eighth; 2 15/16 (the limit). All C4, 80 |
| 058b beside the marks | `melody: C4/4- C C' C \| (C C C) C` | 0 1/4 (88); 1/4 3/16; 1/2 1/8; 3/4 3/16; 1 1/4; 5/4 1/4; 3/2 3/16; 7/4 3/16. All C4, 80 but the first |
| 058c a tie, slowly | `tempo 60` ⏎ `melody: C4/2~ C/4 C` | 0 23/32 C4; 3/4 7/32 C4. All 80 |
| 058d a trill | `melody: B3/2!tr r` | from 0, 7/160 each, ten notes: C4 B3, five times. All 80 |

The `zy-cli` test: `zy piece.zy` on 058a writes notes of 3/16 in `piece.mid`, and with `--written` notes of 1/4.

### 059 high loud (F76)

| Fixture | Input | Performance |
| --- | --- | --- |
| 059a | `melody: C4/4 C5 C6 C3` | 3/16 each: 80, 86, 92, 74 |
| 059b the limits | `melody: pp C4/2 C2 \| fff C4 C6` | 7/16 each: 40, 30, 127, 127 |
| 059c with an accent, and an odd number of semitones | `melody: C5/2!accent B4` | 7/16 each: 102, 85 |

### 060 the left hand (F77)

| Fixture | Input | Performance |
| --- | --- | --- |
| 060a, and alone in bar 2 | `part pno piano` ⏎ `pno.rh: C5/2 C \| r/1` ⏎ `pno.lh: C3/1 \| C/1` | rh 0 7/16 and 1/2 7/16 C5 (86); lh 0 15/16 C3 (66); 1 15/16 C3 (74) |
| 060b the writer's own balance | `part pno piano` ⏎ `pno.rh: f:rh C5/1` ⏎ `pno.lh: C3/1` | 15/16 each: rh 102; lh 74 |
| 060c one dynamic for both | `part pno piano` ⏎ `pno.rh: p C5/1` ⏎ `pno.lh: C3/1` | 15/16 each: rh 58; lh 38 |
| 060d two instruments | `part vn violin` ⏎ `part vc cello` ⏎ `vn: C5/1` ⏎ `vc: C3/1` | 15/16 each: vn 86; vc 74 |

### 061 duration contrast (F78)

| Fixture | Input | Seconds in the performance |
| --- | --- | --- |
| 061a the Minuet in G, bar 1 | `time 3/4` ⏎ `tempo 112` ⏎ `melody: D5/4 G4/8 A B C5` | 1/4 0.553; 3/8 0.817; 1/2 1.080; 5/8 1.344; 3/4 1.607 (written: 0.536, 0.804, 1.071, 1.339, 1.607) |
| 061b short notes first | `melody: C4/8 C C/4 C C` | 1/8 0.241; 1/4 0.481; 1/2 0.987; 3/4 1.494; 1 2.000 |
| 061c a new tempo in the bar | `melody: C5/4 D/8 E tempo 60 F/2` | as written: 1/4 0.500; 3/8 0.750; 1/2 1.000; 1 3.000 |
| 061d even sixteenths over long notes | `part pno piano` ⏎ `pno.rh: C5/16 D E F G F E D C D E F G F E D` ⏎ `pno.lh: C3/2 G3/4 C3` | as written: 1/2 1.000; 3/4 1.500; 1 2.000 |

### 062 final ritard (F79)

| Fixture | Input | Seconds in the performance |
| --- | --- | --- |
| 062a eight bars | `melody: C4/1 \| C \| C \| C \| C \| C \| C \| C` | 6 12.000; 13/2 13.056; 7 14.270; 8 16.937 |
| 062b seven bars | `melody: C4/1 \| C \| C \| C \| C \| C \| C` | 5 10.000; 6 12.000; 7 14.000 |
| 062c the writer's own `rit` | `melody: C4/1 \| C \| C \| C \| C \| C \| rit { C/2 C } \| C/1` | 6 12.000; 7 14.368; 8 17.368 |
| 062d a fermata at the end | `melody: C4/1 \| C \| C \| C \| C \| C \| C \| C!fermata` | 6 12.000; 7 14.000; 8 18.000 |

### 063 together (F80)

**063a**, the Minuet in G (Petzold, long given to Bach), bars 1 to 16:

```
time 3/4
tempo 112
key G major
part pno piano
block 1..8 {
  pno.rh: D5/4 G4/8 A B C5 | D5/4 G4 G4 | E5/4 C5/8 D E F | G5/4 G4 G4 | C5/4 D/8 C B4 A | B4/4 C5/8 B4 A G | F4/4 G/8 A B G | A4/2.
  pno.lh: [G3 B3 D4]/2 A3/4 | B3/2. | C4/2. | B3/2. | A3/2. | G3/2. | D4/4 B3 G3 | D4/4 D3/8 C4 B3 A3
}
block 9..16 {
  pno.rh: D5/4 G4/8 A B C5 | D5/4 G4 G4 | E5/4 C5/8 D E F | G5/4 G4 G4 | C5/4 D/8 C B4 A | B4/4 C5/8 B4 A G | A4/4 B/8 A G F | G4/2.
  pno.lh: B3/2 A3/4 | G3/4 B3 G3 | C4/2. | B3/4 C4/8 B3 A3 G3 | A3/2 F3/4 | G3/2 B3/4 | C4/4 D4 D3 | G3/2 G2/4
}
```

Seconds in the performance: 3/4 1.607; 21/2 22.500; 45/4 24.324; 12 26.467 (written: 25.714 at the end). `expected.notes` is the text above, note by note, and Marshall checks its score at Gate B. The performed notes are checked by the oracle's own calculation, and by ear.

**Selftests:** `000-harness-broken-performance` (058a with a full-length note) and `000-harness-broken-ritard` (062a with the seconds of a piece that never slows). `./verify --selftest` must catch both (16 checks).

### Changed expectations (approved by this contract)

| What | Before | After |
| --- | --- | --- |
| `011-E0305`, `031e-E0305-piano`, their fixtures and snapshots | help "use violin, flute, cello or piano" | help "use violin, flute, cello, guitar or piano" |
| `tools/oracle.py` | reads the written sound | also reads the clef's octave, works out the performance of every fixture, and reads the two new files. Its checks of `score.mid` stay |
| `tools/verify.py` | browser tests P1 to P5 and P7 to P53; 14 selftest checks; the listening check plays `score.mid` | P1 to P5 and P7 to P58; 16 checks; the listening check plays the performance and expects its lengths and loudness |
| Browser tests that press Play or follow Spotlight and check a time, a length or a loudness of the **written** sound | the text as it is | the same text and the same numbers, read from the written sound, which the page gives to tests beside the performance. F75 lists each test in its commit; if one cannot be kept this way, that is a question for Marshall |
| `spec/grammar-and-core-ir.md`, `spec/cli.md` | one MIDI file; four instruments | D1 to D14 |

All other fixtures and every existing sound snapshot stay as they are.

### Playground browser tests

| # | Steps | Expected |
| --- | --- | --- |
| P54 | Open All syntax | A 0.10 section above 0.9 with items `guitar`, `sudden`; each example compiles with no errors |
| P55 | Type the 056a text | A treble clef with an 8 below, "Guitar" before the staff; Play sounds |
| P56 | Type the 057a text | One hairpin, `ff` before the barline and `p` after it, not touching |
| P57 | Type the 062a text and play it | The last note starts at 14.270 s; in the written sound, at 14.000 s |
| P58 | Play 062a with Spotlight on | At 14.1 s the note of bar 7 is lit, at 14.4 s the note of bar 8 |

### All syntax for 0.10 (F81)

A section `0.10`, summary "Every piece is now played with small gaps, a softer left hand and a gentler ending. And there is a guitar." with two items: `guitar` ("Guitar": "A nylon-string guitar. Write the note you hear; the 8 under the clef puts it where guitarists read it.", example `part gt guitar` ⏎ `gt: [E2 B2 E3 G3 B3 E4]/2 G4/4 A | B4/1`), `sudden` ("Suddenly soft": "A hairpin can arrive at one dynamic and the next bar can start with another.", example `melody: p cresc { C5/4 D E F } ff | p G5/1`).

## 7. Done means

F73 to F81 pass `./verify` with evidence; the evaluator's findings are fixed or accepted by Marshall; `VERIFY.md` is written; Marshall listens to the Minuet, as written and as performed (two sound files made for Gate B), and finds the playback musical (the plan's exit test); they complete `VERIFY.md` at Gate B; the version is set to 0.10.0 in the same commit as their approval, the playground builds to `/v0.10/`, and the tag `v0.10.0` is made when Marshall asks.
