# Version 0.5 contract: piano and chords

**Status:** draft of 2026-12-20, revised the same day after Marshall's answers (a note may be tied to a chord that has its pitch, and the other way round; the octave rule has a name; a SoundFont file is the sound), waiting for Marshall at Gate A. Nothing below is built. Marshall decided on 2026-12-20: 0.5 is built before the tutorial editor T1 (the plan's order is changed to match); `let` is **not** in 0.5 (it moves to 0.6 with named chords); the sound features (SoundFont playback, `zy play`) are the last features of 0.5, after a spike.

**Process:** the same loop as 0.1 to 0.4: a contract approved by Marshall (Gate A), one feature per session checked by `./verify`, an independent evaluation, then `VERIFY.md` and Gate B. Scope: iterations 8 and 9 of the implementation plan (version 0.5). **Gate A approves F37 to F43 in full.** F44 to F46 (the sound) are outlined here and become exact in a Revision 1 that Marshall approves after the spike F43, as `zy render` did in 0.4.

## 1. Goal

A person writes a piano piece. `part pno piano` gives two staves, `pno.rh:` and `pno.lh:`, drawn as a grand staff and played as one instrument. Notes struck together are written as a chord, `[G3 B3 D4]/2.`, drawn on one stem and sounded together; `q` repeats the last chord; a tie can hold some notes of a chord while the others change (`[G3~ B3 D4]`). Each instrument then plays with its own sound, in the playground and from the command line (`zy play`).

The score is unchanged for everything written before 0.5: every existing snapshot, except the ones this contract lists in section 6, stays as it is.

## 2. In scope

- **Piano** (D1 to D3): the instrument `piano`, its two staves `pno.rh` (treble) and `pno.lh` (bass), the grand staff in MusicXML, one MIDI track.
- **Chords** (D4 to D6): `[C4 E4 G4]/2`, carried octaves and lengths, any order, accidentals, one-note chords.
- **`q`** (D7): repeats the last chord.
- **Ties with chords** (D8): per pitch (`[G3~ B3 D4]`) or for the whole chord (`[G3 B3 D4]/2~`), between chords, and between a note and a chord that has its pitch, in either direction.
- **The Core IR** (D9): a `Chord` event, a tie link on notes and chord notes, and invariants 9 and 10.
- **New errors** (D2, D5, D7, D8): `E0314`, `E0315`, `E0110`, `E0111`, `E0112`, `E0504`, `E0317`; a new use of `E0503`.
- **Housekeeping** (D11): the "arrives in" versions that went stale on December 2 are fixed and kept in one table; the README example is fixed; the instrument help lists the piano.
- **Sound** (D12, outline): a spike, then SoundFont playback in the playground and `zy play`.
- The playground's "What's new" gains the 0.5 syntax, with browser tests P22 to P26.

## 3. Out of scope (later versions)

`let` and named constants (0.6, with named chords `[C4 maj7]`); chord symbols printed above the staff (0.6); `!arp` and every mark on a chord (0.9); notes of different lengths in one chord (a second voice, 1.1); the two voices of a hand (1.1); chords across staves; cross-staff beams; pedal (1.1); grace notes (0.7). A chord with two notes on the same staff line and space (`[F#4 F=4]`) is an error for now. Each later construct keeps its clear "arrives in 0.x" error, from the table of D11.

## 4. Decisions needed at Gate A

| # | Decision | Proposal |
| --- | --- | --- |
| D1 | The piano | `part pno piano`. Two staves: `pno.rh` (treble clef) and `pno.lh` (bass clef). The instrument name printed is "Piano"; its sound is General MIDI program 1. `piano` joins `violin`, `flute` and `cello`; the help of `E0305` becomes "use violin, flute, cello or piano". The error `E0302` ("piano needs two staves; two-staff instruments arrive in 0.5") goes |
| D2 | Staff lines of a piano | A line names its staff: `pno.rh:` or `pno.lh:`. Both appear in every block, or the left-out one rests with the hint `H0302` as before (its message names the staff: "block 1 has no line for pno.rh, so pno.rh rests"). A bare `pno:` is **E0314**; a staff that does not exist (`pno.ll:`) is **E0315**. `E0308` (a one-staff part written with a dot) is unchanged. Bars are checked per staff, and both staves must have the same bars (R5 stays: every staff appears in every block) |
| D3 | The piano in the two readings | **Score:** one MusicXML `<part>` with `<staves>2</staves>`, a treble clef on staff 1 and a bass clef on staff 2, each note carrying its `<staff>`, and `<backup>` between the staves of a bar; Verovio draws a grand staff. **Sound:** one MIDI track named `pno`, one channel, program 1, with the notes of both hands. **Checker:** the oracle's MIDI comparison joins the staves of a part (`pno.rh` and `pno.lh` read as `pno`), and its "no note sounds inside a rest" check for a piano compares the notes of the staff that holds the rest (approved change to `tools/oracle.py`) |
| D4 | Chord syntax | `[` pitch pitch … `]` with an optional length written right after the bracket, no space: `[G3 B3 D4]/2.`. A pitch is a note without a length (letter, accidental, octave). `[` and `]` are always their own tokens, even without spaces, so `[C4 E4]` and `[ C4 E4 ]` are the same. A one-pitch chord (`[C4]/1`) is allowed and is a chord. The chord's length carries like a note's: the running length of the line is the last note's, rest's or chord's, and a chord without a written length takes it |
| D5 | Pitches in a chord | A pitch without an octave takes the octave of the pitch **written before it** (`[G3 B D4]` is G3 B3 D4); the first pitch of a chord without an octave takes the line's carried octave. Pitches may be written in any order and are stored **low to high**. A pitch may not carry a length: `E0111`. Accidentals follow the bar rules A2 to A4 per letter and octave, in the order written; the key applies to plain letters. A chord must be closed on its line (`E0110`) and have at least one pitch (`E0112`). **`E0504`:** the same pitch twice, two spellings of one sound (`C#4`, `Db4`), or the same letter and octave with different alterations (`F#4`, `F=4`) in one chord |
| D6 | After a chord; **the running octave** | The language's rule for the octave of a pitch written without one now has a name, **the running octave** (its partner, the length a note takes when it has none, is **the running length**; together they are *carrying*, rule R7). The running octave is the octave of the **last pitch written** on the line, whether that pitch is a note or sits in a chord: the next note's, or the next chord's first pitch's, octave. It starts fresh on every line and a rest never changes it. (The name is a proposal; Marshall may pick another.) The carried-octave leap hint `H0301` compares the previous note's or chord's last pitch with the next note's or chord's first pitch, and never fires inside a chord. A chord is one event for the bar sum: its length counts once |
| D7 | `q` | `q` inside a bar repeats the last chord of the line: the same sounding pitches, with the length written after it (`q/4`) or carried. Signs follow the usual rules for the new position (a repeated F-sharp in a later bar prints its sharp again). `q` can be tied (`q~`). `q` with no chord before it on the line is **E0317** (a single note is not a chord). `q` at the start of a line is read as `q` only inside a bar; a part named `q` still works. Nothing carries across lines or blocks: like the carried octave and length, the last chord starts fresh on every line, so a `q` that is the first chord of its line is `E0317` |
| D8 | Ties with chords | `~` directly after a pitch inside the chord (`[G3~ B3 D4]`) ties that pitch to the same pitch of the **next** event on the staff (after any number of `\|`). `~` directly after the chord's length (`[G3 B3 D4]/2~`) ties every pitch. The next event may be a chord or a single note, and a single note may be tied to a chord (`C4/2~ [C4 E4]/2`): the tie joins the pitches that both have. Every tied pitch must be in the next event, or it is **E0503** (a tied pitch the next chord or note does not have, naming it; the pitch of a note that differs from the pitch it is tied to keeps the 0.4 message), and nothing may come between (**E0313** at a rest, `R` or the end). The sign rules of A4 apply per pitch: the joined pitch keeps its alteration and prints no sign; a later plain note of that letter and octave gets the reminder. Misplaced `~` inside a chord is `E0109` as for notes |
| D9 | The Core IR | A new event `Chord { notes: Vec<ChordNote>, written: Duration }` with `ChordNote { pitch: Pitch, tie_next: bool }`; `tie_next` means the pitch is tied to the same pitch of the next event. A `Note` gains the same flag, `tie_next: bool` (left out of the JSON when false, so no existing IR snapshot changes): its last piece is tied to the next event, which is a chord or a note with that pitch. A tied note is still one event with `tied` pieces when the next event is a note, as in 0.4. **Invariant 9:** a chord has at least one note, and its pitches are in strictly rising order of MIDI key, with no two of the same letter and octave. **Invariant 10:** a note or chord note with `tie_next` is followed, with no gap, by an event (a note or a chord) that contains the same pitch (letter, alteration, octave). Event length: the chord's `written` length. A chord lies in one bar, as a note does (invariant 2) |
| D10 | Chords in the two readings | **Score:** MusicXML writes the lowest pitch as a note and every other pitch as a note with `<chord/>`, each with its own accidental, `<tie>` and `<tied>`; the joined pitch of a tie prints no sign. **Sound:** one MIDI note per pitch, all starting together; the notes of a tie are one MIDI note of the total length (the writer follows the `tie_next` links, between chords, between a note and a chord, and through a note's own pieces). **Checker:** the oracle's MusicXML reader expands music21's chords into notes and joins tied pitches as it joins tied notes; `expected.notes` lists a chord's pitches low to high, one row each |
| D11 | Housekeeping | One table in `crates/zhiyin` holds every "arrives in 0.x" version. Corrections: grace notes 0.7, ornaments 0.8, marks and slurs 0.9, tempo changes 0.9 (these four went stale on 2026-12-02 when 0.5 was split); chords and two-staff instruments no longer arrive. The `011-E0208` fixture, which tests chords, becomes a test of grace notes. `009b-piano-later` becomes a working piano fixture. The README example `mel: C4/4 D E F` becomes `melody: C4/4 D E F` |
| D12 | Sound (outline) | **F43, the spike**, delivers `loops/0.5/SPIKE.md` and a question for Marshall, with no change to the product: can RustySynth run in the browser as WebAssembly; which General MIDI SoundFont file (Marshall agreed on 2026-12-20 that the sound comes from a SoundFont file), its licence, its size and where it is hosted; which audio-output library `zy play` uses on macOS, Linux and Windows and how that is tested without speakers; how a test hears "sound and silence in the right places" without a person (the proposal: render the MIDI file with the synth to samples and compare loudness in windows around each note and rest). **F44** (SoundFont playback in the playground, one sound per instrument, the simple tone gone) and **F45** (`zy play`) are built from the Revision 1 of this contract that Marshall approves after the spike. If the spike finds RustySynth unusable, F44 and F45 stop and Marshall decides |
| D13 | Approval scope | Approving this contract also approves: the changed expectations and snapshots of section 6 ("Changed expectations"); the spec edits (grammar for chords and `q`, rules R12 and R13, the `Chord` event and invariants 9 and 10, the 0.5 row, the new codes, the "arrives in" table); the `tools/oracle.py` changes of D3 and D10; and `tools/verify.py` requiring browser tests P1 to P5 and P7 to P26. Nothing else protected changes |

## 5. Features

| ID | Feature | Fixtures | Depends on |
| --- | --- | --- | --- |
| F37 | Piano and two staves (D1 to D3): the instrument, `pno.rh` and `pno.lh`, `E0314`, `E0315`, the grand staff in MusicXML, one MIDI track, the oracle's staff joining | `026a`, `026b`, `026c`, `026d`, `026e` | none |
| F38 | Chords (D4 to D6, D9, D10): the syntax, carried octave and length, any order, accidentals and keys in chords, the `Chord` event and invariants 9 and 10, MusicXML chords, MIDI notes, the oracle expanding chords; `E0208` for chords goes | `027a` to `027h` | F37 |
| F39 | Chord errors and the style test (D5): `E0110`, `E0111`, `E0112`, `E0504`, and the new message-style test file | `028-E0110`, `028-E0111`, `028-E0112`, `028-E0504-repeat`, `028-E0504-sound`, `028-E0504-line` | F38 |
| F40 | `q` (D7) and its error `E0317` | `030a`, `030b`, `030c`, `030-E0317-first`, `030-E0317-note` | F38 |
| F41 | Ties with chords (D8): per pitch, the whole chord, between a note and a chord, signs through them, `E0503` for a missing pitch, `E0313` | `029a` to `029j` | F38 |
| F42 | Housekeeping (D11): the "arrives in" table and the four version fixes, `009b` and `011-E0208` re-pointed, the README, the `E0305` help | `031a`, `031b`, `031c`, `031d`, `031e`, the changed expectations of section 6 | F41 |
| F43 | The sound spike (D12): `SPIKE.md` and a question; no product change | none (a report) | F42 |
| F44 | SoundFont playback in the playground (outline, D12) | exact in Revision 1 | F43 and Marshall's answer |
| F45 | `zy play` (outline, D12) | exact in Revision 1 | F44 |
| F46 | Playground: "What's new" for 0.5; browser tests P22 to P26 (and the sound's tests from Revision 1); `tools/verify.py` requires P1 to P5 and P7 to P26; P7 requires the 0.5 topics | P22 to P26 | F42 |

`./verify` layers 1 to 10 apply as before. Fixtures `026` to `031` are checked by layers 2 to 6, 9 and 10 and rendered by layer 7. The **look** of a grand staff and of a chord (stems, accidentals beside a chord, ties on a chord, braces) is checked by the approved snapshots and by looking in the playground (`VERIFY.md`).

## 6. Expected results (to be approved)

Rows are `bar`, `start` (a whole note is 1), `length`, `pitch`, MIDI key, as in 0.4. A chord's rows are listed low to high. Every compiling fixture here has no diagnostics unless stated.

### 026 the piano

**026a-piano-two-hands** `part pno piano` ⏎ `pno.rh: C5/1` ⏎ `pno.lh: C3/1`.

| staff | bar | start | length | pitch | MIDI |
| --- | --- | --- | --- | --- | --- |
| pno.rh | 1 | 0 | 1 | C5 | 72 |
| pno.lh | 1 | 0 | 1 | C3 | 48 |

One MusicXML part, two staves; one MIDI track `pno` with both notes at tick 0, length 3840; `end 3840`.

**026b-piano-left-hand-only** `part pno piano` ⏎ `block 1 {` ⏎ `  pno.lh: C3/1` ⏎ `}`. Notes: `pno.lh`, 1, 0, 1, C3. `expected.rests`: `pno.rh`, 1, 0, 1, fullbar. One hint **H0302** at 2:1: message "block 1 has no line for pno.rh, so pno.rh rests", help "write `pno.rh: R` to rest on purpose".

**026c-piano-no-such-staff** `part pno piano` ⏎ `pno.rh: C4/1` ⏎ `pno.ll: C3/1`. One error **E0315** at 3:1: message "`pno.ll` is not a staff of the piano", help "use `pno.rh` or `pno.lh`".

**026d-piano-bare-name** `part pno piano` ⏎ `pno: C4/1`. One error **E0314** at 2:1: message "`pno` is a piano with two staves, so its line names one of them", help "write `pno.rh:` for the right hand or `pno.lh:` for the left".

**026e-piano-two-bars** `time 3/4` ⏎ `part pno piano` ⏎ `block 1..2 {` ⏎ `  pno.rh: E5/4 D C | C/2.` ⏎ `  pno.lh: C3/2. | G2/2.` ⏎ `}`.

| staff | bar | start | length | pitch | MIDI |
| --- | --- | --- | --- | --- | --- |
| pno.rh | 1 | 0 | 1/4 | E5 | 76 |
| pno.rh | 1 | 1/4 | 1/4 | D5 | 74 |
| pno.rh | 1 | 1/2 | 1/4 | C5 | 72 |
| pno.rh | 2 | 3/4 | 3/4 | C5 | 72 |
| pno.lh | 1 | 0 | 3/4 | C3 | 48 |
| pno.lh | 2 | 3/4 | 3/4 | G2 | 43 |

### 027 chords

**027a-chord-triad** `melody: [C4 E4 G4]/1`. Rows (bar 1, start 0, length 1): C4 (60), E4 (64), G4 (67). One chord event; three MIDI notes at tick 0.

**027b-chord-carried-octave** `melody: [G3 B D4]/2. E/4`. The B takes the octave of the pitch before it (G3, so B3); the E takes the octave of the last pitch written, D4, so E4. Rows: G3 (1, 0, 3/4), B3 (1, 0, 3/4), D4 (1, 0, 3/4), E4 (1, 3/4, 1/4).

**027c-chord-any-order** `melody: [E4 C4 G4]/1`. Stored low to high: rows C4, E4, G4 (each 1, 0, 1). The first pitch of the line states its octave; the others state theirs.

**027d-chord-length-carries** `melody: [C4 E]/4 [D F] [E G] [F A]`. Every chord is a quarter; the first pitch of a later chord takes the octave of the last pitch written in the chord before (E4). Rows: C4, E4 (1, 0, 1/4); D4, F4 (1, 1/4, 1/4); E4, G4 (1, 1/2, 1/4); F4, A4 (1, 3/4, 1/4).

**027e-chords-notes-rests** `melody: C4/4 [E4 G4] r [C5 E5]`. Rows: C4 (1, 0, 1/4); E4, G4 (1, 1/4, 1/4); C5, E5 (1, 3/4, 1/4). `expected.rests`: melody, 1, 1/2, 1/4, normal.

**027f-chord-accidentals** `melody: [F#4 A4]/2 [F=4 C5]/2`. Rows: F#4, A4 (1, 0, 1/2); F4, C5 (1, 1/2, 1/2). Printed signs: a sharp on the first F; a natural on the second F; none on A4 or C5.

**027g-chord-in-key** `key G major` ⏎ `melody: [D4 F A]/1`. The plain F is F-sharp: rows D4, F#4, A4 (each 1, 0, 1), no signs printed.

**027h-one-note-chord** `melody: [C4]/1`. Rows: C4 (1, 0, 1). (The IR holds a chord of one note, not a note.)

### 028 chord errors (each gives exactly the one diagnostic shown)

| Fixture | Input | Diagnostic | Message | Help |
| --- | --- | --- | --- | --- |
| 028-E0110 | `melody: [C4 E4 G4` | E0110 1:9 | the chord opened here is not closed | write `]` after the last pitch, such as `G4]` |
| 028-E0111 | `melody: [C4/4 E4]/4 D E F` | E0111 1:10 | `C4/4` has a length, but a chord has one length, after the `]` | write the length once, after the `]`, such as `[C4 E4]/4` |
| 028-E0112 | `melody: []/1` | E0112 1:9 | a chord needs at least one note | write the notes between the brackets, such as `[C4 E4 G4]` |
| 028-E0504-repeat | `melody: [C4 E4 C4]/1` | E0504 1:16 | `C4` is written twice in one chord | write it once |
| 028-E0504-sound | `melody: [C#4 Db4]/1` | E0504 1:14 | `Db4` sounds the same as the `C#4` in this chord | write the note once |
| 028-E0504-line | `melody: [F#4 F=4]/1` | E0504 1:14 | `F=4` is on the same line or space as the `F#4` in this chord | a chord holds one note on each line or space; remove one |

After `E0111` the pitch is read without its length, so no bar-length error follows; after `E0110` the chord is read as closed at the end of the line and `E0504`'s position is the second occurrence. (Both confirmed at implementation.)

### 030 `q`

**030a-q-repeats** `melody: [C4 E4 G4]/4 q q q`. Four chords of C4, E4, G4, each a quarter: rows (1, 0, 1/4), (1, 1/4, 1/4), (1, 1/2, 1/4), (1, 3/4, 1/4) for each of the three pitches.

**030b-q-new-length** `melody: [C4 E4 G4]/2 q/4 q`. Chords: (1, 0, 1/2); (1, 1/2, 1/4); (1, 3/4, 1/4), each with C4, E4, G4.

**030c-q-signs** `melody: [F#4 A4]/2 q/2 | q/1`. Rows: F#4, A4 (1, 0, 1/2); F#4, A4 (1, 1/2, 1/2); F#4, A4 (2, 1, 1). Printed signs: a sharp on the first F; none on the second F (the sharp holds to the barline); a **sharp again** on the F of bar 2.

| Fixture | Input | Diagnostic | Message | Help |
| --- | --- | --- | --- | --- |
| 030-E0317-first | `melody: q/1` | E0317 1:9 | `q` repeats the chord before it, and there is none | write the chord first, such as `[C4 E4 G4]/1` |
| 030-E0317-note | `melody: C4/4 q D E F` | E0317 1:14 | `q` repeats the chord before it, and there is none | write the chord first, such as `[C4 E4 G4]/1` |

### 029 ties with chords

**029a-chord-tie-whole** `melody: [C4 E4 G4]/2~ [C4 E4 G4]/2`. Rows: C4, E4, G4, each (1, 0, 1): three sounds of a whole note. Three ties are drawn.

**029b-chord-tie-one-pitch** `melody: [C4~ E4 G4]/2 [C4 F4 A4]/2`. Rows: C4 (1, 0, 1); E4 (1, 0, 1/2); G4 (1, 0, 1/2); F4 (1, 1/2, 1/2); A4 (1, 1/2, 1/2). One tie is drawn.

**029c-chord-tie-across-barline** `time 3/4` ⏎ `melody: [C4~ G4]/2. \| [C4 E4]/2.`. Rows: C4 (1, 0, 3/2); G4 (1, 0, 3/4); E4 (2, 3/4, 3/4).

**029d-chord-sign-carried** `melody: [F#4~ A4]/1 \| [F4 A4]/1`. The plain F in bar 2 joins the tied F-sharp: rows F#4 (1, 0, 2), A4 (1, 0, 1), A4 (2, 1, 1). A sharp is printed in bar 1 only; no sign on bar 2's F.

**029f-note-to-chord** `melody: C4/2~ [C4 E4]/2`. The note is tied to the chord's C4: rows C4 (1, 0, 1), E4 (1, 1/2, 1/2). One tie is drawn; the C4 sounds as one note of a whole note.

**029g-chord-to-note** `melody: [C4~ E4]/2 C4/2`. Rows: C4 (1, 0, 1); E4 (1, 0, 1/2). One tie is drawn.

| Fixture | Input | Diagnostic | Message | Help |
| --- | --- | --- | --- | --- |
| 029e-E0503-missing | `melody: [C4~ E4]/2 [D4 E4]/2` | E0503 1:20 | `C4` is tied, but the next chord has no `C4` | tie only notes the next chord repeats, or remove the `~` |
| 029h-E0313-chord-end | `melody: [C4 E4]/2~ r/2` | E0313 1:18 | the tie after `[C4 E4]/2` has no note to join | remove the `~`, or write the chord it joins |
| 029i-E0503-note-chord | `melody: C4/2~ [D4 E4]/2` | E0503 1:15 | `C4` is tied, but the next chord has no `C4` | tie only notes the next chord repeats, or remove the `~` |
| 029j-E0503-chord-note | `melody: [C4~ E4]/2 D4/2` | E0503 1:20 | `D4` is not the same pitch as the `C4` it is tied to | tie notes of one pitch, or remove the `~` to play two notes |

### 031 version numbers and the piano's help (housekeeping)

| Fixture | Input | Diagnostic | Message | Help |
| --- | --- | --- | --- | --- |
| 031a-E0208-grace | `melody: grace C4/1` | E0208 1:9 | grace notes arrive in 0.7 | (none) |
| 031b-E0208-ornament | `melody: C4/1 !tr` | E0208 1:14 | ornaments arrive in 0.8 | (none) |
| 031c-E0208-mark | `melody: C4/1 !p` | E0208 1:14 | marks and slurs arrive in 0.9 | (none) |
| 031d-E0208-slur | `melody: (C4/2 D)` | E0208 1:9 | marks and slurs arrive in 0.9 | (none) |
| 031e-E0305-piano | `part vc tuba` | E0305 1:9 | `tuba` is not an instrument Zhiyin knows | use violin, flute, cello or piano |

(031a to 031d: positions and the absence of a second diagnostic are confirmed at implementation.)

### Changed expectations (approved by this contract, D11 and D13)

| Fixture | Before | After |
| --- | --- | --- |
| 011-E0208 | `melody: [C4]/1` gives "chords arrive in 0.5" at 1:9 | the source becomes `melody: grace C4/1` and expects E0208 1:9 "grace notes arrive in 0.7" (the same expectation as 031a, which is then a duplicate and is left out) |
| 009b-piano-later | `part pno piano` ⏎ `pno.rh: C4/1` gives E0302 "piano needs two staves…" | renamed `009b-piano-two-hands-later`: the source is the one of `026a`'s hands (`part pno piano` ⏎ `pno.rh: C4/1` ⏎ `pno.lh: C3/1`) and compiles; the E0302 expectation is removed |
| 011-E0203-tempo | help "tempo changes arrive in 0.8" | "tempo changes arrive in 0.9" |
| 011-E0305 | help "use violin, flute or cello" | "use violin, flute, cello or piano" |

The IR, MusicXML, MIDI and diagnostics snapshots of those fixtures change with them. No other existing snapshot changes.

### Playground browser tests

| # | Steps | Expected |
| --- | --- | --- |
| P22 | Type `part pno piano` ⏎ `pno.rh: E5/4 D C D \| E E E/2` ⏎ `pno.lh: C3/2 G2 \| C3/1` | The score draws two staves and 10 notes (a grand staff; the implementer records Verovio's marker for the brace in `progress.md`). The MIDI, read with the playground's reader, has 10 notes; two notes start at 0, C3 (key 48) and E5 (key 76) |
| P23 | Type `melody: [C4 E4 G4]/2 [D4 F4 A4]/2` | The score draws 6 notes on 2 stems (Verovio's `g.chord`). The MIDI has 6 notes: three start at 0 and three at 1.0 second |
| P24 | Type `melody: [C4 E4 G4]/4 q q q` | The score draws 4 chords (12 notes). The MIDI has 12 notes, in four groups of three starting at 0, 0.5, 1.0 and 1.5 seconds |
| P25 | Type `melody: [C4~ E4]/2 [C4 F4]/2` | The score draws 4 notes and one tie. The MIDI has 3 notes: C4 at 0 for 2.0 seconds, E4 at 0 for 1.0, F4 at 1.0 for 1.0 |
| P26 | Type `melody: [C4 C4]/1` | The problems panel lists one item with code E0504 and severity error; the last good score stays on screen |

`./verify` layer 8 requires its browser tests by name. The list changes from P1–P5 and P7–P21 to P1–P5 and P7–P26 (approved here, made in F46). The sound's tests join in Revision 1.

### "What's new" for 0.5 (F46)

The 0.5 entry has four items, each with an example that compiles with no error (P7 checks that, and requires the topics below):

| Topic | Example |
| --- | --- |
| `piano` | `part pno piano` ⏎ `pno.rh: C5/2 E5` ⏎ `pno.lh: C3/1` |
| `chord` | `melody: [C4 E4 G4]/2 [D4 F4 A4]/2` |
| `chord-q` | `melody: [C4 E4 G4]/4 q q q` |
| `chord-tie` | `melody: [C4~ E4]/2 [C4 F4]/2` |

## 7. Done means

All ten built features (F37 to F46) pass `./verify` with evidence; the evaluator's findings are fixed or accepted by Marshall; `VERIFY.md` is written; Marshall completes it at Gate B; the version is set to 0.5.0 in the same commit as his approval, the playground builds to `/v0.5/`, and the tag `v0.5.0` is made only when Marshall asks.
