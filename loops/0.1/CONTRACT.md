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
| F12 | `compile` in WebAssembly, callable from JavaScript | Node test over all fixtures above | F11 |
| F13 | Playground: editor, live score, error panel, keeps last good score | Browser test P1–P3 | F12 |
| F14 | Playground: playback | Browser test P4 | F13 |
| F15 | Playground: share links, feedback button, "what's new" | Browser tests P5–P7 | F13 |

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

### Playground browser tests
| ID | Steps | Must happen |
| --- | --- | --- |
| P1 | Open the page; type `melody: C4/4 D E F` | Within 1 second a score with four quarter notes appears |
| P2 | Change the last note to `F/2` | The error panel shows E0402 with its line; the previous score stays visible |
| P3 | Fix it back | The error clears; the score updates |
| P4 | Press Play | Four notes are scheduled in Web Audio with frequencies for MIDI 60, 62, 64, 65, each 0.5 seconds apart at tempo 120 |
| P5 | Press Share; open the copied link in a new page | The editor shows the same source; the link contains `/v0.1/#` |
| P6 | Press Feedback | An email to the author's address opens (`mailto:`), with subject "Zhiyin playground feedback" and the share link filled in the body |
| P7 | Open "What's new" | It lists 0.1's syntax with one example each |

## 7. Done means

All 15 features pass `./verify` with evidence; the evaluator's findings are fixed or accepted by Marshall; `VERIFY.md` is written; Marshall completes it at Gate B and the tag `v0.1.0` is pushed.
