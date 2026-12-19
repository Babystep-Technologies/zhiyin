# Version 0.2 contract: key signatures and courtesy accidentals

**Status:** approved by Marshall at Gate A on 2026-12-19, with decisions K1 to K7 and the two changed 0.1 expectations in section 6.
**Process:** the same loop as 0.1: a contract approved by Marshall (Gate A), one feature per session checked by `./verify`, an independent evaluation, then `VERIFY.md` and Gate B. Scope: iteration 5 of the implementation plan (0.2 Pitch). Hosting the playground is not part of this contract: Marshall sets it up himself.

## 1. Goal

A person types a piece with a key signature (`key G major`), and the plain letter `F` means F-sharp, the score prints the signature, and the sound follows it. The courtesy signs that printed scores use (the reminder natural after a sharp) are drawn.

## 2. In scope

- **Key signatures** (decision K1): a header line `key G major` sets the piece's key; a braced scope `key D major { block … }` changes it for the blocks inside. Major and minor, tonics with one `#` or `b`, at most 7 sharps or flats.
- Plain letters take their alteration from the key (rule A1); a written accidental still lasts to the barline for the same letter, octave and staff (A2, A3); the barline cancels it (A4). Outside any key, plain letters are naturals, as in 0.1.
- The score prints the key signature, and a new one where the key changes. The MIDI output is unchanged: pitches are already spelled, and no key meta-event is written (K6).
- **Courtesy accidentals** (decision K5): a reminder sign, in parentheses, in the bar after an alteration and on the same letter in another octave within the bar.
- New errors for malformed keys (section 6, fixtures `015-*`); the "key signatures arrive in 0.2" message is gone.
- The playground's "What's new" gains the 0.2 syntax, with two browser tests (P11, P12).
- **No Feedback button and no email address** anywhere in the playground (F22, Q2).

## 3. Out of scope (later versions)

Rests (0.3); ties and the tie rule for accidentals (0.4); chords and two-staff instruments such as piano (0.5); named chords (0.6); grace notes (0.7); ornaments (0.8); marks, dynamics and tempo changes (0.9); modes other than major and minor; a per-note switch for courtesy signs; Unicode accidentals (♯ ♭ ♮); SoundFont playback; hosting the playground online (Marshall, outside this contract). Collecting feedback inside the playground: no feedback button, form or email address (Marshall, 2026-12-19). Each later construct keeps its clear "arrives in 0.x" error.

## 4. Decisions needed at Gate A

| # | Decision | Proposal |
| --- | --- | --- |
| K1 | Where `key` is written. The spec's grammar has only braced scopes around blocks, which cannot reach the one-line piece `melody: C4/4 D E F` (decision D1 of 0.1) | Two forms. A **header** line `key G major` (before the music, once) sets the key of the whole piece. A **scope** `key D major { block … }` overrides it for the blocks inside. Outside any scope, the header's key applies, or C major if there is none. Scopes do not nest (R8). Amend the spec's grammar: `header_item` gains `"key" NOTE MODE` |
| K2 | Modes | `major` and `minor` only; minor uses the natural-minor signature (`key E minor` has one sharp). A raised seventh is written as an accidental. Other modes give an error that says so |
| K3 | Tonic spelling | A letter with at most one `#` or `b`, no octave or length (`key F# minor`, `key Bb major`). A key needing more than 7 sharps or flats (`key G# major`) is an error whose help names the same-sounding key, if one exists (`Ab major`) |
| K4 | Key changes | Only between blocks, because a scope holds whole blocks. The new signature is printed at the first bar of the scope, and the old one is restored at the first bar after it. Block bar numbers continue across scopes |
| K5 | Courtesy accidentals (0.1 Q7 of the spec) | Computed by two rules, printed **in parentheses** (`<accidental parentheses="yes">`), always on. C1: in the bar after one that ended with a note altered away from the key, the first note of that letter and octave whose pitch is the key's own. C2: within a bar, the first note of the same letter in another octave, when an earlier note of that letter in the bar was altered away from the key, and its pitch is the key's own. A required sign is never also a courtesy sign. A per-note switch comes later. **Consequence: two approved 0.1 expectations change** (section 6, "Changes to approved 0.1 expectations") |
| K6 | MIDI and the key | Unchanged. No key-signature meta-event: the MIDI file's notes are already spelled |
| K7 | Approval scope | Approving this contract also approves the two changed 0.1 expectations in section 6. Nothing else protected changes |

## 5. Features

| ID | Feature | Fixtures | Depends on |
| --- | --- | --- | --- |
| F18 | The `key` header and key scopes: parse, resolve (A1–A4 with a key), print the signature in MusicXML | `013a` to `013i` | F17 of 0.1 |
| F19 | Key errors: malformed or too large keys, unclosed or nested scopes, a repeated or late `key` | `015-*` | F18 |
| F20 | Courtesy accidentals, and the two changed 0.1 expectations | `014a` to `014f`, `002b`, `002c` | F18 |
| F21 | Playground: "What's new" for 0.2; browser tests P11, P12 | P11, P12 | F20 |
| F22 | Playground: no Feedback button, no email address (Q2) | P13, and the changed P6 and P8 | F20 |
| F23 | Evaluation fixes: clearer key errors, one-line scopes, key-span invariants (Q4) | 016-* | F19 |

`./verify` layers 1–10 apply as in 0.1. Fixtures `013`, `014`, `015` are checked by layers 2–6, 9 and 10, and rendered by layer 7. Layer 5 compares notes and printed-sign text only: the key signature and the parentheses are checked by the approved snapshots and by looking (`VERIFY.md`).

## 6. Expected results (to be approved)

Format as in 0.1: a table row is one note, `start` and `length` are fractions of a whole note, `-` means no printed sign, and "⏎" separates lines of `input.zy`. **Printed sign** is the text of the `<accidental>` element; courtesy signs read `sharp` or `natural` like required ones, and their parentheses are in the snapshot. Unless noted, every fixture compiles with no diagnostics and MusicXML has the stated `<fifths>`.

### 013 keys

**013a-key-g-major** `key G major` ⏎ `block 1 {` ⏎ `  melody: G4/4 F A B` ⏎ `}`. `<key><fifths>1</fifths><mode>major</mode>`.

| bar | start | length | pitch | MIDI | sign |
| --- | --- | --- | --- | --- | --- |
| 1 | 0 | 1/4 | G4 | 67 | - |
| 1 | 1/4 | 1/4 | F#4 | 66 | - |
| 1 | 1/2 | 1/4 | A4 | 69 | - |
| 1 | 3/4 | 1/4 | B4 | 71 | - |

**013b-written-in-key** (the spec's worked example) `time 3/4` ⏎ `tempo 100` ⏎ `key G major {` ⏎ `  block 1..2 {` ⏎ `    melody: G4/4 F A \| F=/8 G A F G4/4` ⏎ `  }` ⏎ `}`.

| bar | start | length | pitch | MIDI | sign |
| --- | --- | --- | --- | --- | --- |
| 1 | 0 | 1/4 | G4 | 67 | - |
| 1 | 1/4 | 1/4 | F#4 | 66 | - |
| 1 | 1/2 | 1/4 | A4 | 69 | - |
| 2 | 3/4 | 1/8 | F4 | 65 | natural |
| 2 | 7/8 | 1/8 | G4 | 67 | - |
| 2 | 1 | 1/8 | A4 | 69 | - |
| 2 | 9/8 | 1/8 | F4 | 65 | - |
| 2 | 5/4 | 1/4 | G4 | 67 | - |

**013c-flat-key** `key Bb major` ⏎ `block 1 {` ⏎ `  melody: B4/4 A G E` ⏎ `}`. `<fifths>-2</fifths>`.

| bar | start | length | pitch | MIDI | sign |
| --- | --- | --- | --- | --- | --- |
| 1 | 0 | 1/4 | Bb4 | 70 | - |
| 1 | 1/4 | 1/4 | A4 | 69 | - |
| 1 | 1/2 | 1/4 | G4 | 67 | - |
| 1 | 3/4 | 1/4 | Eb4 | 63 | - |

**013d-minor** `key E minor` ⏎ `block 1 {` ⏎ `  melody: D#4/4 E F G` ⏎ `}`. `<fifths>1</fifths><mode>minor</mode>`.

| bar | start | length | pitch | MIDI | sign |
| --- | --- | --- | --- | --- | --- |
| 1 | 0 | 1/4 | D#4 | 63 | sharp |
| 1 | 1/4 | 1/4 | E4 | 64 | - |
| 1 | 1/2 | 1/4 | F#4 | 66 | - |
| 1 | 3/4 | 1/4 | G4 | 67 | - |

**013e-scope-changes-key** `part vn violin` ⏎ `block 1 {` ⏎ `  vn: C4/1` ⏎ `}` ⏎ `key G major {` ⏎ `  block 2 {` ⏎ `    vn: F4/1` ⏎ `  }` ⏎ `}` ⏎ `block 3 {` ⏎ `  vn: F4/1` ⏎ `}`. Bar 1 and bar 3 have `<fifths>0</fifths>`; bar 2 has `<fifths>1</fifths>`, so the signature is printed at bar 2 and again, as C major, at bar 3.

| part | bar | start | length | pitch | MIDI | sign |
| --- | --- | --- | --- | --- | --- | --- |
| vn | 1 | 0 | 1 | C4 | 60 | - |
| vn | 2 | 1 | 1 | F#4 | 66 | - |
| vn | 3 | 2 | 1 | F4 | 65 | - |

**013f-header-key** `key D major` ⏎ `melody: F#4/4 F C D`. `<fifths>2</fifths>`. A written `#` equal to the key's own prints no sign.

| bar | start | length | pitch | MIDI | sign |
| --- | --- | --- | --- | --- | --- |
| 1 | 0 | 1/4 | F#4 | 66 | - |
| 1 | 1/4 | 1/4 | F#4 | 66 | - |
| 1 | 1/2 | 1/4 | C#4 | 61 | - |
| 1 | 3/4 | 1/4 | D4 | 62 | - |

**013g-header-and-scope** `key G major` ⏎ `block 1 {` ⏎ `  melody: F4/1` ⏎ `}` ⏎ `key C major {` ⏎ `  block 2 {` ⏎ `    melody: F4/1` ⏎ `  }` ⏎ `}`. The header's key applies outside scopes; the scope overrides it. Bar 1 `<fifths>1</fifths>`, bar 2 `<fifths>0</fifths>`.

| bar | start | length | pitch | MIDI | sign |
| --- | --- | --- | --- | --- | --- |
| 1 | 0 | 1 | F#4 | 66 | - |
| 2 | 1 | 1 | F4 | 65 | - |

**013h-sharp-returns** `key G major` ⏎ `block 1 {` ⏎ `  melody: F=4/4 F#4 F G4` ⏎ `}`. A written sharp after a natural is a required sign.

| bar | start | length | pitch | MIDI | sign |
| --- | --- | --- | --- | --- | --- |
| 1 | 0 | 1/4 | F4 | 65 | natural |
| 1 | 1/4 | 1/4 | F#4 | 66 | sharp |
| 1 | 1/2 | 1/4 | F#4 | 66 | - |
| 1 | 3/4 | 1/4 | G4 | 67 | - |

**013i-empty-scope** `key G major {` ⏎ `}`. A scope with no blocks is allowed and means nothing: no diagnostics, no score, no MIDI, `zy build` exits 0 (as for an empty file in 0.1).

### 014 courtesy accidentals

Courtesy signs are printed in parentheses. Rules C1 and C2 are in decision K5.

**014a-other-octave** `key G major` ⏎ `block 1 {` ⏎ `  melody: F=4/4 F5 G4 F` ⏎ `}`. The natural on F4 does not reach F5 (A3), which is F-sharp by the key; since F was altered earlier in the bar, F5 gets a courtesy sharp (C2).

| bar | start | length | pitch | MIDI | sign |
| --- | --- | --- | --- | --- | --- |
| 1 | 0 | 1/4 | F4 | 65 | natural |
| 1 | 1/4 | 1/4 | F#5 | 78 | sharp (courtesy) |
| 1 | 1/2 | 1/4 | G4 | 67 | - |
| 1 | 3/4 | 1/4 | F4 | 65 | - |

**014b-next-bar-key** `key G major` ⏎ `block 1..2 {` ⏎ `  melody: F=4/1 \| F/1` ⏎ `}`. Bar 1 ends with F altered away from the key, so bar 2's F, which is the key's F-sharp, gets a courtesy sharp (C1).

| bar | start | length | pitch | MIDI | sign |
| --- | --- | --- | --- | --- | --- |
| 1 | 0 | 1 | F4 | 65 | natural |
| 2 | 1 | 1 | F#4 | 66 | sharp (courtesy) |

**014c-next-bar-only-once** `melody: F#4/1 \| F/1 \| F/1` (no key). Courtesy applies in the next bar only.

| bar | start | length | pitch | MIDI | sign |
| --- | --- | --- | --- | --- | --- |
| 1 | 0 | 1 | F#4 | 66 | sharp |
| 2 | 1 | 1 | F4 | 65 | natural (courtesy) |
| 3 | 2 | 1 | F4 | 65 | - |

**014d-no-courtesy-for-the-key** `key G major` ⏎ `block 1..2 {` ⏎ `  melody: F4/1 \| F/1` ⏎ `}`. A note the key itself alters is not an alteration, so there is nothing to remind.

| bar | start | length | pitch | MIDI | sign |
| --- | --- | --- | --- | --- | --- |
| 1 | 0 | 1 | F#4 | 66 | - |
| 2 | 1 | 1 | F#4 | 66 | - |

**014e-required-not-courtesy** `melody: F#4/1 \| F#4/1`. In bar 2 the sharp is needed (the key has none), so it is an ordinary sign, not a courtesy sign.

| bar | start | length | pitch | MIDI | sign |
| --- | --- | --- | --- | --- | --- |
| 1 | 0 | 1 | F#4 | 66 | sharp |
| 2 | 1 | 1 | F#4 | 66 | sharp |

**014f-each-other-octave** `melody: F#4/4 F5 F6 F4`. Each other octave gets its own courtesy sign, once.

| bar | start | length | pitch | MIDI | sign |
| --- | --- | --- | --- | --- | --- |
| 1 | 0 | 1/4 | F#4 | 66 | sharp |
| 1 | 1/4 | 1/4 | F5 | 77 | natural (courtesy) |
| 1 | 1/2 | 1/4 | F6 | 89 | natural (courtesy) |
| 1 | 3/4 | 1/4 | F#4 | 66 | - |

### Changes to approved 0.1 expectations (approved by this contract, K5 and K7)

Courtesy signs change two fixtures from 0.1. Only the printed sign changes: pitches, times and MIDI are identical. Their `expected.notes` last column and their MusicXML snapshots change; the other `002*` and `007` snapshots must not change.

| Fixture | Source | Row | 0.1 sign | 0.2 sign |
| --- | --- | --- | --- | --- |
| 002b-other-octave | `melody: F#4/4 F5 F4 F=` | 2: F5 | `-` | `natural` (courtesy, C2) |
| 002c-barline-cancels | `melody: F#4/2 F \| F/1` | 3: F4 in bar 2 | `-` | `natural` (courtesy, C1) |

### 015 key errors

Each fixture has exactly this one diagnostic and no output. Codes are new, never reused: `E0210` a malformed `key` line, `E0211` a key scope's braces, `E0312` a nested scope, `E0502` a key signature that needs more than 7 sharps or flats. `E0201`, `E0203` and `E0311` are reused with new meanings for `key` only.

| Fixture | Source | Code | Position | Message | Help |
| --- | --- | --- | --- | --- | --- |
| 015-E0210-missing | `key G` ⏎ `melody: C4/1` | E0210 | 1:1 | `key` needs a tonic and a mode | such as `key G major` or `key E minor` |
| 015-E0210-mode | `key G dorian` ⏎ `melody: C4/1` | E0210 | 1:7 | `dorian` is not a mode | write major or minor |
| 015-E0210-octave | `key G4 major` ⏎ `melody: C4/1` | E0210 | 1:5 | a key's tonic has no octave or length | write `key G major` |
| 015-E0210-double | `key G## major` ⏎ `melody: C4/1` | E0210 | 1:5 | a key's tonic has at most one `#` or `b` | such as `key F# minor` |
| 015-E0502 | `key G# major` ⏎ `melody: C4/1` | E0502 | 1:5 | G# major would need 8 sharps; a key signature has at most 7 | Ab major sounds the same and needs 4 flats |
| 015-E0203 | `key G major` ⏎ `key D major` ⏎ `melody: C4/1` | E0203 | 2:1 | the key is already set | to change key part-way, wrap blocks in a key scope such as `key D major {` |
| 015-E0201 | `melody: C4/1` ⏎ `key G major` | E0201 | 2:1 | header lines come before the music | move this line above the first staff line |
| 015-E0211-close | `key G major {` ⏎ `  block 1 {` ⏎ `    melody: C4/1` ⏎ `  }` | E0211 | 1:1 | this key scope has no closing `}` | end the scope with `}` on its own line |
| 015-E0211-inside | `key G major {` ⏎ `  melody: C4/1` ⏎ `}` | E0211 | 2:3 | inside a key scope, write blocks | put the line in a block, such as `block 1 {` |
| 015-E0312 | `key G major {` ⏎ `  key D major {` ⏎ `    block 1 {` ⏎ `      melody: C4/1` ⏎ `    }` ⏎ `  }` ⏎ `}` | E0312 | 2:3 | key scopes do not nest | close the outer scope first |
| 015-E0311-key | `melody: C4/1` ⏎ `key G major {` ⏎ `  block 2 {` ⏎ `    melody: D4/1` ⏎ `  }` ⏎ `}` | E0311 | 2:1 | a piece uses blocks or top-level staff lines, not both | put the first staff line in a block too |

The help for E0502 names the same-sounding key only when that key needs at most 7 accidentals; otherwise there is no help. `key` is a keyword only where a line starts and is not followed by `:`, so a part named `key` (`key: C4/1`) still works. The old message "key signatures arrive in 0.2" is removed.

### 016 evaluation fixes (approved by Marshall, Q4, 2026-12-19)

From the independent evaluation's findings E01 to E04. Each fixture has exactly this one diagnostic and no output. The 015 fixtures do not change. `key G= major` keeps its current message and has no fixture; Unicode accidentals in a key stay out of scope.

| Fixture | Source | Code | Position | Message | Help |
| --- | --- | --- | --- | --- | --- |
| 016-E0211-oneline | `key G major { block 1 { melody: F4/1 } }` | E0211 | 1:15 | inside a key scope, write blocks | put the blocks on their own lines, such as `block 1 {` |
| 016-E0210-extra | `key G major major` ⏎ `melody: C4/1` | E0210 | 1:13 | `key` takes one tonic and one mode | write `key G major` |
| 016-E0210-lower | `key g major` ⏎ `melody: C4/1` | E0210 | 1:5 | a key's tonic is a capital letter A to G | write `key G major` |
| 016-E0210-mode-case | `key G Major` ⏎ `melody: C4/1` | E0210 | 1:7 | `Major` is not a mode | write major or minor, in lower case |
| 016-E0211-brace-line | `key G major` ⏎ `{` ⏎ `  block 1 {` ⏎ `    melody: F4/1` ⏎ `  }` ⏎ `}` | E0211 | 2:1 | a key scope's `{` goes at the end of the `key` line | write `key G major {` |
| 016-IR-keyspan | `input.ir.json`: the Core IR of `key G major` ⏎ `melody: F4/1 \| F4/1`, with the key's `tonic_alter` changed from 0 to 1 | E0001 | 1:1 | invalid Core IR: staff melody: the key from bar 1 needs 8 sharps; a key signature has at most 7 | (none) |

**New Core IR invariants (approved by Marshall, Q4).** `validate` also checks, for each staff: key spans are in increasing `from_bar` order with no repeats; every `from_bar` is at least 1 and at most the staff's number of bars; and each key needs at most 7 sharps or flats, with `tonic_alter` of -1, 0 or 1. Each failure is reported as E0001 like the other IR errors. `compile(source)` is unchanged, and the language cannot reach these cases, so the fixture builds from IR. The stale comment in `zy-musicxml` saying courtesy signs "arrive in 0.2" is corrected in the same feature.

### Playground browser tests

| # | Steps | Expected |
| --- | --- | --- |
| P11 | Type `key G major` ⏎ `melody: G4/4 F A B` | The score has a key signature of one sharp and no printed accidental on any note. Then change the first line to `key C major`: the F gets no sharp in the sound either (the notes' pitches change from 66 to 65, read from `window.zhiyinPlayground.compile`) |
| P12 | Type `melody: F#4/1 \| F/1` | The score contains one printed accidental on bar 2's F, drawn in parentheses (the implementer finds Verovio's marker for it and records the selector in `progress.md`) |

| P13 | Open the playground | There is no element `#feedback` and no link whose address starts `mailto:`. Every file Zhiyin writes for its version (the HTML, our scripts, the style sheet, the compiler's JavaScript adapter) and Verovio's `NOTICE.txt` contain neither `mailto:` nor an email address (letters, `@`, letters, a dot, letters). Verovio's two JavaScript files are third-party and served unmodified, and hold lookalike strings that are not addresses (MEI attribute names such as `att.beaming.vis@beam.rend`), so they are not scanned (Q3) |

### P5's version path (approved by Marshall at Gate B, 2026-12-19)

0.1's P5 says the share link contains `/v0.1/#`. From 0.2 on, P5 expects `/v<major>.<minor>/#` for the version in the workspace `Cargo.toml`, so it keeps checking that a link names its own version and needs no edit when a version is released.

### Changes to approved 0.1 tests (approved by Marshall, Q2, 2026-12-19)

The Feedback button is removed, so two approved 0.1 browser tests change; P5 and P7 do not.

| Test | 0.1 | 0.2 |
| --- | --- | --- |
| P6 | Press Feedback: an email to the author opens, with the share link filled in | Deleted. P13 replaces it |
| P8 | Feedback always links the text on screen; after Share the address bar follows edits | Only the second half stays: after Share, the address bar keeps following later edits |

`./verify` layer 8 requires its browser tests by name. The required list changes from P1–P10 to P1–P5 and P7–P13 (P6 leaves it; P11 and P12 from F21 and P13 join it). That is a change to `tools/verify.py`, approved here, made in the feature that adds each test.

"What's new" (checked by P7, which requires every example to compile) gains a 0.2 section with three entries, each with an example: **Key** (`key D major` ⏎ `melody: D4/4 E F G \| A/1`), **Key scopes** (`part vn violin` ⏎ `block 1 {` ⏎ `  vn: C4/1` ⏎ `}` ⏎ `key G major {` ⏎ `  block 2 {` ⏎ `    vn: F4/1` ⏎ `  }` ⏎ `}`), and **Reminder signs** (`melody: F#4/1 \| F/1`).

## 7. Done means

All six features (F18–F23) pass `./verify` with evidence; the evaluator's findings are fixed or accepted by Marshall; `VERIFY.md` is written; Marshall completes it at Gate B; the version is set to `0.2.0` and the tag `v0.2.0` is pushed. Publishing the playground is Marshall's own task (outside this contract); before the address is shared, he confirms the Verovio LGPL-3.0 notice (0.1 Q8, point 1).
