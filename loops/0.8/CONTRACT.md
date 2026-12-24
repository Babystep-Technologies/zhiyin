# Version 0.8 contract: ornaments and piano fingering

**Status:** draft, written 2026-12-24, waiting for Marshall at Gate A. Nothing is built. Marshall confirmed on 2026-12-24 that ornaments keep the `!` (`!tr`). The open questions are in `QUESTIONS.md` (Q1 to Q8); this draft assumes the recommendations there.

**Process:** the same loop as 0.1 to 0.7: a contract approved by Marshall (Gate A), one feature per session checked by `./verify`, an independent evaluation, then `VERIFY.md` and Gate B. Scope: iteration 13 of the implementation plan (version 0.8; white paper section 8, "Ornaments"; the grammar document's "Fingering, dynamics and marks", decided 2026-12-22). **Gate A approves F59 to F64 in full, the Core IR change (D9), and the changes to approved tests and tools listed in section 6.**

## 1. Goal

A person writes the signs a keyboard player reads. `C5/4!tr` is a trill, `!mordent`, `!prall` and `!turn` are the other three common ornaments: the score prints one sign above the note, and the sound plays the notes the sign stands for, taking the neighbour notes from the key. `C5/4^3` prints finger 3 at the note, above the right hand and below the left, and changes nothing in the sound.

The score and sound of everything written before 0.8 are unchanged: every existing snapshot and fixture stays as it is, except the ones section 6 lists.

## 2. In scope

- **Four ornaments** (D1 to D7): `!tr`, `!mordent`, `!prall`, `!turn` on a note, a chord, a named chord, `q` or a `let` name.
- **Sound** (D4 to D7): how many notes each one plays, how fast, and which neighbour notes; the trill's first note under `ornaments baroque|modern`.
- **Fingering** (D8): `^1` to `^5` on the piano, in chords and on grace notes, finger changes (`^4-5`), trill fingers (`!tr^2-3`), `:above` and `:below`.
- **The Core IR** (D9): the ornament and its neighbour notes; fingers; invariants 13 and 14.
- **Score** (D10): the signs and the numbers in MusicXML.
- **Errors** (D11): `E0120`, `E0216`, `E0217`, `E0324`, `E0325`, `E0506`; new uses of `E0109`, `E0501` and `E0505`.
- **Playground** (D12): All syntax gains 0.8; Spotlight keeps the decorated note lit while its ornament plays; browser tests P41 to P46.

## 3. Out of scope (later versions)

An accidental above an ornament sign (`tr` with a small sharp; D5 says what to do meanwhile); the wavy line of a long trill (1.1); a trill's closing turn added by the compiler (write it as notes, as Mozart does in 045k); a trill that speeds up or starts slowly; a turn placed between two notes; the inverted turn, the long mordent, the slide and the arpeggio sign; an ornament on a grace note or on an inner note of a chord; a per-note choice of the trill's first note; ornament signs below the staff; fingering for violin, flute and cello (after 1.0); the compiler suggesting fingers; `!accent`, `!sfz` and the other marks (0.9); dynamics (0.9). No tutorial lessons (Marshall, 2026-12-23: every lesson waits until V1 is ready).

**Known limit, not new:** when both hands of a piano play the same key at once, the MIDI file has one key for both, and the first hand to let go ends the sound (checked 2026-12-24 on 0.7.2). An ornament's neighbour note can now touch a key the other hand holds. 0.8 does not change this.

## 4. Decisions needed at Gate A

| # | Decision | Proposal |
| --- | --- | --- |
| D1 | Writing an ornament (Q1) | `!tr`, `!mordent`, `!prall` or `!turn` right after the note and its length, with no space: `C5/4!tr`, `C5!tr` (carried length), `[C4 E4 G4]/2!tr`, `[C4 maj7]/2!tr`, `q/4!tr`, `tri/2!tr`. One ornament per note. It is never carried, and `q` repeats a chord without its ornament. `!sym` and `!nosym` from 0.6 may now touch the chord too (`[C4 maj7]/1!sym`), so every `!` can be written the same way; with a space they keep working |
| D2 | Order on one note | Pitch, length, then the ornament and the finger in either order, then `~` last: `C5/2!tr^2-3~`. `~` is last because it joins the note to the next one. Any other order is one error that shows the right order (D11) |
| D3 | What is decorated | On a chord, its **highest** note; the other notes are held. On a tied note, the ornament is written on the first note and is worked out over the whole tied sound (a trill goes on to the end). A note that a tie leads into is not struck again, so it cannot have an ornament (E0324). Grace notes come first: the ornament starts where the main note starts (R19 to R21) |
| D4 | Mordent and prall: sound | Three notes on the beat: main, neighbour, main. `!mordent` uses the note **below**, `!prall` the note **above**. The first two sound 1/16 of a second each, like an acciaccatura (0.7, Q3), and the main note keeps the rest; on a short note the two together take at most half of what the note sounds. At ♩ = 120, `G4/4!mordent` is G 1/32, F-sharp 1/32, G 3/16 in G major, exactly the white paper's worked example. The same in `baroque` and `modern` |
| D5 | Neighbour notes (Q3) | The neighbour is the next letter up or down, at the pitch **a plain letter would have if written there**: the key signature, and any sign already in force in that bar for that letter and octave (A1 to A4). A player reads it the same way. In C.P.E. Bach's bar (045l) a C natural is written just before the `!prall` on B, so the prall goes to C natural although the key has C-sharp. If that pitch would not be at least a semitone away from the main note (`E#5!prall` in C major: F is the same key as E-sharp), it is altered until it is one semitone away (F-sharp). In a minor key the seventh note is not raised by itself (a mordent on A in A minor dips to G natural); editions print a small sharp above the sign, which 0.8 does not have, so until then write a grace or the notes themselves |
| D6 | Trill: sound (needs approval of the numbers, Q2, Q4) | The note is filled from start to end with notes of equal length, about **12 a second**, whatever the tempo. Pianists' measured trills average about 10 notes a second, with fast ones at 12 to 14 (sources in Q2). **`ornaments baroque`** (the default): starts on the **upper** note and ends on the main note, so an even number, at least 4. **`ornaments modern`:** starts and ends on the main note, so an odd number, at least 3. The number is the largest even (odd) one that is not faster than 12 a second, and never below 4 (3). Lengths are whole ticks, rounded down; the last note takes what is left. A quarter at ♩ = 120 is 6 notes in baroque and 5 in modern |
| D7 | Turn: sound | Four notes on the beat: above, main, below, main. The first three sound 1/12 of a second each (trill speed) and the last keeps the rest; when the note is too short for that, all four are equal. The same in `baroque` and `modern` |
| D8 | Fingering (Q5, Q6; form decided 2026-12-22) | `^` and a finger 1 to 5, touching its note: `A5/2^3`. `^4-5` changes finger on a held note; with a trill, `!tr^2-3` names the two fingers. `:above` or `:below` after it overrides the side; otherwise numbers go above the right hand (and above a one-staff part), below the left. In a chord each pitch has its own, inside the brackets: `[C4^1 E^3 G^5]/2`; a tie follows the finger (`[C4^1~ E4]/2`). A grace note may have one: `acciaccatura { D5^4 }`. Fingers are never carried, never required, and never change the sound; `q` repeats a chord without them. A chord name, a `let` definition and its uses, `q`, a rest, and a note that a tie leads into take no finger (E0217). A hyphen right after a finger number is always a finger change; when tenuto arrives in 0.9 it cannot be written there. It works for the piano and for a piece with no `part` line (it plays as a piano); another instrument is E0325 until after 1.0 |
| D9 | The Core IR (needs approval, Q7) | `Note` and `Chord` gain `ornament: Option<Ornament>`, where `Ornament { sign, above, below }` has the sign (`trill`, `mordent`, `prall`, `turn`) and the neighbour pitches it needs, already worked out by D5 (`above` for a trill, prall and turn; `below` for a mordent and turn). `Note`, `ChordNote` and `Grace` gain `finger: Option<Finger>`, where `Finger { first, change, place }`. All are left out of the JSON when absent, so no existing snapshot changes. The event is still one note: only the sound reading expands it. **Invariant 13:** an ornament has exactly the neighbours its sign needs, each on the next letter and at least a semitone away on the right side; neither is a note of its own chord; the note it decorates is not joined by a tie from before. **Invariant 14:** fingers are 1 to 5, and a change is to another finger. `compile(source)` keeps its signature |
| D10 | MusicXML | In `<notations>`, on the decorated note (a chord's highest): `<ornaments>` with `<trill-mark/>`, `<mordent/>` (the sign with the vertical line), `<inverted-mordent/>` (`!prall`) or `<turn/>`, `placement="above"` in both hands. `<technical><fingering placement="above">3</fingering></technical>`; a change or trill fingers as one text, `4-5`, because Verovio stacks two separate elements like a chord. A tied note prints them on its first written piece. Checked with Verovio 6.4.1 on 2026-12-24: all signs, on both hands and on chords, single numbers, chord fingering (in the left hand 1 on top, 5 at the bottom), changes, trill fingers and a finger on a grace note draw in the right place, and the file passes the MusicXML 4.0 schema. **To judge at Gate B:** a number sometimes touches the note's stem (numbers above a stem-up note, below a stem-down one) |
| D11 | Errors | **E0120** an ornament with a space before it, or misspelled (`!trill`, `!trr`, `!mordant`). **E0216** an ornament on a rest or inside a chord, a second one on the same note, or one written before the length. **E0217** a finger that is not 1 to 5, `^` alone, a change to the same finger, a second finger, a wrong word after `:`, a finger before the length, or on something that takes none (D8). **E0324** an ornament on a note joined by a tie. **E0325** a finger for an instrument other than the piano. **E0506** a neighbour note the chord already holds (`[E4 F4]!mordent` needs E4). A `~` before a mark is **E0109**; a neighbour above G9 is **E0501**, below C0 **E0505**. An ornament on a grace note stays E0213. One error per mistake, no second error after it |
| D12 | Playground | All syntax gains a 0.8 section (F64). **Spotlight** (0.7.1) counts the notes of the MIDI file to time grace notes; an ornament adds notes, so that count changes in `crates/zy-wasm`. While an ornament plays, its one printed note and its one word in the source stay lit |

## 5. Features

| ID | Feature | Fixtures and tests | Depends on |
| --- | --- | --- | --- |
| F59 | `!mordent` and `!prall` (D1 to D5, D9, D10): syntax, neighbour notes, the Core IR ornament and invariant 13, MusicXML signs, MIDI, the oracle expanding signs by itself, the new check `expected.marks`, one selftest case, `!sym` touching its chord, E0120, E0216, E0324, E0506 | `044a` to `044l`, all `044-E…`, `031b-E0208-ornament` and `041-E0104-mark` (changed), selftest `000-harness-broken-ornament` | none |
| F60 | `!turn` and `!tr` (D6, D7): the counts, both `ornaments` styles | `045a` to `045m`, `045-E0501` | F59 |
| F61 | Fingering on single notes (D8 to D10): placement, override, finger changes, trill fingers, tied and grace notes, invariant 14, E0217, E0325 | `046a` to `046f`, `046-E0217-…` except the chord ones, `046-E0325`, `042-E0208-fingering`, `042-E0208-caret`, `043-E0208-after` (changed) | F60 |
| F62 | Fingering in chords (D8) | `047a` to `047d`, `047-E0217-…`, `043-E0208-chord`, `043-E0208-bass` (changed) | F61 |
| F63 | Spotlight with ornaments (D12) | A `zy-wasm` test, P46 | F60 |
| F64 | Playground: All syntax for 0.8 and browser tests P41 to P45; `tools/verify.py` requires P1 to P5 and P7 to P46 | P7 (changed), P41 to P45 | F59 to F63 |

## 6. Expected results (to be approved)

Notes lines are `staff bar start length pitch`, as in every earlier fixture, in fractions of a whole note. Every note an ornament plays is a sounding note like any other, with its own line. Every fixture is `melody:` on the default part, 4/4, ♩ = 120 and `ornaments baroque` unless it says otherwise. ⏎ is a new line. Where many equal notes follow one another, the table gives the first start, the length of each and the pitches in order; the fixture file lists every one. Fixtures with written rests also have `expected.rests`, with the rests as written.

**New file `expected.marks`** (needed wherever a score prints an ornament or a finger): one line per mark, `staff bar start pitch mark place`, with the written start of the note, such as `melody 1 0 C5 tr above` or `pno.lh 1 1/2 C3 finger=4-5 below`. `tools/oracle.py` reads the marks from the MusicXML by itself.

### 044 mordent and prall (F59)

| Fixture | Input | Notes (start length pitch) |
| --- | --- | --- |
| 044a a mordent, neighbour from the key | `key G major` ⏎ `melody: G4/4!mordent A B C5` | 0 1/32 G4; 1/32 1/32 F#4; 1/16 3/16 G4; 1/4 1/4 A4; 1/2 1/4 B4; 3/4 1/4 C5 |
| 044b a prall | `melody: G4/4!prall A B C5` | 0 1/32 G4; 1/32 1/32 A4; 1/16 3/16 G4; 1/4 1/4 A4; 1/2 1/4 B4; 3/4 1/4 C5 |
| 044c a short note | `melody: E5/16!prall D C B4 C5/4 r/2` | 0 1/64 E5; 1/64 1/64 F5; 1/32 1/32 E5; 1/16 1/16 D5; 1/8 1/16 C5; 3/16 1/16 B4; 1/4 1/4 C5 |
| 044d a slow tempo | `tempo 60` ⏎ `melody: C5/2!mordent G4/2` | 0 1/64 C5; 1/64 1/64 B4; 1/32 15/32 C5; 1/2 1/2 G4 |
| 044e a sign in the bar | `melody: Bb4/4 A!prall r/2 \| A/4!prall r/4 r/2` | 0 1/4 Bb4; 1/4 1/32 A4; 9/32 1/32 Bb4; 5/16 3/16 A4; bar 2: 1 1/32 A4; 33/32 1/32 B4; 17/16 3/16 A4 |
| 044f a tied note | `melody: C5/2!prall~ C5/2` | 0 1/32 C5; 1/32 1/32 D5; 1/16 15/16 C5. One sign, on the first half note |
| 044g a chord | `melody: [C4 E4 G4]/2!mordent C4/2` | 0 1/2 C4; 0 1/2 E4; 0 1/32 G4; 1/32 1/32 F4; 1/16 7/16 G4; 1/2 1/2 C4 |
| 044h after a grace note | `melody: acciaccatura { D5 } C5/4!mordent r/4 r/2` | 0 1/32 D5; 1/32 1/32 C5; 1/16 1/32 B4; 3/32 5/32 C5 |
| 044i before a grace note, `modern` | `ornaments modern` ⏎ `melody: C5/4!prall acciaccatura { E5 } D5/4 r/2` | 0 1/32 C5; 1/32 1/32 D5; 1/16 5/32 C5; 7/32 1/32 E5; 1/4 1/4 D5 |
| 044j a `let` name and `q` | `let tri = [C4 E4 G4]` ⏎ `melody: tri/4!prall q q!mordent q` | 0 1/4 C4; 0 1/4 E4; 0 1/32 G4; 1/32 1/32 A4; 1/16 3/16 G4; 1/4 1/4 C4, E4, G4; 1/2 1/4 C4; 1/2 1/4 E4; 1/2 1/32 G4; 17/32 1/32 F4; 9/16 3/16 G4; 3/4 1/4 C4, E4, G4 |
| 044k a neighbour on the same key | `melody: E#5/2!prall r/2` | 0 1/32 E#5; 1/32 1/32 F#5; 1/16 7/16 E#5 |
| 044l Bach, Two-Part Invention No. 1, bar 1 (**from memory: check against an edition**, Q8) | `part pno piano` ⏎ `pno.rh: r/16 C4 D E F D E C G/8 C5 B4!mordent C5` ⏎ `pno.lh: r/2 r/16 C3 D E F D E C` | pno.rh: from 1/16, 1/16 each: C4 D4 E4 F4 D4 E4 C4; 1/2 1/8 G4; 5/8 1/8 C5; 3/4 1/32 B4; 25/32 1/32 A4; 13/16 1/16 B4; 7/8 1/8 C5. pno.lh: from 9/16, 1/16 each: C3 D3 E3 F3 D3 E3 C3 |

| Fixture | Input | Diagnostics |
| --- | --- | --- |
| 044-E0120-spelling | `melody: C4/1!trill` | E0120 1:13 "`!trill` is not a mark of zhiyin", help "did you mean `!tr`?" |
| 044-E0216-rest | `melody: r/1!tr` | E0216 1:12 "a rest cannot have an ornament" |
| 044-E0216-two | `melody: C4/1!tr!turn` | E0216 1:16 "this note already has an ornament" |
| 044-E0216-in-chord | `melody: [C4 E4!tr]/1` | E0216 1:15 "a chord's ornament goes after the `]`", help "such as `[C4 E4]/1!tr`; it decorates the highest note" |
| 044-E0216-order | `melody: C4!tr/1` | E0216 1:11 "the length comes before `!tr`", help "`C4/1!tr`" |
| 044-E0109-order | `melody: C4/2~!tr C4/2` | E0109 1:13 "`~` comes last on a note", help "`C4/2!tr~`" |
| 044-E0324 | `melody: C4/2~ C4/2!tr` | E0324 1:19 "this note is held by a tie, so it cannot start an ornament", help "write it on the first note of the tie" |
| 044-E0505 | `melody: C0/1!mordent` | E0505 1:13 "the lower note of `!mordent` is below C0, the lowest pitch" |
| 044-E0506 | `melody: [E4 F4]/1!mordent` | E0506 1:18 "`!mordent` needs E4, which the chord already holds" |

**Selftest** `000-harness-broken-ornament`: the input of 044a with an `expected.notes` whose neighbour is F4 instead of F#4. `./verify --selftest` must catch it (12 checks).

### 045 turn and trill (F60)

| Fixture | Input | Notes |
| --- | --- | --- |
| 045a a trill | `melody: C5/4!tr r/4 r/2` | from 0, 1/24 each: D5 C5 D5 C5 D5 C5 |
| 045b `modern` | `ornaments modern` ⏎ `melody: C5/4!tr r/4 r/2` | from 0, 1/20 each: C5 D5 C5 D5 C5 |
| 045c a whole note | `melody: C5/1!tr` | from 0, 1/24 each, 24 notes: D5 C5, twelve times |
| 045d a short note | `melody: C5/16!tr r/16 r/8 r/4 r/2` | from 0, 1/64 each: D5 C5 D5 C5 |
| 045e a turn | `melody: C5/4!turn r/4 r/2` | from 0, 1/24 each: D5 C5 B4; then 1/8 1/8 C5 |
| 045f a turn on a short note | `melody: C5/8!turn r/8 r/4 r/2` | from 0, 1/32 each: D5 C5 B4 C5 |
| 045g a turn in a key | `key G major` ⏎ `melody: G4/4!turn r/4 r/2` | from 0, 1/24 each: A4 G4 F#4; then 1/8 1/8 G4 |
| 045h tied over the barline | `time 3/4` ⏎ `melody: C5/2.!tr~ \| C5/4 D5/2` | from 0, 1/24 each, 24 notes: D5 C5, twelve times; bar 2: 1 1/2 D5 |
| 045i another tempo | `tempo 90` ⏎ `melody: C5/4!tr r/4 r/2` | from 0, 1/32 each: D5 C5 D5 C5 D5 C5 D5 C5 |
| 045j rounding | `tempo 100` ⏎ `melody: C5/2!tr r/2` | from 0, 137/3840 each, 13 notes: D5 C5 … D5; then 1781/3840 139/3840 C5 |
| 045k Mozart, Sonata K. 545, first movement, bars 3 and 4 (music21 corpus) | `tempo 132` ⏎ `part pno piano` ⏎ `pno.rh: A5/2 G/4 C6 \| G5/4 F/8!tr E/16 F E/4 r` ⏎ `pno.lh: C4/8 A4 F A C4 G E G \| B3 G4 D G C G E G` | pno.rh: 0 1/2 A5; 1/2 1/4 G5; 3/4 1/4 C6; bar 2: 1 1/4 G5; from 5/4, 1/32 each: G5 F5 G5 F5; 11/8 1/16 E5; 23/16 1/16 F5; 3/2 1/4 E5. pno.lh: 1/8 each from 0: C4 A4 F4 A4 C4 G4 E4 G4 B3 G4 D4 G4 C4 G4 E4 G4 |
| 045l C.P.E. Bach, Sonata H. 186, slow movement, bar 10, right hand (music21 corpus) | `tempo 60` ⏎ `key F# minor` ⏎ `melody: C5/32 E G A F D C B4 B/8.!tr A/32 B A/8 E5 D/32 C=/16. B4/32!prall A/16.` | from 0, 1/32 each: C#5 E5 G#5 A5 F#5 D5 C#5 B4; from 1/4, 3/128 each: C#5 B4 C#5 B4 C#5 B4 C#5 B4; 7/16 1/32 A4; 15/32 1/32 B4; 1/2 1/8 A4; 5/8 1/8 E5; 3/4 1/32 D5; 25/32 3/32 C5; 7/8 1/128 B4; 113/128 1/128 **C5**; 57/64 1/64 B4; 29/32 3/32 A4. The trill goes to C-sharp (the key), the prall to C natural (the sign before it) |
| 045m after an appoggiatura | `melody: appoggiatura { D5 } C5/2!tr r/2` | 0 1/4 D5; from 1/4, 1/24 each: D5 C5 D5 C5 D5 C5 |

| Fixture | Input | Diagnostics |
| --- | --- | --- |
| 045-E0501 | `melody: G9/1!tr` | E0501 1:13 "the upper note of `!tr`, A9, is above the highest MIDI note, G9" |

### 046 fingering on single notes (F61)

The notes are those of the same input without its fingers.

| Fixture | Input | Marks (`staff bar start pitch mark place`) |
| --- | --- | --- |
| 046a one line | `melody: C4/4^1 D^2 E^3 F^1` | melody 1: 0 C4 finger=1 above; 1/4 D4 finger=2 above; 1/2 E4 finger=3 above; 3/4 F4 finger=1 above |
| 046b both hands | `part pno piano` ⏎ `pno.rh: C5/2^3 D^4` ⏎ `pno.lh: C3/2^5 G^1` | pno.rh 1: 0 C5 finger=3 above; 1/2 D5 finger=4 above. pno.lh 1: 0 C3 finger=5 below; 1/2 G3 finger=1 below |
| 046c the other side, and a change | `part pno piano` ⏎ `pno.rh: C5/1^3:below` ⏎ `pno.lh: C3/1^4-5` | pno.rh 1: 0 C5 finger=3 below. pno.lh 1: 0 C3 finger=4-5 below |
| 046d with a trill, either order | `melody: D5/2!tr^2-3 D5^2-3!tr` | melody 1: 0 D5 tr above; 0 D5 finger=2-3 above; the same two at 1/2. Notes: from 0, 1/24 each, 24 notes: E5 D5, twelve times |
| 046e grace and tied notes | `melody: acciaccatura { D5^4 } C5/2^3~ C5/2` | melody 1: 0 D5 finger=4 above; 0 C5 finger=3 above. Notes: 0 1/32 D5; 1/32 31/32 C5 |
| 046f Clara Schumann, Polonaise Op. 1 No. 2, bar 1 (music21 corpus), right-hand fingers as in the edition | the input of 038l with `pno.rh: G4/8^1 G/4^2 A/16^1 B acciaccatura { D5 } C B4 C5 D` | pno.rh 1: 0 G4 finger=1 above; 1/8 G4 finger=2 above; 3/8 A4 finger=1 above. Notes as 038l |

| Fixture | Input | Diagnostics |
| --- | --- | --- |
| 046-E0217-six | `melody: C4/1^6` | E0217 1:13 "`^6` is not a finger", help "the piano uses `^1` (thumb) to `^5`" |
| 046-E0217-same | `melody: C4/1^3-3` | E0217 1:13 "a finger change needs two different fingers" |
| 046-E0217-two | `melody: C4/1^4^5` | E0217 1:15 "this note already has a finger", help "to change finger on the note, write `^4-5`" |
| 046-E0217-side | `melody: C4/1^3:up` | E0217 1:16 "`up` is not a side", help "`^3:above` or `^3:below`" |
| 046-E0217-order | `melody: C4^3/1` | E0217 1:11 "the length comes before `^3`", help "`C4/1^3`" |
| 046-E0217-rest | `melody: r/1^3` | E0217 1:12 "a rest cannot have a finger" |
| 046-E0217-tied | `melody: C4/2~ C4/2^2` | E0217 1:19 "this note is held by a tie, so its finger is on the first note", help "to change finger while holding, write `^1-2` there" |
| 046-E0325 | `part vn violin` ⏎ `vn: C4/1^3` | E0325 2:9 "fingering for the violin comes after 1.0", help "`^` works for the piano" |

### 047 fingering in chords (F62)

| Fixture | Input | Marks |
| --- | --- | --- |
| 047a a chord in each hand | `part pno piano` ⏎ `pno.rh: [C4^1 E^3 G^5]/1` ⏎ `pno.lh: [C3^5 G^1]/1` | pno.rh 1: 0 C4 finger=1 above; 0 E4 finger=3 above; 0 G4 finger=5 above. pno.lh 1: 0 C3 finger=5 below; 0 G3 finger=1 below |
| 047b some notes only, then `q` | `melody: [C4^1 E4 G4^5]/2 q` | melody 1: 0 C4 finger=1 above; 0 G4 finger=5 above; nothing at 1/2 |
| 047c a tie inside | `melody: [C4^1~ E4^3]/2 [C4 F4^4]/2` | melody 1: 0 C4 finger=1 above; 0 E4 finger=3 above; 1/2 F4 finger=4 above |
| 047d an ornament on top | `melody: [C4^1 G4^4]/2!prall r/2` | melody 1: 0 C4 finger=1 above; 0 G4 prall above; 0 G4 finger=4 above. Notes: 0 1/2 C4; 0 1/32 G4; 1/32 1/32 A4; 1/16 7/16 G4 |

| Fixture | Input | Diagnostics |
| --- | --- | --- |
| 047-E0217-after | `melody: [C4 E4]/1^3` | E0217 1:18 "a chord's fingers go inside it, one for each note", help "such as `[C4^1 E4^3]`" |
| 047-E0217-let | `let tri = [C4^1 E4]` ⏎ `melody: tri/1` | E0217 1:14 "a chord named with `let` has no fingers", help "write the chord out in the bar to finger it" |

### Changed expectations (approved by this contract)

Each keeps its folder name.

| What | Before | After |
| --- | --- | --- |
| `031b-E0208-ornament` (`C4/1 !tr`) | E0208 "ornaments arrive in 0.8" | E0120 1:14 "`!tr` goes right after its note, with no space", help "`C4/1!tr`" |
| `041-E0104-mark` (`[C4 maj7]/1!sym`) | E0104 "put a space before `!sym`" | valid: the chord C4 E4 G4 B4, 0 to 1, with the name Cmaj7 printed (D1) |
| `042-E0208-fingering` (`C4/1^3`) | E0208 "fingering arrives in 0.8" | valid: 0 1 C4; mark 0 C4 finger=3 above |
| `042-E0208-caret` (`C4/1^`) | E0208 | E0217 1:13 "`^` needs a finger, `^1` to `^5`", help "an accent will be `!accent` (0.9)" |
| `043-E0208-after` (`acciaccatura { D4 } C4/1^3`) | E0208 | valid: 0 1/32 D4; 1/32 31/32 C4; mark 0 C4 finger=3 above |
| `043-E0208-chord` (`[C4^1 E4]/1`) | E0208 | valid: 0 1 C4, E4; mark 0 C4 finger=1 above |
| `043-E0208-bass` (`[C4 maj7 bass E^1]/1`) | E0208 | E0217 1:24 "a named chord has no fingers", help "write the chord's notes out to finger them" |
| Browser test **P7** | requires the 0.7 topics | also requires `trill`, `mordent`, `turn`, `fingering` |
| `tools/oracle.py` | no knowledge of ornaments or fingers | expands the signs it finds in the MusicXML by D3 to D7, working out the neighbours from the printed key and signs; checks `expected.marks` |
| `tools/verify.py` | required browser tests P1 to P5, P7 to P40; 11 selftest checks | P1 to P5 and P7 to P46; the `.selftest` fixture above (12 checks); `expected.marks` |
| `spec/grammar-and-core-ir.md` | ornaments and fingering "arrive in 0.8" | the 0.8 grammar, D1 to D9, invariants 13 and 14, the new codes; the "to settle at Gate A of 0.8" note answered |

### Playground browser tests

| # | Steps | Expected |
| --- | --- | --- |
| P41 | Open All syntax | A 0.8 section above 0.7 with items `trill`, `mordent`, `turn`, `fingering`; each example compiles with no errors |
| P42 | Type `melody: C5/4!tr D5/4!mordent E5/4!prall F5/4!turn` | 4 `g.note`; one trill sign, two mordent signs, one turn sign |
| P43 | Type the 045a text, read the MIDI, then add `ornaments modern` as the first line | First 6 notes of 160 ticks starting with key 74, then 5 notes of 192 ticks starting with key 72 |
| P44 | Type the 046b text | 4 fingering numbers: 3 and 4 above the top staff, 5 and 1 below the bottom staff; the MIDI file equals the one without fingers |
| P45 | Type `melody: C4/1^6` after a good score | One error E0217 at 1:13; the last good score stays |
| P46 | Play `melody: acciaccatura { D5 } C5/2!tr D5/2` with Spotlight on | While the trill plays, the printed C and the word `C5/2!tr` are lit; then the D |

### All syntax for 0.8 (F64)

A section `0.8`, summary "Ornaments and fingering: the signs a keyboard player reads." with four items: `trill` ("Trill": "!tr right after a note is a trill: the note and the one above it, in quick alternation. It starts on the upper note; ornaments modern at the top starts it on the main note.", example `key G major\nmelody: B4/2!tr A4/4 G4/4`), `mordent` ("Mordent and prall": "!mordent dips to the note below and back; !prall goes to the note above and back. The neighbour comes from the key.", example `key G major\nmelody: G4/2!mordent B4/2!prall`), `turn` ("Turn": "!turn plays the note above, the note, the note below, and the note.", example `melody: C5/2!turn G4/2`), `fingering` ("Fingering": "^3 after a note prints a finger number: above the right hand, below the left. In a chord each note has its own, and ^4-5 changes finger. The sound stays the same.", example `part pno piano\npno.rh: C5/4^1 D^2 E^3 F^1\npno.lh: [C3^5 G^1]/1`).

## 7. Done means

F59 to F64 pass `./verify` with evidence; the evaluator's findings are fixed or accepted by Marshall; `VERIFY.md` is written; Marshall completes it at Gate B; the version is set to 0.8.0 in the same commit as their approval, the playground builds to `/v0.8/`, and the tag `v0.8.0` is made when Marshall asks.
