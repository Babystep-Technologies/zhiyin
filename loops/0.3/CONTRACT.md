# Version 0.3 contract: rests, and friendlier error messages

**Status:** DRAFT for Marshall's Gate A. Not approved. Nothing here is built until Marshall approves it in his own words. On approval the agent creates `features.json` from section 5, with every feature `"passes": false`.
**Process:** the same loop as 0.1 and 0.2: a contract approved by Marshall (Gate A), one feature per session checked by `./verify`, an independent evaluation, then `VERIFY.md` and Gate B. Scope: iteration 6 of the implementation plan (0.3 Rests). Hosting the playground is not part of this contract: Marshall runs it himself.

## 1. Goal

A person writes silence. `r` is a rest, `R` is a whole bar of silence, `_` is a rest the score does not draw. Rests take time in the bar like notes do, the score draws them, and the sound is silent for exactly that long. A staff that has nothing to play in a block can be left out, and it rests.

The second goal comes from Marshall's request (2026-12-19): error messages that are **friendly and actionable** to the person writing Zhiyin. Every message this version adds follows written principles (decision L11), and the existing messages are audited so Marshall can approve rewrites.

## 2. In scope

- **Rests** (decisions L1 to L5): `r` (a rest), `R` (a whole-bar rest, centred), `_` (a hidden rest). A rest has a length, written like a note's (`r/4`, `r/8.`) or carried from the line's running length (`r`). It counts toward the bar sum like a note (rule R6). The Core IR gains a rest event.
- **The first-event rules** (L5): a line's first note still needs an octave; its first event (note or rest) needs a length, which a rest can supply to the notes after it.
- **Empty bars** stay an error, but the message now tells the person what to write (L6).
- **An omitted staff** (L7): a staff with no line in a block becomes a whole-bar rest in each bar of the block, with a hint. Spec question 10 is settled this way.
- **The score reading** (L8): rests are written as MusicXML rests; a whole-bar rest as `measure="yes"`; a hidden rest with `print-object="no"`. **The sound reading** is unchanged in format: silence is the absence of notes.
- **The checker** (L9): `./verify` layer 5 learns to read rests (`expected.rests`), and checks that no MIDI note sounds during a rest.
- **Error message principles** (L11), applied to every new message, and an audit of all existing messages (F30). Existing approved messages change only when Marshall approves each rewrite.
- The playground's "What's new" gains the 0.3 syntax, with four browser tests (P14 to P17).

## 3. Out of scope (later versions)

Ties and the tie rule for accidentals (0.4); chords and two-staff instruments such as piano (0.5); named chords (0.6); grace notes (0.7); ornaments (0.8); marks, dynamics and tempo changes (0.9); multi-bar rests (`R x8`); where a rest sits between two voices on one staff (needs voices); rests inside chords; rewriting existing approved messages without Marshall's approval; SoundFont playback; hosting the playground online (Marshall, outside this contract). Each later construct keeps its clear "arrives in 0.x" error.

## 4. Decisions needed at Gate A

| # | Decision | Proposal |
| --- | --- | --- |
| L1 | The three rest symbols (plan: `r`, `R`, `_`) | `r` is a rest you can see. `R` is a whole-bar rest: one bar of silence, drawn centred whatever the time signature. `_` is a hidden rest: it takes time and is silent but is not drawn (for a part that enters mid-bar on a shared staff, which needs voices, so mostly for later). All three are written inside a bar, like a note |
| L2 | Length of `r` and `_` | Written like a note's: `r/4`, `r/8.`, `_/4`. A rest with no length takes the line's **running length**: the length of the previous note or rest on that line, so `C4/4 r D E` is four quarters. A rest with an explicit length sets the running length, as a note does. Rests have **no octave**: a rest never changes the running octave (`C5/4 r D` gives D5) |
| L3 | `R` | Takes no length (`R/1` is an error) and stands alone in its bar (`C4/4 R` is an error). Its length is the bar's, from the time signature, so it works in 3/4 or 6/8. It does not change the running length or octave. Two or more bars of `R` are written `R | R` (multi-bar rests come later) |
| L4 | `_` | As `r` for time and sound; the score leaves the space empty. It counts toward the bar sum. It may not take an octave |
| L5 | First event of a staff line | The first **note** of a line still needs an octave (a rest cannot supply one). The first **event** of a line, note or rest, needs a length, because there is nothing to carry. A rest first, with a length, supplies the length to the notes after it: `r/4 D4 E F` is valid, `r/4 D E F` is not (the D has no octave) |
| L6 | Empty bars | Still an error (`E0403`): an empty bar is more often a mistake than silence. The help now says what to write: `write R for a bar of silence` |
| L7 | A staff left out of a block (spec question 10) | No longer an error. The staff gets a whole-bar rest in each bar of the block, and a hint (`H0302`, once per block per missing staff) says so and shows how to write it on purpose (`vc: R`). The old error `E0309` is no longer produced |
| L8 | Score and sound | MusicXML: a normal rest is `<note><rest/>…` with its length and dots; a whole-bar rest is `<rest measure="yes"/>`; a hidden rest has `print-object="no"`. MIDI: nothing is written for a rest; later notes start later (960 ticks per quarter as before). A rest never changes courtesy-sign state (the bar's sign state passes through it) |
| L9 | Harness and Core IR | **Core IR (new variant, new invariant):** `EventKind` gains a rest with an exact length, a style (normal, full-bar, hidden) and, for normal and hidden rests, the written length so dots print. Rests obey invariants 1 to 5 like notes; **new invariant 7:** a full-bar rest is the only event in its bar's voice and fills the bar. **Harness:** `tools/oracle.py` also reads an optional `expected.rests` (format in section 6) and music21's rests, and checks that no MIDI note sounds inside a rest. `tools/verify.py` requires browser tests P1 to P5 and P7 to P17. These protected changes are made in the feature that needs each, and approved by approving this contract |
| L10 | Approval scope | Approving this contract also approves the three changed 0.1 expectations in section 6 (`011-E0208`, `011-E0309`, `011-E0403`), the spec edits for rests (grammar line `bar = { NOTE \| REST }`, rule R5, `EventKind::Rest`, invariant 7, question 10), the L9 harness changes, and the new codes `E0107`, `E0108`, `E0404`, `H0302`. Nothing else protected changes |
| L11 | Error message principles | Every message and help line this version adds follows these. Existing messages change only with Marshall's approval of each rewrite (F30 prepares the list). **(1)** Say what was found, in the writer's own words: quote their text. **(2)** Say what to do, with the fix written out from their own text where possible (`write r/4`). **(3)** One mistake, one message: no second message caused by the first. **(4)** Plain words: no compiler vocabulary (token, lexer, parse, AST, IR, span); use the language's words (note, bar, staff, block, key, rest). **(5)** Point at the exact place: the word to change, or where the missing thing belongs. **(6)** Say "arrives in 0.x" only for a construct that is planned, never for something the person can do now. **(7)** Short: one plain sentence, lower case, no full stop; help is one sentence |
| L12 | Message audit (F30) | Produces `loops/0.3/MESSAGES.md`: every existing diagnostic with its current message and help, what is unhelpful by the principles, and a proposed rewrite. Nothing is rewritten without Marshall's approval. A unit test checks that the codes introduced in 0.3 have a help line, avoid the banned vocabulary and obey the format rules in L11(7) |

## 5. Features

| ID | Feature | Fixtures | Depends on |
| --- | --- | --- | --- |
| F24 | Rests with a written length: parse `r/4`, the Core IR rest event and invariant 7, bar sums, MusicXML rests, the oracle reading `expected.rests`; the "rests arrive in 0.3" message for `r` goes | `017a`, `017b`, `017c`, `017h-long`, `017h-short` | F23 of 0.2 |
| F25 | Carried rests and the first-event rules: running length and octave, `E0107`, the two `E0301` forms, courtesy state through a rest | `017g`, `017i`, `018-E0107-octave`, `018-E0301-first-rest`, `018-E0301-octave-after-rest` | F24 |
| F26 | The whole-bar rest `R`: `E0108`, `E0404`, the changed `E0403` help | `017d`, `017e`, `018-E0108-length`, `018-E0404-alone`, `011-E0403` (changed) | F24 |
| F27 | The hidden rest `_` | `017f` | F24 |
| F28 | A staff left out of a block: full-bar rests and the hint `H0302`; `E0309` goes; `011-E0208` is re-pointed at ties | `019a`, `019b`, `019c`, `011-E0309` (changed), `011-E0208` (changed) | F26 |
| F29 | Playground: "What's new" for 0.3; browser tests P14 to P17 | P14 to P17 | F28 |
| F30 | Error message principles: the audit `loops/0.3/MESSAGES.md` and the style unit test | the unit test | F29 |

`./verify` layers 1 to 10 apply as before. Fixtures `017`, `018`, `019` are checked by layers 2 to 6, 9 and 10, and rendered by layer 7. Layer 5 now also compares rests (`expected.rests`) and checks that no MIDI note sounds in a rest; the **look** of a rest, a centred whole-bar rest and an undrawn hidden rest is checked by the approved snapshots and by looking (`VERIFY.md`).

## 6. Expected results (to be approved)

Times are fractions of a whole note. Positions in diagnostics are `line:column`, both from 1. Where this contract says "confirmed at implementation", the implementer checks the position against the real source and asks Marshall (in `QUESTIONS.md`) if it differs; messages and help lines are exact.

### The new expectation file: `expected.rests`

Next to `expected.notes`. One row per rest, in bar order: `staff  bar  start  length  style`, with style `normal`, `fullbar` or `hidden`. `expected.notes` lists notes only, as before. A fixture with no rests has no `expected.rests`; a fixture with rests that is missing it fails layer 5.

### 017 rests (all compile without diagnostics unless stated)

**017a-rest** `melody: C4/4 r D E`. The rest carries the quarter length.

| bar | start | length | pitch | MIDI |
| --- | --- | --- | --- | --- |
| 1 | 0 | 1/4 | C4 | 60 |
| 1 | 1/2 | 1/4 | D4 | 62 |
| 1 | 3/4 | 1/4 | E4 | 64 |

`expected.rests`: melody, bar 1, start 1/4, length 1/4, normal.

**017b-explicit-lengths** `melody: C4/4 r/8 D/8 E/2`.

| bar | start | length | pitch | MIDI |
| --- | --- | --- | --- | --- |
| 1 | 0 | 1/4 | C4 | 60 |
| 1 | 3/8 | 1/8 | D4 | 62 |
| 1 | 1/2 | 1/2 | E4 | 64 |

`expected.rests`: melody, 1, 1/4, 1/8, normal.

**017c-dotted-rest** `melody: C4/2 r/4. D/8`.

| bar | start | length | pitch | MIDI |
| --- | --- | --- | --- | --- |
| 1 | 0 | 1/2 | C4 | 60 |
| 1 | 7/8 | 1/8 | D4 | 62 |

`expected.rests`: melody, 1, 1/2, 3/8, normal.

**017d-whole-bar-rest** `time 3/4` ⏎ `melody: C4/4 D E \| R \| F/2.`. The rest is one bar of 3/4.

| bar | start | length | pitch | MIDI |
| --- | --- | --- | --- | --- |
| 1 | 0 | 1/4 | C4 | 60 |
| 1 | 1/4 | 1/4 | D4 | 62 |
| 1 | 1/2 | 1/4 | E4 | 64 |
| 3 | 3/2 | 3/4 | F4 | 65 |

`expected.rests`: melody, 2, 3/4, 3/4, fullbar.

**017e-whole-bar-first** `melody: R \| C4/1`.

| bar | start | length | pitch | MIDI |
| --- | --- | --- | --- | --- |
| 2 | 1 | 1 | C4 | 60 |

`expected.rests`: melody, 1, 0, 1, fullbar.

**017f-hidden-rest** `melody: C4/4 _/4 E/2`.

| bar | start | length | pitch | MIDI |
| --- | --- | --- | --- | --- |
| 1 | 0 | 1/4 | C4 | 60 |
| 1 | 1/2 | 1/2 | E4 | 64 |

`expected.rests`: melody, 1, 1/4, 1/4, hidden.

**017g-octave-through-rest** `melody: C5/4 r D E`. A rest never changes the running octave.

| bar | start | length | pitch | MIDI |
| --- | --- | --- | --- | --- |
| 1 | 0 | 1/4 | C5 | 72 |
| 1 | 1/2 | 1/4 | D5 | 74 |
| 1 | 3/4 | 1/4 | E5 | 76 |

`expected.rests`: melody, 1, 1/4, 1/4, normal.

**017i-courtesy-through-rest** `melody: F#4/2 r/2 \| F/1`. A rest does not clear the bar's accidental state, so bar 2's F gets its reminder (rule C1 of 0.2). Last column: printed sign.

| bar | start | length | pitch | MIDI | sign |
| --- | --- | --- | --- | --- | --- |
| 1 | 0 | 1/2 | F#4 | 66 | sharp |
| 2 | 1 | 1 | F4 | 65 | natural (courtesy) |

`expected.rests`: melody, 1, 1/2, 1/2, normal.

**Bar sums count rests** (diagnostics only, no output):

| Fixture | Source | Code | Position | Message | Help |
| --- | --- | --- | --- | --- | --- |
| 017h-short | `melody: C4/4 r/4 D/4` | E0401 | 1:9 | bar 1 of melody lasts 3/4; 4/4 needs 1/4 more | (none, as in 006a) |
| 017h-long | `melody: C4/2 r/2 D/4` | E0402 | 1:18 | bar 1 of melody lasts 5/4; 4/4 is 1/4 shorter | (none, as in 006b) |

### 018 rest errors

Each fixture has exactly this one diagnostic and no output. New codes are never reused: `E0107` a rest written with an octave, `E0108` a length on `R`, `E0404` `R` not alone in its bar. `E0301` is reused for the two first-event cases.

| Fixture | Source | Code | Position | Message | Help |
| --- | --- | --- | --- | --- | --- |
| 018-E0107-octave | `melody: C4/4 r4/4 D E` | E0107 | 1:14 | a rest has no octave | write `r/4` |
| 018-E0108-length | `melody: R/1` | E0108 | 1:9 | `R` rests a whole bar and takes no length | write `R`, or `r/1` for a rest of one whole note |
| 018-E0404-alone | `melody: C4/4 R D E` | E0404 | 1:14 | `R` must be alone in its bar | give it a bar of its own with `\|`, or write a rest of one length, such as `r/4` |
| 018-E0301-first-rest | `melody: r D4/4 E F G` | E0301 | 1:9 | the first rest of a staff line needs a length | write `r/4` |
| 018-E0301-octave-after-rest | `melody: r/4 D E F` | E0301 | 1:13 | the first note of a staff line needs an octave | write the octave after the letter, such as `D4` |

The existing E0301 (`the first note of a staff line needs an octave and a length`, for `melody: D E F`) does not change.

After one of these errors the compiler reads the rest of the line sensibly (`R/1` is read as `R`; a rest with an octave keeps its length; a bar with a misplaced `R` is not also length-checked), so there is exactly the one diagnostic shown (principle L11(3)).

### 019 a staff left out of a block

New code `H0302` (a hint: the piece compiles). Message `<label> has no line for <staff>, so <staff> rests`, where the label is the block's, as `E0309` printed it (`block 1`, `block 1..2`, `the music`). Help: ``write `<staff>: R` to rest on purpose``. Position: the block's first character, as `E0309` had it (confirmed at implementation).

**019a-omitted-staff**
```
part vn violin
part vc cello
block 1 {
  vn: C4/1
}
```
Notes: vn, bar 1, start 0, length 1, C4 (60). `expected.rests`: vc, bar 1, start 0, length 1, fullbar. Hint: H0302 at 3:1, "block 1 has no line for vc, so vc rests", help "write `vc: R` to rest on purpose".

**019b-omitted-two-bars**
```
time 3/4
part vn violin
part vc cello
block 1..2 {
  vn: C4/2. | D/2.
}
```
Notes: vn bar 1 start 0 length 3/4 C4 (60); vn bar 2 start 3/4 length 3/4 D4 (62). `expected.rests`: vc, 1, 0, 3/4, fullbar; vc, 2, 3/4, 3/4, fullbar. Hint: H0302 at 4:1, "block 1..2 has no line for vc, so vc rests", help "write `vc: R` to rest on purpose". One hint, not one per bar.

**019c-written-silence**
```
part vn violin
part vc cello
block 1..2 {
  vn: C4/1 | D/1
  vc: R | R
}
```
Notes: vn bar 1 C4 (60), start 0, length 1; vn bar 2 D4 (62), start 1, length 1. `expected.rests`: vc, 1, 0, 1, fullbar; vc, 2, 1, 1, fullbar. No diagnostics.

### Changes to approved 0.1 expectations (approved by this contract, L10)

| Fixture | Before | After |
| --- | --- | --- |
| 011-E0208 | `melody: C4/2 r/2` gives E0208 "rests arrive in 0.3" at 1:14 | Rests are valid, so the fixture's source becomes `melody: C4/2~ C4/2` and expects E0208 at 1:13, message "ties arrive in 0.4", no help (the tie error as the compiler gives it today). E0208 is still tested, now on ties |
| 011-E0309 | An error: `block 1 has no line for vc`, help "every staff appears in every block; rests arrive in 0.3", no output | No error. The same source compiles, with the hint of **019a**: it gains `expected.notes`, `expected.rests` and the hint as its `expected.diagnostics` |
| 011-E0403 | E0403 at 1:16 "bar 2 of melody is empty", help "rests arrive in 0.3" | Same code, position and message; the help becomes "write `R` for a bar of silence" |

The spec's rule R5 changes from "Missing staff … a silent staff cannot be written" to "a staff left out of a block rests (hint H0302)". The bar grammar becomes `bar = { NOTE | REST } ;`.

### Playground browser tests

| # | Steps | Expected |
| --- | --- | --- |
| P14 | Type `melody: C4/4 r D E` | The score draws three notes and one rest (the implementer finds Verovio's marker for a rest and records the selector in `progress.md`). The MIDI that `window.zhiyinPlayground.compile` returns, read with the playground's own reader, has three notes starting at 0, 1.0 and 1.5 seconds (tempo 120): the silence is in the sound |
| P15 | Type `time 3/4` ⏎ `melody: R \| C4/2.` | One whole-bar rest is drawn in bar 1 (the implementer records the marker) and one note; the note starts at 1.5 seconds |
| P16 | Type `melody: C4/4 _/4 E/2` | Two notes are drawn and **no** rest; the second note starts at 1.0 second |
| P17 | Type `part vn violin` ⏎ `part vc cello` ⏎ `block 1 {` ⏎ `  vn: C4/1` ⏎ `}` | The problems panel lists one item with code H0302 and severity hint; the score is drawn with two staves (the cello's bar is a whole-bar rest) |

`./verify` layer 8 requires its browser tests by name. The required list changes from P1–P5 and P7–P13 to P1–P5 and P7–P17. That is a change to `tools/verify.py`, approved here, made in F29.

### "What's new" for 0.3 (F29)

The 0.3 entry has four items, each with an example that compiles with no error (P7 checks that):

| Topic | Example |
| --- | --- |
| Rests | `melody: C4/4 r D E` |
| Whole-bar rest | `time 3/4` ⏎ `melody: C4/4 D E \| R \| F/2.` |
| Hidden rest | `melody: C4/4 _/4 E/2` |
| A staff left out | `part vn violin` ⏎ `part vc cello` ⏎ `block 1 {` ⏎ `  vn: C4/1` ⏎ `}` |

## 7. Done means

All seven features (F24 to F30) pass `./verify` with evidence; the evaluator's findings are fixed or accepted by Marshall; `MESSAGES.md` is written and Marshall has said which rewrites to apply, now or in 0.4; `VERIFY.md` is written; Marshall completes it at Gate B; the version is set to 0.3.0 in the same commit as his approval, the playground builds to `/v0.3/`, and the tag `v0.3.0` is made only when Marshall asks.
