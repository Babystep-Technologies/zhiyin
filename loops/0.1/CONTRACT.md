# Version 0.1 contract: notes, bars and the playground

**Status:** approved by Marshall at Gate A on 2026-11-29.
**Process:** `zhiyin-studio/loops/LOOP-DESIGN.md` (approved 2026-11-29).

## 1. Goal

A person opens the playground, types a short melody, sees it engraved and hears it play. Behind the page, one `compile(source)` turns Zhiyin text into MusicXML, MIDI and diagnostics, and every result is checked by the nine-layer `./verify`.

## 2. In scope

- Notes with capital letters A–G, accidentals `#` `##` `b` `bb` `=`, octaves 0–9, lengths `/1` to `/64` with up to two dots.
- Carrying of octave and length within a staff line (syntactic sugar), reset at each line; the first note of a line states both.
- Bars separated by `|`; the bar-length check.
- Header items `title`, `time`, `tempo`, `part` (one-staff instruments only), with defaults 4/4 and tempo 120.
- The default part `melody` (one treble staff) when no `part` line is written.
- Blocks with optional bar ranges, and top-level staff lines (decision D1).
- Accidental rules A2 and A3 without a key signature: a written accidental lasts to the barline, for the same letter, octave and staff (decision D2).
- Diagnostics as data, with the codes and messages in section 6.
- `compile(source)` for the command line and WebAssembly.
- The playground: editor, live score, error panel, playback, share links, feedback button, "what's new".

## 3. Out of scope (later versions)

Key signatures and key scopes (0.2); courtesy accidentals (0.2); rests (0.3); ties (0.4); chords and two-staff instruments such as piano (0.5); grace notes (0.6); ornaments (0.7); all marks, dynamics and tempo changes (0.8). Each produces a clear "arrives in 0.x" error, not a generic syntax error.

## 4. Decisions needed at Gate A

| # | Decision | Proposal |
| --- | --- | --- |
| D1 | The one-line piece `melody: C4/4 D E F` has no `block`, but the grammar only allows staff lines inside blocks | Amend the grammar: a file may have top-level staff lines, which form one implicit block, *or* explicit blocks, not both |
| D2 | Accidentals without a key | Apply rules A2 and A3 in full now, so their meaning never changes later; print required signs (P1) and no repeated signs (P2); courtesy signs wait for 0.2 |
| D3 | Iteration 4 (several bars, time signature) | Pull it into 0.1: the playground is not useful for one bar |
| D4 | Instruments in 0.1 | Default `melody` (treble), `violin` and `flute` (treble), `cello` (bass). `piano` gives "two-staff instruments arrive in 0.5" |
| D5 | MIDI resolution | 960 ticks per quarter note; tempo 120 is 500,000 microseconds per quarter |
| D6 | Diagnostic codes and messages | As listed in section 6 |
| D7 | Playground playback | A plain Web Audio tone for every part; each part's General MIDI instrument is written into the MIDI file; per-instrument sounds in the playground come later |

**Gate A answers (2026-11-29):** D1 approved (grammar amended). D2 approved: with no `key` line the piece is in C major, with no key signature, and the barline rule applies in full. D3 approved. D4 approved, with the default part named `melody`. D5 approved: 960 ticks per quarter. D6 approved. D7: option (a), a plain browser tone for every part in 0.1; the MIDI file carries each part's General MIDI instrument (violin, flute, cello; the default `melody` part uses program 1, acoustic grand piano); distinct instrument sounds in the playground are tracked for a later version.

## 5. Features

| ID | Feature | Fixtures | Depends on |
| --- | --- | --- | --- |
| F01 | Harness: Rust workspace, `./verify` with layers 1–6 and 9, CI, hooks; one hard-coded bar through every layer | `000-harness` | — |
| F02 | Harness self-test: a wrong expected note fails layer 5; editing an approved expectation is blocked; Verovio layer 7 renders | `000-harness-broken` (kept out of the normal run) | F01 |
| F03 | One note from source through `compile`: `melody: C4/1` | `001-one-note` | F02 |
| F04 | Accidentals and the barline rule without a key | `002-accidentals`, `002b-other-octave`, `002c-barline-cancels` | F07 |
| F05 | Lexical errors: lowercase note, unknown letter, bad length | `003a`, `003b`, `003c` | F03 |
| F06 | Lengths and dots | `004-lengths`, `004b-double-dot` | F07 |
| F07 | Carrying, reset, first-note rule, leap hint | `005-carry`, `005c-first-note`, `005d-leap-hint` | F03 |
| F08 | Bar-length check | `006a-bar-short`, `006b-bar-long` | F07 |
| F09 | Several bars, `time` and `tempo` | `007-bars-3-4` | F08 |
| F10 | Header defaults, default part, one-staff parts | `008-one-line`, `009a-cello`, `009b-piano-later` | F09 |
| F11 | Blocks and bar ranges | `010a-blocks`, `010b-range-mismatch`, `010c-gap`, `005b-carry-reset` | F10 |
| F16 | Every error has a code (Q4); the `title` header | the `011-*` fixtures in section 6 | F11 |
| F12 | `compile` in WebAssembly, callable from JavaScript | Node test over all fixtures above | F16 |
| F13 | Playground: editor, live score, error panel, keeps last good score | Browser test P1–P3 | F12 |
| F14 | Playground: playback | Browser test P4 | F13 |
| F15 | Playground: share links, feedback button, "what's new" | Browser tests P5–P7 | F13 |
| F17 | Evaluation fixes (Q10) | the `012-*` fixtures in section 6; browser tests P8–P10 | F15 |

**Order changes (2026-11-29, approved by Marshall):** F04 and F06 depend on F07, which depends on F03, because their fixtures use carried octaves and lengths (Q1, Q2). `005b-carry-reset` moved from F07 to F11 because it is written with blocks. The build order is F07, F06, F04, F08, F09, F10, F11.

The Verovio browser spike runs alongside F01–F02 and must succeed before F13 starts.

## 6. Expected results (to be approved)

Times and lengths are fractions of a whole note. MIDI note numbers use C4 = 60. Every fixture also gets snapshots, which are reviewed at Gate B rather than here.

### 001-one-note
```
melody: C4/1
```
| staff | bar | start | length | pitch | MIDI | printed sign |
| --- | --- | --- | --- | --- | --- | --- |
| melody | 1 | 0 | 1 | C4 | 60 | — |

Score: treble clef, 4/4, one whole note. MIDI tempo 500,000.

### 002-accidentals
```
melody: F#4/4 F G Bb3/8 B
```
| bar | start | length | pitch | MIDI | printed sign |
| --- | --- | --- | --- | --- | --- |
| 1 | 0 | 1/4 | F#4 | 66 | sharp |
| 1 | 1/4 | 1/4 | F#4 | 66 | — (sharp still in force) |
| 1 | 1/2 | 1/4 | G4 | 67 | — |
| 1 | 3/4 | 1/8 | Bb3 | 58 | flat |
| 1 | 7/8 | 1/8 | Bb3 | 58 | — (flat still in force) |

### 002b-other-octave
```
melody: F#4/4 F5 F4 F=
```
| bar | start | length | pitch | MIDI | printed sign |
| --- | --- | --- | --- | --- | --- |
| 1 | 0 | 1/4 | F#4 | 66 | sharp |
| 1 | 1/4 | 1/4 | F5 | 77 | — (another octave; a courtesy sign arrives in 0.2) |
| 1 | 1/2 | 1/4 | F#4 | 66 | — |
| 1 | 3/4 | 1/4 | F4 | 65 | natural |

### 002c-barline-cancels
```
melody: F#4/2 F | F/1
```
| bar | start | length | pitch | MIDI | printed sign |
| --- | --- | --- | --- | --- | --- |
| 1 | 0 | 1/2 | F#4 | 66 | sharp |
| 1 | 1/2 | 1/2 | F#4 | 66 | — |
| 2 | 1 | 1 | F4 | 65 | — |

### 003 lexical errors (no output, diagnostics only)
| Fixture | Source | Code | Position | Message | Help |
| --- | --- | --- | --- | --- | --- |
| 003a | `melody: bb4/4 C5 D5 E5` | E0101 | 1:9 | notes use capital letters | write Bb4 (B-flat) |
| 003b | `melody: H4/1` | E0102 | 1:9 | `H` is not a note letter | in German notation H means B; Zhiyin uses A to G |
| 003c | `melody: C4/3` | E0103 | 1:11 | `/3` is not a note length | lengths are 1, 2, 4, 8, 16, 32 or 64; tuplets arrive in 1.1 |

### 004-lengths
```
melody: C4/2. D/8 E/16 F/16
```
| bar | start | length | pitch | MIDI |
| --- | --- | --- | --- | --- |
| 1 | 0 | 3/4 | C4 | 60 |
| 1 | 3/4 | 1/8 | D4 | 62 |
| 1 | 7/8 | 1/16 | E4 | 64 |
| 1 | 15/16 | 1/16 | F4 | 65 |

### 004b-double-dot
```
melody: C4/4.. D/16 E/2
```
| bar | start | length | pitch | MIDI |
| --- | --- | --- | --- | --- |
| 1 | 0 | 7/16 | C4 | 60 |
| 1 | 7/16 | 1/16 | D4 | 62 |
| 1 | 1/2 | 1/2 | E4 | 64 |

### 005-carry
```
melody: G4/8 A B C5 D E F G
```
Eight eighth notes starting at 0, 1/8, … 7/8: G4 67, A4 69, B4 71, C5 72, D5 74, E5 76, F5 77, G5 79.

### 005b-carry-reset
```
block 1 {
  melody: C5/2 D
}
block 2 {
  melody: E5/2 F
}
```
| bar | start | length | pitch | MIDI |
| --- | --- | --- | --- | --- |
| 1 | 0 | 1/2 | C5 | 72 |
| 1 | 1/2 | 1/2 | D5 | 74 |
| 2 | 1 | 1/2 | E5 | 76 |
| 2 | 3/2 | 1/2 | F5 | 77 |

### 005c-first-note (error)
`melody: C/4 D E F` → E0301 at 1:9, "the first note of a staff line needs an octave and a length".

### 005d-leap-hint (compiles, with a hint)
`melody: B4/2 C` → B4 (71) at 0, C4 (60) at 1/2, both 1/2; hint H0301 at 1:14, "the carried octave makes C4, a seventh below B4", help "write C5 for the step up".

### 006 bar check (errors)
| Fixture | Source | Code | Position | Message |
| --- | --- | --- | --- | --- |
| 006a | `melody: C4/4 D E \| F G A B` | E0401 | 1:9 (the short bar's first note) | bar 1 of melody lasts 3/4; 4/4 needs 1/4 more |
| 006b | `melody: C4/4 D E F G` | E0402 | 1:20 (`G`, the first note past the barline) | bar 1 of melody lasts 5/4; 4/4 is 1/4 shorter |

### 007-bars-3-4 (the Minuet in G's opening melody)
```
time 3/4
tempo 100
melody: D5/4 G4/8 A B C5 | D5/4 G4 G
```
| bar | start | length | pitch | MIDI |
| --- | --- | --- | --- | --- |
| 1 | 0 | 1/4 | D5 | 74 |
| 1 | 1/4 | 1/8 | G4 | 67 |
| 1 | 3/8 | 1/8 | A4 | 69 |
| 1 | 1/2 | 1/8 | B4 | 71 |
| 1 | 5/8 | 1/8 | C5 | 72 |
| 2 | 3/4 | 1/4 | D5 | 74 |
| 2 | 1 | 1/4 | G4 | 67 |
| 2 | 5/4 | 1/4 | G4 | 67 |

Score: time signature 3/4. MIDI tempo 600,000.

### 008-one-line
`melody: C4/4 D E F` → C4 60, D4 62, E4 64, F4 65, quarters at 0, 1/4, 1/2, 3/4. Defaults: 4/4, tempo 120, treble clef.

### 009 parts
| Fixture | Source | Expected |
| --- | --- | --- |
| 009a | `part vc cello` then `vc: C3/1` | One whole note C3 (48), bass clef, part named "Cello", MIDI program 43 (cello) |
| 009b | `part pno piano` then `pno.rh: C4/1` | E0302 at 1:10 (`piano`) "piano needs two staves; two-staff instruments arrive in 0.5" |

### 010 blocks
| Fixture | Source | Expected |
| --- | --- | --- |
| 010a | `block 1..2 { melody: C4/1 \| D4/1 }` then `block 3 { melody: E4/1 }` (one staff line per block, on its own line) | C4 bar 1, D4 bar 2, E4 bar 3, whole notes; MIDI 60, 62, 64 |
| 010b | `block 1..3 { melody: C4/1 }` (staff line on its own line, as in 010a) | E0303 at 1:7 (`1..3`) "block 1..3 has 3 bars; melody has 1" |
| 010c | `block 2 { melody: C4/1 }` as the first block (staff line on its own line, as in 010a) | E0304 at 1:7 (`2`) "this block starts at bar 2; the piece starts at bar 1" |

Error fixtures that give no help line have none. Positions for 006a, 006b, 009b, 010b and 010c were added on 2026-11-29 (Q3, approved by Marshall).

### 011 error codes (Q4, approved by Marshall on 2026-11-30)

Every error a user can cause has a code, in the ranges E01 lexical, E02 syntax, E03 names and structure, E04 bar lengths, E05 pitch. `E0000` means only an internal error (a compiler bug): message `internal error: …`, help "this is a bug in Zhiyin; please report it with the source that caused it". A code never changes meaning and is never reused. No compiler message says "arrives in feature" once F16 passes; a unit test checks it. Each fixture below has exactly this one diagnostic; "⏎" separates lines of `input.zy`.

| Fixture | Source | Code | Position | Message | Help |
| --- | --- | --- | --- | --- | --- |
| 011-E0104 | `melody: C4x/4` | E0104 | 1:9 | `C4x/4` is not a note | a note is a letter, then an accidental, an octave and a length, such as Bb4/8 |
| 011-E0105 | `melody: C4/1 %` | E0105 | 1:14 | `%` is not a note, a name or a number | — |
| 011-E0201 | `melody: C4/1` ⏎ `tempo 90` | E0201 | 2:1 | header lines come before the music | move this line above the first staff line |
| 011-E0202-time | `time 4` ⏎ `melody: C4/1` | E0202 | 1:1 | `time` needs a time signature | write it as a fraction, such as `time 3/4` |
| 011-E0202-tempo | `tempo 3/4` ⏎ `melody: C4/1` | E0202 | 1:1 | `tempo` needs a number | write quarter notes per minute, such as `tempo 100` |
| 011-E0202-part | `part vc` ⏎ `vc: C3/1` | E0202 | 1:1 | `part` needs a name and an instrument | such as `part vc cello` |
| 011-E0202-title | `title Minuet` ⏎ `melody: C4/1` | E0202 | 1:1 | `title` needs a string | such as `title "Minuet in G"` |
| 011-E0203-tempo | `tempo 90` ⏎ `tempo 100` ⏎ `melody: C4/1` | E0203 | 2:1 | the tempo is already set | tempo changes arrive in 0.8 |
| 011-E0203-time | `time 3/4` ⏎ `time 2/4` ⏎ `melody: C4/2.` | E0203 | 2:1 | the time signature is already set | — |
| 011-E0203-title | `title "A"` ⏎ `title "B"` ⏎ `melody: C4/1` | E0203 | 2:1 | the title is already set | — |
| 011-E0204 | `time 3/5` ⏎ `melody: C4/1` | E0204 | 1:6 | `3/5` is not a time signature | write 1 to 64 beats of 1, 2, 4, 8, 16, 32 or 64 |
| 011-E0205 | `tempo 3` ⏎ `melody: C4/1` | E0205 | 1:7 | tempo 3 is out of range | write 4 to 999 quarter notes per minute |
| 011-E0206 | `melody: C4/2 hello` | E0206 | 1:14 | `hello` is not a note | notes start with a capital letter A to G |
| 011-E0207 | `C4/1` | E0207 | 1:1 | a line starts with a header item, `block` or a staff name | such as `melody: C4/4 D E F` |
| 011-E0208 | `melody: C4/2 r/2` | E0208 | 1:14 | rests arrive in 0.3 | — |
| 011-E0209-open | `block 1` ⏎ `  melody: C4/1` ⏎ `}` | E0209 | 1:1 | `block` needs `{` at the end of its line | such as `block 1..2 {` |
| 011-E0209-close | `block 1 {` ⏎ `  melody: C4/1` | E0209 | 1:1 | this block has no closing `}` | end the block with `}` on its own line |
| 011-E0209-after | `block 1 {` ⏎ `  melody: C4/1` ⏎ `} x` | E0209 | 3:3 | a block's closing `}` ends its line | — |
| 011-E0209-inside | `block 1 {` ⏎ `  C4/1` ⏎ `}` | E0209 | 2:3 | inside a block, each line is a staff line | such as `melody: C4/1` |
| 011-E0305 | `part tb tuba` ⏎ `tb: C3/1` | E0305 | 1:9 | `tuba` is not an instrument in 0.1 | use violin, flute or cello |
| 011-E0306 | `part vc cello` ⏎ `part vc cello` ⏎ `vc: C3/1` | E0306 | 2:6 | part `vc` is already declared | — |
| 011-E0307 | `part vc cello` ⏎ `vn: C4/1` | E0307 | 2:1 | there is no part `vn` | did you mean `vc`? |
| 011-E0307-default | `cello: C3/1` | E0307 | 1:1 | there is no staff `cello` | with no `part` line, the piece has one staff, `melody` |
| 011-E0308 | `part vc cello` ⏎ `vc.lh: C3/1` | E0308 | 2:1 | cello has one staff, so there is no `vc.lh` | write `vc:` |
| 011-E0309 | `part vn violin` ⏎ `part vc cello` ⏎ `block 1 {` ⏎ `  vn: C4/1` ⏎ `}` | E0309 | 3:1 | block 1 has no line for vc | every staff appears in every block; rests arrive in 0.3 |
| 011-E0310 | `block 1 {` ⏎ `  melody: C4/1` ⏎ `  melody: D4/1` ⏎ `}` | E0310 | 3:3 | melody already has a line in this block | — |
| 011-E0311 | `melody: C4/1` ⏎ `block 2 {` ⏎ `  melody: D4/1` ⏎ `}` | E0311 | 2:1 | a piece uses blocks or top-level staff lines, not both | put the first staff line in a block too |
| 011-E0403 | `melody: C4/1 \| \| D4/1` | E0403 | 1:16 | bar 2 of melody is empty | rests arrive in 0.3 |
| 011-E0501-high | `melody: A9/1` | E0501 | 1:9 | A9 is above the highest MIDI note, G9 | — |

**011-title** (compiles; added to F16 on 2026-11-30, approved by Marshall): `title "Minuet in G"` ⏎ `melody: C4/1` → one whole C4 (60) in bar 1, no diagnostics; the score's `<work-title>` is "Minuet in G". A string is `"` to the next `"` on the same line; a `title` line whose value is not a closed string gets E0202.

**A file with no music** (Q5, approved by Marshall on 2026-11-30): an empty file, or one with only header lines, compiles successfully with no diagnostics at all, no error, warning or hint. With no music there is no score and no MIDI file, and `zy build` exits 0. Fixtures `011-empty` (empty `input.zy`) and `011-headers-only` (`time 3/4`), each with `expected.diagnostics` `[]`.

**E0501 covers only the top of the range** (Q6, approved by Marshall on 2026-11-30): MIDI keys run 0 to 127 (C−1 to G9), and the lowest pitch Zhiyin can write, Cbb0, is key 10, so only a pitch above G9 can fall outside. The former fixture `011-E0501-low` is removed. Once transposing instruments or octave marks arrive, the check applies to the sounding pitch.

E0208 also covers the other constructs from later versions, at the construct: `key` → "key signatures arrive in 0.2"; `r`, `R`, `_` → "rests arrive in 0.3"; `~` → "ties arrive in 0.4"; `[` → "chords arrive in 0.5"; `grace` → "grace notes arrive in 0.6"; `!tr`, `!mordent`, `!prall`, `!turn` → "ornaments arrive in 0.7"; any other `!name`, `(`, `)` → "marks and slurs arrive in 0.8". E0307's help suggests a declared name within two edits, otherwise "declare it with a `part` line". E0403 points at the `|` that closes the empty bar, or at the staff name if the line has no notes. With top-level staff lines, E0309 points at the first staff line, and E0310 at the repeated line, as inside blocks (Q10, fixture `012-E0310-top-level`).

### 012 evaluation fixes (Q10, approved by Marshall on 2026-12-01)

From the evaluator's findings (`EVALUATION.md`). ⏎ marks a line break. Every fixture has exactly the diagnostics listed, and no others.

| Fixture | Source | Code | Position | Message | Help |
| --- | --- | --- | --- | --- | --- |
| 012-range-overflow | `block 1..4294967295 {` ⏎ `  melody: C4/1` ⏎ `}` | E0303 | 1:7 | block 1..4294967295 has 4294967295 bars; melody has 1 | — |
| 012-first-note-alone | `melody: D4` | E0301 | 1:9 | the first note of a staff line needs an octave and a length | — |
| 012-leap-hint-octave-0 | `melody: C0/2 A` | H0301 (hint) | 1:14 | the carried octave makes A0, a sixth above C0 | — |
| 012-block-unclosed | `block 1 {` ⏎ `  melody: C4/1` ⏎ `block 2 {` ⏎ `  melody: D4/1` ⏎ `}` | E0209 | 1:1 | this block has no closing `}` | end the block with `}` on its own line |
| 012-block-brace-next-line | `block 1` ⏎ `{` ⏎ `  melody: C4/1` ⏎ `}` | E0209 | 1:1 | `block` needs `{` at the end of its line | such as `block 1..2 {` |
| 012-block-one-line | `block 1 { melody: C4/1 }` | E0209 | 1:11 | inside a block, each staff line goes on its own line | put `melody: …` on the next line |
| 012-length-leading-zero | `melody: C4/04 D E F` | E0103 | 1:11 | `/04` is not a note length | lengths are 1, 2, 4, 8, 16, 32 or 64; tuplets arrive in 1.1 |
| 012-E0310-top-level | `melody: C4/1` ⏎ `melody: D4/1` | E0310 | 2:1 | melody already has a line in this block | — |
| 012-bar-whole-notes | `melody: C4/4 D E F G A B C5 D E F G` | E0402 | 1:20 | bar 1 of melody lasts 3 whole notes; 4/4 is 2 whole notes shorter | — |
| 012-E0106 | `title "a<U+0007>b"` ⏎ `melody: C4/1` (the byte 0x07 inside the string) | E0106 | 1:9 | a string can't contain the control character U+0007 | remove it |

Fixtures that compile, with no diagnostics:

- **012-comment-after-note:** `melody: C4/1// note` gives one note: `melody 1 0 1 C4`.
- **012-bom:** the bytes `EF BB BF`, then `melody: C4/4 D E F`, gives the same notes as 008-one-line. A byte-order mark at the very start of a file is ignored.
- **012-leap-hint-octave-0** also compiles, because a hint is not an error (Q11, approved by Marshall on 2026-12-01): `melody 1 0 1/2 C0` and `melody 1 1/2 1/2 A0`, with its H0301 hint above.

The rules behind them:

- A number with a leading zero is not a length, a time signature or a tempo: `/04` → E0103, `time 03/4` → E0204, `tempo 0120` → E0205.
- Bar-length messages write a whole number of whole notes as "N whole notes" ("1 whole note"); fractions stay as they are ("lasts 5/4").
- A STRING may not contain a control character (U+0000 to U+001F except tab, and U+007F): E0106 at each one, in the E01 lexical range.
- `//` starts a comment anywhere outside a string, also right after a note.
- Inside a block, each staff line goes on its own line; a staff line after `{` on the `block` line gives E0209 at its staff name, and nothing else on that line is reported.
- After E0301, the line's other notes add no bar-length errors. H0301 has no help line when the suggested octave would be below 0.

### Playground browser tests
| ID | Steps | Must happen |
| --- | --- | --- |
| P1 | Open the page; type `melody: C4/4 D E F` | Within 1 second a score with four quarter notes appears |
| P2 | Change the last note to `F/2` | The error panel shows E0402 with its line; the previous score stays visible |
| P3 | Fix it back | The error clears; the score updates |
| P4 | Press Play | Four notes are scheduled in Web Audio with frequencies for MIDI 60, 62, 64, 65, each 0.5 seconds apart at tempo 120 |
| P5 | Press Share; open the copied link in a new page | The editor shows the same source; the link contains `/v0.1/#` |
| P6 | Press Feedback | An email to the author opens (`mailto:`), with subject "Zhiyin playground feedback" and the share link filled in the body. **Removed in 0.2 (F22): the playground collects no feedback and carries no email address** |
| P7 | Open "What's new" | It lists 0.1's syntax with one example each |
| P8 | Type `melody: C4/4 D E F`; press Feedback without pressing Share. Then change the text to `melody: G4/1` and press Feedback again. Also press Share, edit the text, and read the address bar | Each email's body holds a share link that opens the text on screen at that moment; after Share and an edit, the address bar links to the current text *(Amended in 0.2, F22: the Feedback half is removed; the Share half stays.)* |
| P9 | Type `melody: C4/4 D E F 🎵 x`; click the E0206 problem | The cursor lands just before `x` |
| P10 | At 360 × 740, open "What's new" | The dialog does not scroll sideways, and every "Try it" button is fully visible |

## 7. Done means

All 17 features (F01–F17; F16 was added in Q4, F17 in Q10) pass `./verify` with evidence; the evaluator's findings are fixed or accepted by Marshall; `VERIFY.md` is written; Marshall completes it at Gate B and the tag `v0.1.0` is pushed.
