# Version 0.7 contract: grace notes

**Status:** approved by Marshall at Gate A on 2026-12-23 ("approved the updated v0.7 version contract"), with his answers to `QUESTIONS.md` Q1 to Q8: grace notes are `acciaccatura { }` and `appoggiatura { }`; an acciaccatura sounds 1/16 of a second; the 0.6 leftovers are in; the Core IR change and the tool changes are approved; no tutorial lessons before V1; Q2 as drafted (`ornaments baroque`, on the beat, is the default).

**Process:** the same loop as 0.1 to 0.6: a contract approved by Marshall (Gate A), one feature per session checked by `./verify`, an independent evaluation, then `VERIFY.md` and Gate B. Scope: iteration 12 of the implementation plan (version 0.7; white paper section 7, "Grace notes", and the grace row of section 8's `ornaments` table), the eight dynamic words reserved (plan, "Fingering, dynamics and marks", decided 2026-12-22), plus the minor findings left over from the 0.6 evaluation (Marshall's Gate B answer). **Gate A approves F53 to F58 in full, the Core IR change (D7), and the changes to approved tests and tools listed in section 6.**

## 1. Goal

A person writes the small notes that decorate a melody. `acciaccatura { D4 } C4/4` is a short grace note (an acciaccatura), printed small and slashed, played as quickly as possible; `appoggiatura { D5 } C5/4` is a long grace (an appoggiatura), printed small without a slash, which takes half of the note it leans on, or exactly the length written for it (`appoggiatura { F5/16 }`, as Mozart writes it). Grace notes add nothing to the bar's length. Where a short grace's time comes from is one header line, `ornaments baroque` (on the beat, the default) or `ornaments modern` (before the beat).

The score and sound of everything written before 0.7 are unchanged: every existing snapshot and fixture stays as it is, except the ones section 6 lists.

## 2. In scope

- **Grace notes** (D1 to D5): `acciaccatura { … }` (short) and `appoggiatura { … }` (long) before a note, a chord, `q` or a `let` name in a bar; their pitches, written lengths, running octave and accidentals.
- **The Core IR** (D7): a grace event, `Position.order` below zero, the piece's `ornaments` style, invariant 12.
- **Score** (D8): MusicXML `<grace>`, slashed or not, beamed in groups.
- **Sound** (D6, D9): when each grace sounds and what it takes from its neighbour; `ornaments baroque|modern`.
- **Reserved words** (D12): `ppp pp p mp mf f ff fff` cannot name a chord or a part; a dynamic, `!p`, a fingering or `C5^` in a bar says which version it arrives in.
- **New errors** (D10, D12): `E0119`, `E0212`, `E0213`, `E0214`, `E0215`, `E0320`, `E0321`, `E0322`, `E0323`.
- **The 0.6 leftovers** (D11): E06, E08 second half, E09, E10 and E12 of `loops/0.6/EVALUATION.md`.
- The playground's "What's new" gains the 0.7 syntax, with browser tests P35 to P40.

## 3. Out of scope (later versions)

Ornament signs (`!tr`, `!mordent`, `!prall`, `!turn`: 0.8, which keeps its "arrives in 0.8" message); grace chords (`acciaccatura { [C4 E4] }`); grace notes after a note (a "Nachschlag") or at the end of a bar; ties to, from or across grace notes; slurs from a grace to its note (0.9, with slurs); dotted short grace notes; printing a short grace without its slash, as many 19th-century editions do (Q7); fingering (0.8); dynamics (0.9); MusicXML's `steal-time-previous`, `steal-time-following` and `make-time` attributes (the timing is in the MIDI file; Zhiyin's own reading is D6); tutorial lessons (Marshall, 2026-12-23: every lesson waits until V1 is ready).

## 4. Decisions needed at Gate A

| # | Decision | Proposal |
| --- | --- | --- |
| D1 | Writing a grace (Marshall, 2026-12-23: the musicians' terms) | Inside a bar, `acciaccatura { D4 }` or `acciaccatura { C5 B4 }` (a short grace note, or a quick group of them) and `appoggiatura { D5 }` (a long grace note), followed in the same bar by the note it belongs to: a note, a chord, a named chord, `q` or a `let` name. Both are contextual words, special only before `{`, and the braces open and close on the same line. `grace` alone is not a word of the language: it is E0212 with help naming the two. A word one or two letters away from either (`acciacatura`, `appogiatura`) is E0212 "did you mean …", because the two are easy to misspell |
| D2 | What goes in the braces | Pitches only, one or more for a short grace, exactly one for a long grace. A short grace may give a length to each pitch, `/8`, `/16` or `/32` (no dots); otherwise one grace is written as an eighth and a group as sixteenths (the usual printing). A long grace may give its length, any length shorter than the note it leans on (`appoggiatura { F5/16 } E5/8.`, Mozart, K. 458, bar 3): it is printed and played as written. Without a length it is printed as the length it sounds by D6, so before a quarter it is an eighth, before a dotted quarter a quarter (Q8) |
| D3 | Running octave and length | Grace pitches take part in the running octave like notes (R13): `E5/4 acciaccatura { D } C` is D5 then C5, and the octave carries on from the last grace pitch. Lengths never carry into or out of the braces: the main note's length carries from the note before the grace (`E5/4 acciaccatura { D/16 } C` gives C a quarter) |
| D4 | Accidentals | A grace pitch is a written pitch: plain letters take the key; its written sign lasts to the barline and changes later plain letters in the bar (A2); earlier signs in the bar apply to it. The score prints signs by the same rules, in written order |
| D5 | Where a grace may be | Before a note, chord, `q` or `let` name in the same bar of the same staff line. A grace at the end of a bar or line, before a rest or before another grace's braces is **E0320**. A tie into the main note (`C4/2~ acciaccatura { D4 } C4/2`) is **E0321**: a tie cannot pass over grace notes. Graces themselves cannot be tied (`~` inside the braces is E0213) |
| D6 | Sound (needs approval of the numbers, Q3) | **Acciaccaturas, `ornaments baroque` (on the beat):** each sounds 1/16 of a second at the piece's tempo (Marshall, Q3: as musicians expect, a crushed note is as quick at a slow tempo as at a fast one), one after another from the main note's start; the main note starts after them and is that much shorter. If the group would take more than half of the main note's first written piece, each grace sounds (half of that piece) ÷ (number of graces). **Acciaccaturas, `ornaments modern` (before the beat):** the same lengths, but the group ends where the main note starts; the event before it on the same staff is shortened to make room (the cap is half of that event's length), a rest gives up its silence, and the first event of a staff (nothing before it) is played on the beat instead. **Appoggiaturas (both settings):** on the beat; the written length if it has one, otherwise half of the main note's first written piece, or two thirds when it has exactly one dot; the main note keeps the rest. A main chord is shortened as a whole. Lengths are rounded down to whole MIDI ticks (960 per quarter), the main note keeping what is left; no fixture needs rounding. 1/16 of a second is exactly 1/32 of a whole note at ♩ = 120 (120 ticks), 1/64 at ♩ = 60 and 3/64 at ♩ = 180, so the fixtures stay exact; at other tempos it is rounded down to whole ticks. An appoggiatura's length is in the music and scales with the tempo, as players expect. From 0.9 the tempo in force at the grace is used. The grace and its note never overlap, so each is struck cleanly |
| D7 | The Core IR (needs approval) | A new event kind, `Grace { pitch, written, long }`, one event per grace note (the Core IR stores what was written; whether it prints a slash is the score's choice, D8), at the main note's time with `order` −k … −1 in written order (white paper 7: a position is a time and an order). A piece gains `ornaments: OrnamentStyle` (`baroque` or `modern`), left out of the JSON when `baroque`, so no existing snapshot changes. **New invariant 12:** on each staff, every grace event is followed directly by the events of the same time with orders up to −1 and then one note or chord event of order 0; non-grace events have order 0; a long grace stands alone (order −1); grace events add nothing to the bar's length. `compile(source)` keeps its signature |
| D8 | MusicXML | Each grace is a `<note>` before its main note (before a chord's first note, after any `<harmony>`), with `<grace slash="yes"/>` for a short grace on its own and `<grace/>` for each note of a short group and for a long grace (the usual modern printing: a single acciaccatura is slashed, a quick group is not), its pitch, `<voice>`, `<type>` from its written length and no `<duration>`; accidentals as D4; a group of two or more is beamed (`<beam number="1">` begin, continue, end, and number 2 for sixteenths and 3 for 32nds). A spike on 2026-12-21 with Verovio 6.4.1 drew a slashed eighth, two unslashed sixteenths and an unslashed eighth correctly small from this shape (without beams; beaming is checked first in F53) |
| D9 | `ornaments` (Q2 is the default) | A header line, `ornaments baroque` or `ornaments modern`; `baroque` is the default and may be written. In 0.7 it changes only short graces (D6); 0.8 adds the trill's first note. Another value is **E0119**. "ornaments arrive in 0.8" stays for `!tr` and the other signs |
| D10 | Errors | **E0119** `ornaments` with another value. **E0212** `acciaccatura` or `appoggiatura` without braces on its line, a `{` not closed on the line, `grace` written as if it were a keyword, or a near-miss spelling of either word (D1). **E0213** empty braces, or something in the braces that is not a pitch (a rest, a chord, `q`, a name, a tie, a mark). **E0214** a short grace length other than `/8`, `/16`, `/32`, or a long grace length not shorter than its note. **E0215** a long grace with more than one pitch. **E0320** a grace with no note after it in its bar (D5). **E0321** a tie over grace notes. **E0322** a long grace before a note too short to lean on (a 64th, whose half cannot be written). **E0323** a dynamic word as a part name (D12). One error per mistake, no cascade; the rest of the line is skipped as for other syntax errors |
| D11 | The 0.6 leftovers (Marshall, Gate B: move to 0.7) | **E06:** a `bass` that would fall below octave 0 is **E0505** at the chord, "`bass E` puts E below C0, the lowest pitch" (R9 gains the bottom). **E08:** a second `!sym` or `!nosym` on one chord is E0116 "this chord is already marked". **E09:** `[C4 bass E]` is one E0113 (help: write a quality before `bass`); `[C4 7b9]` is E0113 with help "write the alteration as its own word: `7 b9`"; `Maj7` and `M7` are E0113 with help `maj7`; E0504 caused by a name (`[C4 m #9 bass G]`) says the clash comes from the name. **E10:** the spec gains `ChordName` with its `quality` field, and invariant 11 also says the quality is one of the nineteen, `text` starts with it, and every alter is −2 to 2. **E12:** `dom/2` with no `let` is E0206 ("is not a note or a name made with `let`"), and a mark written against a length (`]/1!sym`) is E0104 "put a space before `!sym`", quoting only what was written. **E11** stays as it is (Marshall: a tied chord prints its name on both halves) |
| D12 | Reserved words and coming syntax (implementation plan, decided 2026-12-22) | The eight dynamic words `ppp pp p mp mf f ff fff` are reserved two versions before dynamics arrive (0.9), so no piece breaks then. `let f = [C4 E4]` is **E0118** "`f` is kept for dynamics, which arrive in 0.9", help "choose another name, such as `tri`"; `part f flute` is **E0323** with the same message. In a bar, `p` before a note is E0208 "dynamics arrive in 0.9" (was E0206 "is not a note"); `!p` (and the other seven) is E0208 "dynamics are written without `!`: `p`; they arrive in 0.9"; a fingering `C4/1^3` is E0208 "fingering arrives in 0.8" at the `^` (was E0104); the old accent `C4/1^` is E0208 "`^` is for fingering, which arrives in 0.8; an accent will be `!accent` (0.9)". `F5/4` is still the note F: the capital is the note. No example, test or lesson draft in either repository uses one of the eight words as a name (searched 2026-12-23) |

## 5. Features

| ID | Feature | Fixtures and tests | Depends on |
| --- | --- | --- | --- |
| F53 | Short grace notes (D1 to D8 for short graces, on the beat): syntax, running octave and accidentals, the Core IR kind and invariant 12, MusicXML with slash and beams, MIDI on the beat, the oracle reading `<grace>`, one selftest case, E0212, E0213, E0214, E0320, E0321 | `038a` to `038n`, `038-E0212-spelling`, `038-E0212-braces`, `038-E0212-unclosed`, `038-E0213-empty`, `038-E0213-rest`, `038-E0214-length`, `038-E0320-end`, `038-E0320-rest`, `038-E0321`, `011-E0208` (changed), selftest `000-harness-broken-grace` | none |
| F54 | Long grace notes (D1, D2, D6): `appoggiatura`, unslashed, written as it sounds or with its own length, E0214 for a length too long, E0215, E0322 | `039a` to `039g`, `039-E0214-long-length`, `039-E0215`, `039-E0322` | F53 |
| F55 | `ornaments baroque|modern` (D6, D9): the header line, the Core IR field, before-the-beat timing in MIDI and in the oracle, E0119 | `040a` to `040h`, `040-E0119` | F53, F54 |
| F56 | The 0.6 leftovers (D11) | `041-E0505`, `041-E0116-repeat`, `041-E0113-bass`, `041-E0113-joined`, `041-E0113-case`, `041-E0504-name`, `041-E0206-use`, `041-E0104-mark`, a `zy-ir` test for invariant 11 | none |
| F57 | Reserved dynamic words and the messages for coming syntax (D12): E0118 and E0323 for the eight words, E0208 for a dynamic, `!p`, a fingering and `^` in a bar | `042-E0118-dynamic`, `042-E0323`, `042-E0208-dynamic`, `042-E0208-bang-dynamic`, `042-E0208-fingering`, `042-E0208-caret`, `042a-capital-f` | none |
| F58 | Playground: What's new for 0.7 and browser tests P35 to P40; `tools/verify.py` requires P1 to P5 and P7 to P40 | P7 (changed), P35 to P40 | F53 to F55, F57 |

## 6. Expected results (to be approved)

Notes lines are `staff bar start length pitch`, as in every earlier fixture: `start` counts from the beginning of the piece, and `bar` is the bar the sound starts in; both in fractions of a whole note. A grace note is a sounding note like any other. Every fixture is `melody:` on the default part unless it says otherwise. Time is 4/4, `ornaments baroque` (the default) unless the fixture says otherwise.

### 038 short grace notes (F53)

| Fixture | Input | Notes (start length pitch, all bar 1 unless written) |
| --- | --- | --- |
| 038a one grace | `melody: C4/4 acciaccatura { D4 } C4/4 E4/2` | 0 1/4 C4; 1/4 1/32 D4; 9/32 7/32 C4; 1/2 1/2 E4 |
| 038b a group | `melody: acciaccatura { C5 B4 } A4/2 G4/2` | 0 1/32 C5; 1/32 1/32 B4; 1/16 7/16 A4; 1/2 1/2 G4. Score: two sixteenths, beamed, no slash |
| 038c before a chord | `melody: acciaccatura { B3 } [C4 E4 G4]/1` | 0 1/32 B3; 1/32 31/32 C4, E4, G4 |
| 038d the cap | `melody: acciaccatura { C5 B4 A4 G4 } F4/16 r/16 r/8 r/4 r/2` | 0 1/128 C5; 1/128 1/128 B4; 1/64 1/128 A4; 3/128 1/128 G4; 1/32 1/32 F4 |
| 038e a sign lasts | `melody: acciaccatura { F#4 } G4/4 F4/4 r/2` | 0 1/32 F#4; 1/32 7/32 G4; 1/4 1/4 F#4. Score: the second F prints no sign |
| 038f in a key | `key G major {` ⏎ `  block 1 {` ⏎ `    melody: acciaccatura { F5 } G5/1` ⏎ `  }` ⏎ `}` | 0 1/32 F#5; 1/32 31/32 G5 |
| 038g carrying | `melody: E5/4 acciaccatura { D/16 } C E/2` | 0 1/4 E5; 1/4 1/32 D5; 9/32 7/32 C5; 1/2 1/2 E5. Score: the grace is a slashed sixteenth |
| 038h a tied main note | `melody: C4/2 acciaccatura { D4 } E4/2~ \| E4/1` | 0 1/2 C4; 1/2 1/32 D4; 17/32 47/32 E4 |
| 038i piano | `part pno piano` ⏎ `pno.rh: acciaccatura { D5 } C5/1` ⏎ `pno.lh: C3/1` | pno.rh 0 1/32 D5; pno.rh 1/32 31/32 C5; pno.lh 0 1 C3 |
| 038j before `q` | `melody: [C4 E4]/2 acciaccatura { D4 } q` | 0 1/2 C4, E4; 1/2 1/32 D4; 17/32 15/32 C4, E4 |
| 038m a slow tempo | `tempo 60` ⏎ `melody: C4/4 acciaccatura { D4 } C4/4 E4/2` | 0 1/4 C4; 1/4 1/64 D4; 17/64 15/64 C4; 1/2 1/2 E4 (1/16 of a second is 1/64 at ♩ = 60) |
| 038n a fast tempo | `tempo 180` ⏎ `melody: C4/4 acciaccatura { D4 } C4/4 E4/2` | 0 1/4 C4; 1/4 3/64 D4; 19/64 13/64 C4; 1/2 1/2 E4 |
| 038l a piano piece (Clara Schumann, Polonaise Op. 1 No. 2, bar 1) | `time 3/4` ⏎ `part pno piano` ⏎ `pno.rh: G4/8 G/4 A/16 B acciaccatura { D5 } C B4 C5 D` ⏎ `pno.lh: C3/8 [G3 C4 E4] q q q q` | pno.rh: 0 1/8 G4; 1/8 1/4 G4; 3/8 1/16 A4; 7/16 1/16 B4; 1/2 1/32 D5; 17/32 1/32 C5; 9/16 1/16 B4; 5/8 1/16 C5; 11/16 1/16 D5. pno.lh: 0 1/8 C3; then C3's chord G3, C4, E4 at 1/8, 1/4, 3/8, 1/2, 5/8, each 1/8. Score: the grace is a slashed eighth (the edition prints an unslashed sixteenth; Q7) |
| 038k before a `let` name | `let tri = [C4 E4 G4]` ⏎ `melody: acciaccatura { B3 } tri/2 acciaccatura { D4 } tri/2` | 0 1/32 B3; 1/32 15/32 C4, E4, G4; 1/2 1/32 D4; 17/32 15/32 C4, E4, G4 |

| Fixture | Input | Diagnostics |
| --- | --- | --- |
| 038-E0212-braces | `melody: acciaccatura D4 C4/1` | E0212 1:9 "`acciaccatura` needs its notes in braces", help "`acciaccatura { D4 }`" |
| 038-E0212-spelling | `melody: acciacatura { D4 } C4/1` | E0212 1:9 "`acciacatura` is not a word of Zhiyin", help "did you mean `acciaccatura`?" (the same for a word one or two letters away from `appoggiatura`) |
| 038-E0212-unclosed | `melody: acciaccatura { D4 C4/1` | E0212 1:22 "this `{` is not closed on its line" |
| 038-E0213-empty | `melody: acciaccatura { } C4/1` | E0213 1:9 "`acciaccatura { }` needs at least one note" |
| 038-E0213-rest | `melody: acciaccatura { r } C4/1` | E0213 1:24 "`r` cannot be a grace note", help "grace notes are single notes" |
| 038-E0214-length | `melody: acciaccatura { D4/4 } C4/1` | E0214 1:26 "`/4` is not a grace note length", help "use `/8`, `/16` or `/32`" |
| 038-E0320-end | `melody: C4/1 acciaccatura { D4 }` | E0320 1:14 "a grace needs a note after it in the bar" |
| 038-E0320-rest | `melody: acciaccatura { D4 } r/1` | E0320 1:9 "a grace needs a note after it in the bar", help "a rest cannot have grace notes" |
| 038-E0321 | `melody: C4/2~ acciaccatura { D4 } C4/2` | E0321 1:13 "a tie cannot pass over grace notes" |
| 011-E0208 (changed) | `melody: grace C4/1` | E0212 1:9 "`grace` is not a word of Zhiyin", help "write `acciaccatura { … }` for a short grace note or `appoggiatura { … }` for a long one" (was E0208 "grace notes arrive in 0.7") |

**Selftest** `000-harness-broken-grace`: the input of 038a with an `expected.notes` that leaves the main C4 at 1/4 with length 1/4 (not shortened). `./verify --selftest` must catch it (11 checks).

### 039 long grace notes (F54)

| Fixture | Input | Notes |
| --- | --- | --- |
| 039a before a quarter | `melody: appoggiatura { D5 } C5/4 r/4 r/2` | 0 1/8 D5; 1/8 1/8 C5. Score: an unslashed eighth |
| 039b before a dotted quarter | `melody: appoggiatura { D5 } C5/4. r/8 r/2` | 0 1/4 D5; 1/4 1/8 C5. Score: an unslashed quarter |
| 039c before a half | `melody: appoggiatura { E4 } D4/2 C4/2` | 0 1/4 E4; 1/4 1/4 D4; 1/2 1/2 C4 |
| 039d before a chord | `melody: appoggiatura { A4 } [E4 G4]/2 r/2` | 0 1/4 A4; 1/4 1/4 E4, G4 |
| 039e a tied main note | `melody: appoggiatura { D5 } C5/2~ C5/2` | 0 1/4 D5; 1/4 3/4 C5 |
| 039f a written length | `melody: appoggiatura { F5/16 } E5/8. D5/16 r/4 r/2` | 0 1/16 F5; 1/16 1/8 E5; 3/16 1/16 D5. Score: an unslashed sixteenth |
| 039g Mozart, String Quartet K. 458 ("Hunt"), first violin, bar 3 | `time 6/8` ⏎ `part vn violin` ⏎ `key Bb major {` ⏎ `  block 1 {` ⏎ `    vn: appoggiatura { F5/16 } E5/8. D/16 C/8 G4 B A` ⏎ `  }` ⏎ `}` | vn: 0 1/16 F5; 1/16 1/8 Eb5; 3/16 1/16 D5; 1/4 1/8 C5; 3/8 1/8 G4; 1/2 1/8 Bb4; 5/8 1/8 A4. Score: an unslashed sixteenth F before the dotted eighth E-flat, as in the edition |

| Fixture | Input | Diagnostics |
| --- | --- | --- |
| 039-E0214-long-length | `melody: appoggiatura { D5/4 } C5/4 r/4 r/2` | E0214 1:26 "a long grace must be shorter than the note it leans on" |
| 039-E0215 | `melody: appoggiatura { D4 E4 } C4/1` | E0215 1:27 "an appoggiatura is one note" |
| 039-E0322 | `melody: appoggiatura { D5 } C5/64 r/64 r/32 r/16 r/8 r/4 r/2` | E0322 1:9 "a 64th note is too short to lean on" |

### 040 `ornaments` (F55)

Each input starts with the header line shown.

| Fixture | Input | Notes |
| --- | --- | --- |
| 040a before the beat | `ornaments modern` ⏎ `melody: C4/4 acciaccatura { D4 } C4/4 E4/2` | 0 7/32 C4; 7/32 1/32 D4; 1/4 1/4 C4; 1/2 1/2 E4 |
| 040b nothing before | `ornaments modern` ⏎ `melody: acciaccatura { D4 } C4/1` | 0 1/32 D4; 1/32 31/32 C4 (on the beat) |
| 040c after a rest | `ornaments modern` ⏎ `melody: r/2 acciaccatura { D4 } C4/2` | 15/32 1/32 D4; 1/2 1/2 C4 |
| 040d across a barline | `ornaments modern` ⏎ `melody: C4/1 \| acciaccatura { D4 } C4/1` | bar 1 0 31/32 C4; bar 1 31/32 1/32 D4; bar 2 1 1 C4 |
| 040e a long grace is unchanged | `ornaments modern` ⏎ `melody: C4/2 appoggiatura { D4 } C4/2` | 0 1/2 C4; 1/2 1/4 D4; 3/4 1/4 C4 |
| 040f baroque written | `ornaments baroque` ⏎ `melody: C4/4 acciaccatura { D4 } C4/4 E4/2` | as 038a |
| 040g the cap | `ornaments modern` ⏎ `melody: C4/16 acciaccatura { E4 D4 } C4/16 r/8 r/4 r/2` | 0 1/32 C4; 1/32 1/64 E4; 3/64 1/64 D4; 1/16 1/16 C4 |
| 040h after a chord | `ornaments modern` ⏎ `melody: [C4 E4]/2 acciaccatura { D4 } C4/2` | 0 15/32 C4, E4; 15/32 1/32 D4; 1/2 1/2 C4 |

| Fixture | Input | Diagnostics |
| --- | --- | --- |
| 040-E0119 | `ornaments classical` ⏎ `melody: C4/1` | E0119 1:11 "`classical` is not an ornaments style", help "`ornaments baroque` or `ornaments modern`" |

### 041 the 0.6 leftovers (F56)

| Fixture | Input | Diagnostics |
| --- | --- | --- |
| 041-E0505 | `melody: [C0 maj bass E]/1` | E0505 1:9 "`bass E` puts E below C0, the lowest pitch" |
| 041-E0116-repeat | `melody: [C4 maj7]/1 !sym !sym` | E0116 1:26 "this chord is already marked" |
| 041-E0113-bass | `melody: [C4 bass E]/1` | one diagnostic: E0113 1:13 "`bass` is not a chord quality", help "write a quality before `bass`: `[C4 maj bass E]`" |
| 041-E0113-joined | `melody: [C4 7b9]/1` | E0113 1:13 "`7b9` is not a chord quality", help "write the alteration as its own word: `7 b9`" |
| 041-E0113-case | `melody: [C4 Maj7]/1` | E0113 1:13 "`Maj7` is not a chord quality", help "qualities are lowercase: `maj7`" |
| 041-E0504-name | `melody: [C4 m #9 bass G]/1` | E0504 1:10 "the name gives both D#4 (`#9`) and Eb4 (`m`), which sound the same" |
| 041-E0206-use | `melody: dom/2` | E0206 1:9 "`dom` is not a note or a name made with `let`" |
| 041-E0104-mark | `melody: [C4 maj7]/1!sym` | E0104 1:20 "put a space before `!sym`" |

`crates/zy-ir` gains a test: a chord name with `quality` `nonsense`, or a root alter of 9, fails `validate` (invariant 11).

### 042 reserved words (F57)

These follow the implementation plan's "Fingering, dynamics and marks" (decided 2026-12-22).

| Fixture | Input | Diagnostics or notes |
| --- | --- | --- |
| 042-E0118-dynamic | `let f = [C4 E4]` ⏎ `melody: C4/1` | E0118 1:5 "`f` is kept for dynamics, which arrive in 0.9", help "choose another name, such as `tri`" |
| 042-E0323 | `part mf flute` ⏎ `mf: C4/1` | E0323 1:6 "`mf` is kept for dynamics, which arrive in 0.9", help "choose another name, such as `fl`" |
| 042-E0208-dynamic | `melody: p C4/1` | E0208 1:9 "dynamics arrive in 0.9" |
| 042-E0208-bang-dynamic | `melody: C4/1 !p` | E0208 1:14 "dynamics are written without `!`: `p`; they arrive in 0.9" |
| 042-E0208-fingering | `melody: C4/1^3` | E0208 1:13 "fingering arrives in 0.8" |
| 042-E0208-caret | `melody: C4/1^` | E0208 1:13 "`^` is for fingering, which arrives in 0.8; an accent will be `!accent` (0.9)" |
| 042a-capital-f | `melody: F5/4 F F F` | notes: 0 1/4 F5; 1/4 1/4 F5; 1/2 1/4 F5; 3/4 1/4 F5 (no diagnostics) |

### Changed expectations (approved by this contract)

| What | Before | After |
| --- | --- | --- |
| `011-E0208` | E0208 "grace notes arrive in 0.7" | E0212 as above, pointing to the two words; the fixture keeps its name |
| `fixtures 031b-E0208-ornament`, `011-E0208` and any fixture expecting E0206 or E0104 for the inputs of 042 | as before | unchanged except `011-E0208` (above): no existing fixture has a dynamic, a `^` or `!p` (checked 2026-12-23) |
| Browser test **P7** | requires the 0.6 topics | also requires `acciaccatura`, `appoggiatura`, `ornaments` |
| `tools/oracle.py` | no knowledge of `<grace>` | reads `<grace>` from the MusicXML itself and applies D6 independently, taking the `ornaments` setting from the input's header line |
| `tools/verify.py` | required browser tests P1 to P5, P7 to P34; 10 selftest checks | P1 to P5 and P7 to P40; the `.selftest` fixture above (11 checks) |
| `spec/grammar-and-core-ir.md` | grace notes "arrive in 0.7"; R9 checks only the top; no `ChordName` | the 0.7 grammar, D1 to D10 and D12, invariant 12, the new codes, the reserved words; R9's bottom (E0505); `ChordName` and invariant 11 as D11 |

### Playground browser tests

| # | Steps | Expected |
| --- | --- | --- |
| P35 | Open "What's new" | A 0.7 section above 0.6 with items `acciaccatura`, `appoggiatura`, `ornaments`; each example compiles with no errors; "Try it" puts it in the editor |
| P36 | Type `melody: C4/4 acciaccatura { D4 } C4/4 E4/2` | 4 `g.note` (one of them the grace) |
| P37 | Type the 038a text and read the MIDI | No diagnostics; key 62 starts at tick 960 and lasts 120 ticks; the second key 60 starts at tick 1080 |
| P38 | Type the 040a text and read the MIDI | The first key 60 lasts 840 ticks; key 62 starts at tick 840 |
| P39 | Type `melody: acciaccatura { } C4/1` | One error E0213 at 1:9; the last good score stays |
| P40 | Type `let f = [C4 E4]` ⏎ `melody: f/1` | One error E0118 at 1:5 whose message names dynamics; the last good score stays |

### "What's new" for 0.7 (F58)

A section `0.7`, summary "Grace notes: small notes that decorate a melody." with three items: `acciaccatura` ("Acciaccatura": text "acciaccatura { D4 } before a note adds a small, slashed grace note, played as quickly as possible. Put several in the braces for a group. They add nothing to the bar.", example `melody: C4/4 acciaccatura { D4 } C4/4 acciaccatura { F4 E4 } D4/2`), `appoggiatura` ("Appoggiatura": text "appoggiatura { D5 } is a small note without a slash that takes half of the note after it (two thirds if that note is dotted). Give it a length, appoggiatura { F5/16 }, to copy an edition exactly.", example `time 6/8\npart vn violin\nkey Bb major {\n  block 1 {\n    vn: appoggiatura { F5/16 } E5/8. D/16 C/8 G4 B A\n  }\n}`, Mozart's "Hunt" Quartet), `ornaments` ("Grace timing": text "Short grace notes are played on the beat. Write ornaments modern at the top to play them just before the beat instead.", example `ornaments modern\nmelody: C4/4 acciaccatura { D4 } C4/4 E4/2`).

## 7. Done means

F53 to F58 pass `./verify` with evidence; the evaluator's findings are fixed or accepted by Marshall; `VERIFY.md` is written; Marshall completes it at Gate B; the version is set to 0.7.0 in the same commit as his approval, the playground builds to `/v0.7/`, and the tag `v0.7.0` is made when Marshall asks.

## 8. Added after the evaluation (2026-12-23)

Marshall decided three things the contract was silent on (`QUESTIONS.md` Q10 to Q12). The other fixtures are the evaluator's, for findings in `EVALUATION.md` that contradicted this contract.

- **Q10 (E03):** `ornaments` cannot name a chord (E0118).
- **Q11 (E07):** an `acciaccatura { }` has one to eight notes; more is E0215. Longer runs are their own feature.
- **Q12 (E10):** a second `ornaments` line is E0203.
- **Q13 (F1), added to D6 on 2026-12-24:** with `ornaments modern`, when the event before has so little time left that the grace notes would round to nothing, the group is played on the beat, taking its time from the main note, as when nothing comes before it. `tools/oracle.py` follows the same rule.

| Fixture | Input | Expected |
| --- | --- | --- |
| 043-E0101 | `melody: acciaccatura { D4 } c4/1` | E0101 1:29 "notes use capital letters", help "write C4" |
| 043-E0118-ornaments | `let ornaments = [C4 E4]` ⏎ `melody: C4/2 ornaments` | E0118 1:5 "`ornaments` is a word of the language, so it cannot name a chord", help "choose another name, such as `tri`" |
| 043-E0203-ornaments | `ornaments modern` ⏎ `ornaments baroque` ⏎ `melody: C4/1` | E0203 2:1 "the ornaments style is already set", help "keep one `ornaments` line, at the top of the file" |
| 043-E0208-after | `melody: acciaccatura { D4 } C4/1^3` | E0208 1:33 "fingering arrives in 0.8" |
| 043-E0208-chord | `melody: [C4^1 E4]/1` | E0208 1:12 "fingering arrives in 0.8" |
| 043-E0212-capital | `melody: Acciaccatura { D4 } C4/1` | E0212 1:9 "`Acciaccatura` is not a word of zhiyin", help "did you mean `acciaccatura`?" |
| 043-E0215-nine | `melody: acciaccatura { C4 D E F G A B C5 D } E5/1` | E0215 1:42 "an acciaccatura has at most 8 notes", help "write a longer run as ordinary notes" |
| 043a-let-grace | `let grace = [C4 E4]` ⏎ `melody: C4/2 grace` | 0 1/2 C4; 1/2 1/2 C4; 1/2 1/2 E4 |
| 043b-mixed-beams | `melody: acciaccatura { D4/16 E4/8 } A4/1` | 0 1/32 D4; 1/32 1/32 E4; 1/16 15/16 A4. Score: beam 1 begin, end; beam 2 a forward hook on the D |
| 043c-eight | `melody: acciaccatura { C4 D E F G A B C5 } D5/1` | 0 1/32 C4; 1/32 1/32 D4; 2/32 1/32 E4; 3/32 1/32 F4; 4/32 1/32 G4; 5/32 1/32 A4; 6/32 1/32 B4; 7/32 1/32 C5; 1/4 3/4 D5 |
| 043d-eight-smallest | `melody: acciaccatura { C4 D E F G A B C5 } D5/64 r/64 r/32 r/16 r/8 r/4 r/2` | 0 1/1280 C4; 1/1280 1/1280 D4; 2/1280 1/1280 E4; 3/1280 1/1280 F4; 4/1280 1/1280 G4; 5/1280 1/1280 A4; 6/1280 1/1280 B4; 7/1280 1/1280 C5; 1/160 3/320 D5 |
| 043e-no-time-before | `part fl flute` ⏎ `ornaments modern` ⏎ `fl: appoggiatura { D5/64.. } C5/32 acciaccatura { C4 D E F G A B C5 } E5/32 r/16 r/8 r/4 r/2` | 0 7/256 D5; 7/256 1/256 C5; 1/32 7/3840 C4; 127/3840 7/3840 D4; 67/1920 7/3840 E4; 47/1280 7/3840 F4; 37/960 7/3840 G4; 31/768 7/3840 A4; 27/640 7/3840 B4; 169/3840 7/3840 C5; 11/240 1/60 E5 |
