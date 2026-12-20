# Version 0.4 contract: ties, and sound that lasts as long as the score

**Status:** approved by Marshall at Gate A on 2026-12-19 ("approve 0.4"), with decisions T1 to T12 as written, including the 43 changed MIDI snapshots (T8) and the one changed 0.1 expectation (`011-E0208`). **Revision 1, 2026-12-19:** Marshall approved adding `zy render` to 0.4 ("approve the render revision"): decisions R1 to R5 below, feature F36, fixtures `025a` and `025b`. This replaces T9, option A. Also corrected the same day by his answers: the 024c position and the 024f help (section 6). Features F30 to F34 were built from the first approval; F35 and F36 follow.
**Process:** the same loop as 0.1 to 0.3: a contract approved by Marshall (Gate A), one feature per session checked by `./verify`, an independent evaluation, then `VERIFY.md` and Gate B. Scope: iteration 7 of the implementation plan (0.4 Dots and ties), plus `zy render` as added by Revision 1 (below), and without the marketing site, which Marshall put aside on 2026-12-19. Hosting the playground is not part of this contract: Marshall runs it himself.

## 1. Goal

A person writes a note that lasts longer than one written note can show. `C4/2~ C4/2` is one sound of a whole note, drawn as two half notes joined by a curve; a note can be held across a barline (`D/2~ | D/4`); and a length no single note can write, such as five eighths, becomes two notes tied. The score draws the tie, the sound plays one note, and the rules for accidentals follow printed music: a tie carries its sign into the next bar for the tied note only.

A note that runs past the end of its bar needs no explicit tie: `C4/4 D/2. | E/2` in 3/4 splits the D at the barline and ties it into bar 2 by itself, and says so in a hint (T12), as a score-writing program does.

Two smaller goals. The MIDI file now lasts exactly as long as the score, so a rest at the end of a piece is heard (finding E08 of 0.3, which Marshall put in 0.4). And every message this version adds follows the message principles of 0.3 (decision L10 of that contract, now T10).

Dotted lengths (`C4/4.`) have worked since 0.1, so the plan's "dotted lengths" needs nothing more.

## 2. In scope

- **Ties** (T1 to T5): `~` written right after a note joins it to the next note of the same pitch, within a bar or across a barline, as a chain of any length.
- **Automatic split** (T12): a note that runs past the barline into the next bar is split there and tied; a hint says so.
- **The Core IR** (T6): a note may be several written pieces that make one sound; invariant 2 is reworded and invariant 8 added.
- **Accidentals through ties** (T4, rule A4): the tied note carries its alteration across the barline and prints no sign; the next note of that letter and octave in that bar gets a reminder.
- **The score reading** (T7): one MusicXML note per written piece, with `<tie>` and `<tied>`. **The sound reading**: one MIDI note of the total length.
- **The MIDI file ends where the score ends** (T8, finding E08 of 0.3).
- **The checker** (T6, T8): `./verify` layer 5 merges tied notes before comparing and checks that every MIDI file ends with the score.
- **New errors and hint** (T3, T10, T12): `E0109` (a misplaced `~`), `E0313` (a tie with no note to join), `E0503` (tied notes of different pitch) and the hint `H0401` (a note was split at a barline). `E0208`'s "ties arrive in 0.4" goes.
- The playground's "What's new" gains the 0.4 syntax, with five browser tests (P17 to P21).

## 3. Out of scope (later versions)

`zy render` to PDF (Revision 1 does SVG only); ties between notes in different blocks, or from the last note of a line into the next block (the tie then reports `E0313`). Marshall agreed on 2026-12-19 to design this with `form` (1.2), where blocks are named, repeated and transposed: **a tie is checked at each join in the order the music is played**, so a block that ends on a tie can only be followed by a block that starts on the same pitch, and the form reports a tie error at any join where it does not. Until then the workaround is to put the bars on both sides of the held note in one block; ties in chords and per-pitch ties (0.5, with chords); a note that runs past more than one barline (the next bar must hold the rest of it; otherwise the bar is too long as today and the person ties it by hand); slurs, which look alike and mean something else (0.9); tied grace notes (0.7); ties between voices (1.1); a tie to a differently spelled note of the same sound, such as `C#4~ Db4` (an error: different spelling is a different note); SoundFont playback (0.5); the marketing site and the editor component for it (Marshall, 2026-12-19); hosting. Each later construct keeps its clear "arrives in 0.x" error.

## 4. Decisions needed at Gate A

| # | Decision | Proposal |
| --- | --- | --- |
| T1 | The tie symbol and where it goes | `~` written **directly after the note, with no space**: `C4/2~`. The next note on the line (after any number of `\|`) is the note it joins. A chain is `C4/4~ C/4~ C/2`. No other symbol; a `~` that is not directly after a note is `E0109` (T3) |
| T2 | What the joined note may write | It writes its own length as any note does (`D/2~ D/4`; a missing length carries). Its pitch must be the **same as the tied note's**: a plain letter takes the tied note's octave (as carrying already does) **and its alteration** (`F#4/1~ \| F/1` ties an F-sharp to an F-sharp, because the tie carries the sign; see T4). A written sign is allowed if it gives the same pitch (`F#4/1~ \| F#/1`). Any other pitch is `E0503`. Two notes of the same sound but different spelling (`C#4~ Db4`) are an error: the second must say the same note |
| T3 | The three new errors | **E0109** (lexical): a `~` that is not directly after a note: after a space, doubled, or on a rest (`r~`). The compiler reads it as a tie on the note before, or on the rest, so there is no second error. **E0313** (structure): the tie after a note has no note to join, because the line ends, a rest or `R` follows, or the block ends. **E0503** (pitch): the joined note's pitch differs from the tied note's. Messages and positions in section 6 |
| T4 | Accidentals through a tie (rule A4, courtesy rule K5) | The tied note carries its alteration across the barline, so the joined note **prints no sign**. The carry is for that note only: later notes of the same letter and octave in the bar start again from the key, and the **first such later note gets a reminder in parentheses** (the rule "after a tie that carried an alteration", spec accidentals rule 3), as a note after an altered bar does today. Within a bar, ties change nothing about signs: the second note of the pair prints none |
| T5 | Ties and the bar | Every written piece lies in one bar and the bar sums count each piece as they count a note (rule R6), so a tie never changes a bar check. A piece after `~` may be in the next bar (`D/2~ \| D/4`) or in the same bar |
| T6 | Core IR and harness | **Core IR (field added, invariants changed):** `Note { pitch, written, tied }`, where `tied: Vec<Duration>` holds the pieces tied on after `written`, in order (empty for an untied note, and left out of the JSON when empty, so every existing IR snapshot is unchanged). The note's length is the sum of all its pieces. **Invariant 2 becomes:** "every written piece lies inside one bar; a note reaches the next bar only through a tie". **New invariant 8:** "a tied note's pieces follow each other with no gap, and the note is one event in its voice". Invariants 1, 3, 4, 5, 6 and 7 are as before. **Harness:** `tools/oracle.py` joins music21 notes linked by a tie into one note (start of the first piece, sum of the lengths) before comparing with `expected.notes`, and checks that the MIDI has one note of that length. `expected.notes` has one row per sounding note: its bar is the bar it starts in. These protected changes are made in the feature that needs each |
| T7 | Score and sound | MusicXML: each piece is a `<note>` with the same pitch; the first has `<tie type="start"/>` and `<notations><tied type="start"/></notations>`, the last `stop`, a middle piece both; every piece has its own `<type>` and dots, and the joined piece prints no accidental (T4). MIDI: **one note** of the total length |
| T8 | MIDI ends with the score (finding E08) | The MIDI file's end (its end-of-track) is at the end of the last bar, so `C4/4 D E r` lasts 2.0 seconds at tempo 120, not 1.5. The snapshot dump of the MIDI gains a last line `end <ticks>`: **this changes every existing `__midi` snapshot** (43 files), by that one line. The oracle checks, for every compiling fixture, that the MIDI's length equals the length of the score. The playground's reader returns the file's end too, and Play stays on until then. Piano and other later instruments are unaffected |
| T9 | `zy render` (SVG and PDF), which the implementation plan puts at 0.4 | **Superseded by Revision 1 below: `zy render` (SVG) is in 0.4.** The original proposal read: leave it out of 0.4** and decide it separately. It needs a new dependency (the `verovio` Rust crate, which builds Verovio's C++ into the binary), LGPL-3.0 terms checked before binaries are shared, a C++ build tool on every machine and in CI, and a way to make PDF that the plan has not chosen. None of that touches ties. Options: **A** leave out, and give it its own small version or put it first in 0.5 (recommended); **B** make it the last feature of 0.4, after you approve the dependency and the licence check. Either way it is not built before you say so |
| T10 | Message principles | The principles of the 0.3 contract (L10) apply to every message and help line this version adds, and `crates/zhiyin/tests/message_style_0_4.rs` (a new file, so unprotected) checks them for the new codes as `message_style.rs` does for 0.3's. The audit of older messages is not repeated; M14 of 0.3 (the leap hint's wording) was not chosen and stays |
| T11 | Approval scope | Approving this contract also approves the one changed 0.1 expectation in section 6 (`011-E0208`), the 43 changed MIDI snapshots, the spec edits (grammar `NOTE = … [ "~" ]`, rule A4, courtesy rule 3, `EventKind::Note`'s `tied` field, invariants 2 and 8, the 0.4 row, the MIDI-end rule, the codes `E0109`, `E0313`, `E0503`, and a new rule R10 for ties), the T6 and T8 harness changes, the spec rule R11 and the code `H0401` (T12), and `tools/verify.py` requiring browser tests P1 to P5 and P7 to P21. Nothing else protected changes |
| T12 | A note longer than the rest of its bar (added at Marshall's request, 2026-12-19) | When the **last note that starts inside a bar** runs past the barline, the compiler **splits it at the barline and ties the pieces**, as if the writer had written the tie. The rest of the note is carried into the next bar, whose check counts it first: in 3/4, `C4/4 D/2. \| E/2` splits the D (a half note in bar 1, a quarter in bar 2) and bar 2 holds that quarter and the E. Each side of the barline is written with the fewest notes that add up exactly (5/8 is a half and an eighth, tied). **A hint `H0401`** is reported once per split note, so the writer sees what happened and how to write it themselves. The split happens only when: the note starts inside the bar; the held part ends inside the **next** bar (not beyond it); and the note is a note (a rest that runs past the barline is a bar-length error as today). Everything else stays an error as today: a note that starts at or after the barline (`C4/4 D E F G` is five quarters in 4/4); a note in the last bar of a line, which has no next bar; a note that would run past two barlines. The tied pieces are one sound with the sign carried (T4), like any tie |

### Revision 1: `zy render` (approved 2026-12-19)

Marshall, 2026-12-19: "`zy render` should be part of 0.4", then "approve the render revision". Decisions:

| # | Decision | Result |
| --- | --- | --- |
| R1 | What `zy render` does | `zy render <input.zy> --out <dir>` compiles the file and writes the score as pictures: `score.svg` (one file per page: `score.svg`, `score-2.svg` and so on). Errors are printed as `zy build` prints them, the exit code is 1, and nothing is written. SVG only (R3) |
| R2 | How the score is drawn | Verovio, the engraver the playground and `./verify` layer 7 already use. No engraver of our own |
| R3 | How Verovio is reached (the new dependency) | The `verovio` command-line program, found on the PATH. No new Cargo dependency and nothing bundled. When it is missing, `zy render` says so in plain words and exits 2. PDF is for a later version. **Availability to confirm at F36:** the Python `verovio` package that `./verify` uses may not provide a command, and no `verovio` program is on this machine's PATH today. If F36 finds it cannot get the program, it stops and asks Marshall (it is not replaced silently) |
| R4 | How it is verified | A new check in layer 7 runs `zy render` on the fixtures `025a` and `025b`: for `025a` the SVG exists, is well-formed XML, shows the expected notes and one tie, and two runs give identical files; for `025b` nothing is written and the exit code is 1. A missing Verovio makes the check fail, never skip. The implementer records in `progress.md` how notes and ties are counted in the SVG |
| R5 | Playground | No change |

Feature **F36** (section 5) is built last, after F35. It changes `crates/zy-cli`, `tools/verify.py` (the new layer-7 check, approved here) and the spec's command list.

## 5. Features

| ID | Feature | Fixtures | Depends on |
| --- | --- | --- | --- |
| F30 | Ties within a bar: parse `~`, the Core IR `tied` field and invariants 2 and 8, bar sums over pieces, MusicXML tie elements, one MIDI note, the oracle joining tied notes; "ties arrive in 0.4" goes and `011-E0208` is re-pointed at chords | `021a`, `021c`, `021d`, `021i`, `011-E0208` (changed) | F29 of 0.3 |
| F31 | Ties across a barline and accidentals through ties: the same pitch including the carried alteration, no sign on the joined note, the reminder on the next note | `021b`, `021e`, `021f`, `021g` | F30 |
| F32 | The tie errors `E0109`, `E0313`, `E0503`, with the style test | `022-E0109-space`, `022-E0109-double`, `022-E0109-rest`, `022-E0313-end`, `022-E0313-rest`, `022-E0313-block-end`, `022-E0503-pitch`, `022-E0503-key`, the style unit test | F31 |
| F33 | The automatic split (T12): a note that runs past the barline into the next bar is split and tied, `H0401`, the next bar's check counting the held part | `024a`, `024b`, `024c`, `024d`, `024e`, `024f` | F32 |
| F34 | The MIDI file ends with the score: the end-of-track, the `end` line in the dump (every `__midi` snapshot), the oracle's length check, the playground's reader and Play | `023a`, `023b`, every existing fixture (snapshots) | F33 |
| F35 | Playground: "What's new" for 0.4; browser tests P17 to P21; `tools/verify.py` requires P1 to P5 and P7 to P21; P7 requires the 0.4 topics | P17 to P21 | F34 |
| F36 | `zy render` (Revision 1): SVG from a `.zy` file with the `verovio` program, the new layer-7 check, the spec's command list | `025a-render-ties`, `025b-render-error` | F35 |

`./verify` layers 1 to 10 apply as before. Fixtures `021` to `024` are checked by layers 2 to 6, 9 and 10 and rendered by layer 7. The **look** of a tie (its curve above or below, across a barline, at a line break) is checked by the approved snapshots and by looking (`VERIFY.md`); layer 4 checks that the MusicXML is valid.

## 6. Expected results (to be approved)

Times are fractions of a whole note. Positions in diagnostics are `line:column`, both from 1. Where this contract says "confirmed at implementation", the implementer checks the position against the real source and asks Marshall (in `QUESTIONS.md`) if it differs; messages and help lines are exact. In `expected.notes` a tied note is **one row**: the bar it starts in, its start, its total length.

### 021 ties (all compile without diagnostics unless stated)

**021a-tie-in-bar** `melody: C4/4 D/2~ D/4`. The D is two pieces, a half and a quarter, one sound.

| bar | start | length | pitch | MIDI |
| --- | --- | --- | --- | --- |
| 1 | 0 | 1/4 | C4 | 60 |
| 1 | 1/4 | 3/4 | D4 | 62 |

**021b-tie-across-barline** `time 3/4` ⏎ `melody: C4/4 D/2~ \| D/4 E F`. The D starts in bar 1 and ends in bar 2.

| bar | start | length | pitch | MIDI |
| --- | --- | --- | --- | --- |
| 1 | 0 | 1/4 | C4 | 60 |
| 1 | 1/4 | 3/4 | D4 | 62 |
| 2 | 1 | 1/4 | E4 | 64 |
| 2 | 5/4 | 1/4 | F4 | 65 |

**021c-tie-chain** `melody: C4/4~ C/4~ C/2`. Three pieces, one sound.

| bar | start | length | pitch | MIDI |
| --- | --- | --- | --- | --- |
| 1 | 0 | 1 | C4 | 60 |

**021d-five-eighths** `melody: C4/2~ C/8 D/4.`. A length no single note writes.

| bar | start | length | pitch | MIDI |
| --- | --- | --- | --- | --- |
| 1 | 0 | 5/8 | C4 | 60 |
| 1 | 5/8 | 3/8 | D4 | 62 |

**021e-sharp-carried** `melody: F#4/1~ \| F/1`. The second F is an F-sharp because the tie carries the sign.

| bar | start | length | pitch | MIDI |
| --- | --- | --- | --- | --- |
| 1 | 0 | 2 | F#4 | 66 |

Printed: bar 1 has a sharp sign; bar 2's piece has **no sign** (it is tied).

**021f-natural-carried** `key G major` ⏎ `melody: F=4/1~ \| F/1`. In G major a plain F is F-sharp, but the tied F stays natural.

| bar | start | length | pitch | MIDI |
| --- | --- | --- | --- | --- |
| 1 | 0 | 2 | F4 | 65 |

Printed: bar 1 has a natural sign (required); bar 2's piece has no sign.

**021g-reminder-after-tie** `melody: C4/2 F#/2~ \| F/2 F/2`. The first F of bar 2 is the tied F-sharp; the second is a plain F, natural, and gets a reminder.

| bar | start | length | pitch | MIDI |
| --- | --- | --- | --- | --- |
| 1 | 0 | 1/2 | C4 | 60 |
| 1 | 1/2 | 1 | F#4 | 66 |
| 2 | 3/2 | 1/2 | F4 | 65 |

Printed: bar 1's F has a sharp; bar 2's first F (tied) no sign; bar 2's second F a **natural in parentheses**.

**021i-ties-and-rests** `melody: r/4 C4/4~ C/4 r`. A tie between two rests and a note, and a rest after it.

| bar | start | length | pitch | MIDI |
| --- | --- | --- | --- | --- |
| 1 | 1/4 | 1/2 | C4 | 60 |

`expected.rests`: melody, 1, 0, 1/4, normal; melody, 1, 3/4, 1/4, normal.

### 022 tie errors (each gives exactly the one diagnostic shown)

| Fixture | Source | Code and position | Message | Help |
| --- | --- | --- | --- | --- |
| 022-E0109-space | `melody: C4/2 ~ C/2` | E0109 1:14 | a tie goes right after its note | write `~` with no space, such as `C4/2~` |
| 022-E0109-double | `melody: C4/2~~ C/2` | E0109 1:14 | a note can be tied only once | remove the extra `~` |
| 022-E0109-rest | `melody: C4/4 r~ D E` | E0109 1:15 | a rest cannot be tied | remove the `~`, or write one longer rest, such as `r/2` |
| 022-E0313-end | `melody: C4/4 D E F~` | E0313 1:19 | the tie after `F` has no note to join | remove the `~`, or write the note it joins |
| 022-E0313-rest | `melody: C4/2~ r/2` | E0313 1:13 | the tie after `C4/2` has no note to join | remove the `~`, or write the note it joins |
| 022-E0313-block-end | `part vn violin` ⏎ `block 1 {` ⏎ `  vn: C4/1~` ⏎ `}` ⏎ `block 2 {` ⏎ `  vn: C4/1` ⏎ `}` | E0313 3:11 | the tie after `C4/1` has no note to join | remove the `~`, or write the note it joins |
| 022-E0503-pitch | `melody: C4/2~ D/2` | E0503 1:15 | `D4` is not the same pitch as the `C4` it is tied to | tie notes of one pitch, or remove the `~` to play two notes |
| 022-E0503-key | `key G major` ⏎ `melody: F4/1~ \| F=/1` | E0503 2:17 | `F=4` is not the same pitch as the `F#4` it is tied to | tie notes of one pitch, or remove the `~` to play two notes |

After `E0109` the word is read as a tie on the note before (or on the rest), and after `E0503` the tie is kept, so no bar-length or second tie error follows.

### 024 the automatic split (T12)

**024a-split-at-barline** `time 3/4` ⏎ `melody: C4/4 D/2. \| E/2`. The D starts in bar 1 and runs a quarter into bar 2.

| bar | start | length | pitch | MIDI |
| --- | --- | --- | --- | --- |
| 1 | 0 | 1/4 | C4 | 60 |
| 1 | 1/4 | 3/4 | D4 | 62 |
| 2 | 1 | 1/2 | E4 | 64 |

Hint **H0401** at 2:14: message "`D/2.` runs past the end of bar 1, so it is split and tied into bar 2", help "write the tie yourself, such as `D/2~ \| D/4`". Printed: a half D in bar 1 tied to a quarter D in bar 2.

**024b-split-in-pieces** `melody: C4/4. D/1 \| E/2 F/8`. The D is a whole note from 3/8: 5/8 fit in bar 1 and 3/8 go into bar 2. Five eighths is not one note, so bar 1 holds a half and an eighth.

| bar | start | length | pitch | MIDI |
| --- | --- | --- | --- | --- |
| 1 | 0 | 3/8 | C4 | 60 |
| 1 | 3/8 | 1 | D4 | 62 |
| 2 | 11/8 | 1/2 | E4 | 64 |
| 2 | 15/8 | 1/8 | F4 | 65 |

Hint **H0401** at 1:15: message "`D/1` runs past the end of bar 1, so it is split and tied into bar 2", help "write the tie yourself, such as `D/2~ D/8~ \| D/4.`". Printed: three D notes joined by two ties.

**024c-split-then-short** `time 3/4` ⏎ `melody: C4/4 D/2. \| E/4`. The held quarter and the E make only a half bar.

Exactly one diagnostic: **E0401** at 2:21 (the first note of the short bar; corrected from "3:9", a line that does not exist, by Marshall's answer to Q1 on 2026-12-19), message "bar 2 of melody lasts 1/2; 3/4 needs 1/4 more", help "add a quarter note of silence, such as `r/4`" (the hint is reported only for a piece that compiles; confirmed at implementation).

**024d-no-next-bar** `time 3/4` ⏎ `melody: C4/4 D/2.`. The last bar has no next bar to take the rest, so nothing changes from today.

Exactly one diagnostic: **E0402** at 2:14, message "bar 1 of melody lasts 1 whole note; 3/4 is 1/4 shorter", help "shorten the bar by a quarter note, or end it earlier with `|`".

**024e-too-long-to-split** `time 2/4` ⏎ `melody: C4/1. \| D/2`. The C would run past two barlines.

Exactly one diagnostic: **E0402** at 2:9, message "bar 1 of melody lasts 3/2; 2/4 is 1 whole note shorter", help "shorten the bar by a whole note, or end it earlier with `|`" (confirmed at implementation).

**024f-split-carries-sign** `melody: C4/4 F#/1 \| G/2 A/4`. The F-sharp runs a quarter into bar 2 and keeps its sign.

| bar | start | length | pitch | MIDI |
| --- | --- | --- | --- | --- |
| 1 | 0 | 1/4 | C4 | 60 |
| 1 | 1/4 | 1 | F#4 | 66 |
| 2 | 5/4 | 1/2 | G4 | 67 |
| 2 | 7/4 | 1/4 | A4 | 69 |

Hint **H0401** at 1:14, message "`F#/1` runs past the end of bar 1, so it is split and tied into bar 2", help "write the tie yourself, such as `F#/2.~ \| F#/4`" (three-quarters in bar 1 is one dotted half; corrected from a half and a quarter, by Marshall's answer to Q1 on 2026-12-19). Printed: a sharp on bar 1's F; no sign on bar 2's held piece.

Check of `024f`: bar 1 holds C (1/4) and F-sharp's first 3/4; bar 2 holds the last 1/4, G/2 and A/4.

### 025 `zy render` (Revision 1)

**025a-render-ties** `melody: C4/4 D/2~ D/4` (the input of `021a`). `zy render input.zy --out <dir>` exits 0 and writes `<dir>/score.svg`, well-formed XML that draws three note heads and one tie; running it twice gives identical files. `zy build` of the same input is unchanged.

**025b-render-error** `melody: C4/2~ D/2`. `zy render` exits 1, prints `E0503: Error 1:15 ...` as `zy build` does, and writes no `score.svg`.

### 023 sound that lasts as long as the score

**023a-trailing-rest** `melody: C4/4 D E r`.

| bar | start | length | pitch | MIDI |
| --- | --- | --- | --- | --- |
| 1 | 0 | 1/4 | C4 | 60 |
| 1 | 1/4 | 1/4 | D4 | 62 |
| 1 | 1/2 | 1/4 | E4 | 64 |

`expected.rests`: melody, 1, 3/4, 1/4, normal. The MIDI file ends at tick **3840** (2.0 seconds at tempo 120), not at 2880.

**023b-only-rest** `melody: R`. No notes (`expected.notes` has only its header); `expected.rests`: melody, 1, 0, 1, fullbar. The MIDI file has no note and ends at tick **3840**.

The MIDI snapshot dump gains a last line `end <ticks>`, where ticks is the number of bars times the bar length in ticks: `end 3840` for `017a-rest`, and for a piece of three bars of 3/4 `end 8640` (one 3/4 bar is 2880 ticks), and so on for every fixture.

### The one changed 0.1 expectation

| Fixture | Before | After |
| --- | --- | --- |
| 011-E0208 | `melody: C4/2~ C4/2` gives E0208 "ties arrive in 0.4" at 1:13 | Ties are valid, so the fixture's source becomes `melody: [C4]/1` and expects E0208 at 1:9, message "chords arrive in 0.5", no help (confirmed at implementation). E0208 is still tested, now on chords |

The spec's rule A4 and its courtesy rule 3 stop saying "from 0.4" and "will"; invariant 2 and the `EventKind` sketch change as in T6; a rule R10 states T1 to T3 and T5.

### Playground browser tests

| # | Steps | Expected |
| --- | --- | --- |
| P17 | Type `melody: C4/2~ C/2` | The score draws two notes and one tie (the implementer finds Verovio's marker for a tie and records the selector in `progress.md`). The MIDI that `window.zhiyinPlayground.compile` returns, read with the playground's own reader, has **one** note of 2.0 seconds starting at 0 |
| P18 | Type `time 3/4` ⏎ `melody: C4/4 D/2~ \| D/4 E F` | Five notes drawn and one tie across the barline. The MIDI has four notes: C at 0, D at 0.5 for 1.5 seconds, E at 2.0, F at 2.5 |
| P19 | Type `melody: C4/2~ D/2` | The problems panel lists one item with code E0503 and severity error; the last good score stays on screen |
| P20 | Type `melody: C4/4 D E r` | The reader's end of the file is 2.0 seconds, and the end Play schedules for stopping is 2.0 seconds after the lead-in (the implementer records how the test observes it in `progress.md`) |
| P21 | Type `time 3/4` ⏎ `melody: C4/4 D/2. \| E/2` | The score draws four notes and one tie across the barline. The problems panel lists one item with code H0401 and severity hint, and the score is current. The MIDI has three notes: C at 0, D at 0.5 for 1.5 seconds, E at 2.0 |

`./verify` layer 8 requires its browser tests by name. The required list changes from P1–P5 and P7–P16 to P1–P5 and P7–P21. That is a change to `tools/verify.py`, approved here, made in F35.

### "What's new" for 0.4 (F35)

The 0.4 entry has four items, each with an example that compiles with no error (P7 checks that, and requires the topics below):

| Topic | Example |
| --- | --- |
| `tie` | `melody: C4/2~ C/2` |
| `tie-barline` | `time 3/4` ⏎ `melody: C4/4 D/2~ \| D/4 E F` |
| `tie-sign` | `melody: F#4/1~ \| F/1` |
| `tie-auto` | `time 3/4` ⏎ `melody: C4/4 D/2. \| E/2` (compiles with the hint H0401) |

## 7. Done means

All seven features (F30 to F36) pass `./verify` with evidence; the evaluator's findings are fixed or accepted by Marshall; `VERIFY.md` is written; Marshall completes it at Gate B; the version is set to 0.4.0 in the same commit as his approval, the playground builds to `/v0.4/`, and the tag `v0.4.0` is made only when Marshall asks.
