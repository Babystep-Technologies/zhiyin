# Progress log, version 0.3

## 2026-12-19 Gate A: contract approved

- Marshall approved the 0.3 contract ("approve 0.3 contract, let's go!"), with decisions L1 to L11. The hidden rest `_` was dropped from 0.3 at his request (it returns with voices in 1.1), and the draft was renumbered before approval.
- `features.json` created from section 5: F24 to F29, all `"passes": false`.
- Next: F24, rests with a written length.

## 2026-12-19 F24: rests with a written length

- **Changed:** `r/4`, `r/8.` and a bare `r` are rests; a bare `r` takes the line's running length (so `C4/4 r D E` is four quarters). The Core IR gains `EventKind::Rest { length, written, style }` with `RestStyle::Normal | FullBar` and invariant 7 (a full-bar rest fills its bar), with unit tests. MusicXML writes `<rest/>` with type and dots; MIDI writes nothing for a rest, so later notes start later. Rests count toward the bar sum, so `017h-short` and `017h-long` give the same E0401 and E0402 as for notes. `_` gives E0208 "hidden rests arrive in 1.1".
- **Harness:** `tools/oracle.py` reads `expected.rests` and music21's rests, fails if a score with rests has no `expected.rests` or if a MIDI note sounds inside a rest. I checked it on copies of 017a: a rest at the wrong time, a missing file, a wrong style and a mismatched note each fail layer 5.
- **Evidence:** `./verify` PASS 645/645 and `--selftest` PASS 2/2 at 45fc606. Every new snapshot was read: in `017a` the notes sound at 0, 1920 and 2880 ticks (960 per quarter), in `017b` at 0, 1440 and 1920, in `017c` at 0 and 3360.
- **Sequencing surprise:** the contract puts the re-pointing of `011-E0208` (from "rests arrive in 0.3" to "ties arrive in 0.4") in F27, but that fixture fails the moment `r/2` is valid, which is F24. I made the change here; the contract already approves it (L9), and `features.json` still lists it under F27.
- **Left for later features:** a bare `R` still says "rests arrive in 0.3" until F26; the E0301 rule for a first rest with no length is in place (the approved message) but its fixture and the octave-only message come in F25; `E0309` and the E0403 help change in F27 and F26.
- **Next:** F25, carried rests and the first-event rules.

## 2026-12-19 F25: carried rests and the first-event rules

- **Changed:** rests take the running length and never change the running octave (`C5/4 r D E` gives D5 and E5, `017f`); a rest does not clear the bar's accidental state, so `F#4/2 r/2 | F/1` still gets its courtesy natural in bar 2 (`017g`). New **E0107**: a rest written with an octave (`r4/4`, or `r4` inside a bar) reports "a rest has no octave" with the fix written from the person's own text (`write `r/4``), and is read as a rest of its length, so no bar-sum error follows. New **E0301** forms: a first rest with no length, and a first note with no octave when a rest before it supplied the length.
- **Evidence:** `./verify` PASS 675/675 and `--selftest` PASS 2/2 at a8db793. Every new snapshot was read: `017f` sounds keys 72, 74, 76 at 0, 1920, 2880 ticks; `017g` has the sharp, then the natural in parentheses in bar 2.
- **Surprises:** (1) Three of the five fixtures passed before any F25 code, because F24 had already carried the running length, kept the accidental state across rests and produced the first-rest error. (2) My first octave-only E0301 was too broad and broke the approved 0.1 fixture `005c-first-note` (`melody: C/4 D E F`, whose wording says "an octave and a length" although the length is written). I narrowed the new message to the contract's case, a length supplied by a rest, so no approved expectation changed. The 0.1 wording is a candidate for the F29 message audit. (3) My first `r4` check read a part named `r4` as a rest with an octave; the lexer cannot tell a header line from a bar, so a bare `r4` is now judged by the parser inside a bar, and a unit test keeps `part r4 violin` working.
- **Next:** F26, the whole-bar rest `R`.

## 2026-12-19 F26: the whole-bar rest R

- **Changed:** `R` is one bar of silence: in the Core IR a full-bar rest as long as its bar (3/4 in `017d`, a whole note in `017e`), in MusicXML `<rest measure="yes"/>` with a duration and no type. **E0108** (`R/1`: "`R` rests a whole bar and takes no length") reads the word as `R` afterwards; **E0404** (`C4/4 R D E`: "`R` must be alone in its bar") skips the bar's length check, so each gives exactly one diagnostic. `R` changes neither the running length nor the octave. `011-E0403` keeps its code, position and message; its help is now `write `R` for a bar of silence` (approved in the contract, L5).
- **Evidence:** `./verify` PASS 699/699 and `--selftest` PASS 2/2 at ced4364. Every new snapshot was read: `017d` plays C D E at 0, 960, 1920 ticks and F4 at 5760 for 2880 (the middle bar silent); `017e` starts C4 at 3840. music21 read the full-bar rest as 3/4, and the schema check accepted it.
- **Edge cases tried:** `R` in 6/8; `R | R | R`; `R R` and `R C4/1` (one E0404 each); `R` as a cello's line in a block (compiles). Multi-bar rests (`R x8`) are out of scope and currently say "`x8` is not a note"; a friendlier message belongs in the F29 audit, as does the message for a stray word such as `R4`, which now falls to "`R` is not a note letter" because the old "rests arrive in 0.3" for any `R...` word is gone.
- **Still stale:** `E0309`'s help still says "rests arrive in 0.3" until F27.
- **Next:** F27, a staff left out of a block.

## 2026-12-19 F27: a staff left out of a block

- **Changed:** a staff with no line in a block, where the block has other lines, gets one full-bar rest per bar and the hint **H0302** ("block 1 has no line for vc, so vc rests", help "write `vc: R` to rest on purpose"), once per block per staff, so `019b` (two bars) has one hint. `E0309` is no longer produced for that case. `011-E0309` is now the compiling piece with the `019a` hint (approved in the contract). A mistyped staff name still gives only its `E0307`, with no hint. The spec's grammar, R5, `EventKind`, invariant 7, the 0.3 row and open question 10 are updated.
- **Evidence:** `./verify` PASS 717/717 and `--selftest` PASS 2/2 at 85efede. Every new snapshot was read: `019b`'s cello part is two `measure="yes"` rests of 3 divisions each in 3/4, and the violin notes sound at 0 and 2880 ticks.
- **Decision I made and asked about (QUESTIONS.md Q1):** the contract is silent on a block with no lines at all. I kept `E0309` for it (new help: `give the block a line, such as `vc: R``), because `block 1..4000000000 {` ⏎ `}` would otherwise ask for billions of rests. The cap also holds when other lines make the range wrong: rests are only built when no error has been found, so `block 1..4000000000` with a one-bar line gives just E0303, instantly.
- **Surprise:** `019c` (written `R | R` for the cello) passed before any F27 code, since F26 already made `R` work.
- **Next:** F28, the playground's What's new for 0.3 and browser tests P14 to P16.

## 2026-12-19 F28: What's new for 0.3, and P14 to P16

- **Changed:** the 0.3 What's new entry (Rests, Whole-bar rest, A staff left out), each with its contract example. `playground/tests/rests.spec.mjs` holds P14 to P16. `tools/verify.py` requires P1-P5 and P7-P16. **P7 now fails only on errors** (Q2, option A, Marshall: "go ahead with A"), because the left-out-staff example compiles with the hint H0302.
- **Verovio markers (recorded as the contract asks):** a rest is `g.rest`; a whole-bar rest is `g.mRest`; notes `g.note`; staves `g.staff`. P14: 3 notes, 1 `g.rest`, MIDI starts 0, 1.0, 1.5 s. P15: one `g.mRest` in the first `g.measure`, one note at 1.5 s. P16: one diagnostics item (H0302, hint), 2 staves, one `g.mRest`.
- **Evidence:** `./verify` PASS 720/720 and `--selftest` PASS 2/2 at f6b18f8.
- **Surprise:** all three new tests passed on the first run, with exact counts asserted, so the selectors were right the first time.
- **Next:** F29, the message audit (`MESSAGES.md`) and the message-style unit test.

## 2026-12-19 F29: message audit and style test

- **Changed:** `loops/0.3/MESSAGES.md` lists every diagnostic against L10 with 16 numbered proposals (M1 to M16), none applied. `crates/zhiyin/tests/message_style.rs` checks the 0.3 codes (E0107, E0108, E0404, E0301 forms, E0309, E0403, H0302): help present, no compiler words, lower case, one sentence, no full stop, and exactly one message per mistake; a third test proves the check itself fails on a bad message.
- **The test found a fault in my own work:** an empty block with two parts gave two E0309 messages (one per staff). It now gives one, "block 1 has no lines". No approved fixture covers it.
- **Evidence:** `./verify` PASS 720/720 and `--selftest` PASS 2/2 at 0fa1f95.
- **Next:** the evaluator for 0.3, then `VERIFY.md` and Gate B. Marshall chooses which of M1 to M16 to apply, now or in 0.4.

## 2026-12-19 F29 (second commit): the approved message rewrites

- **Applied:** M1, M2, M12, M13, M16 and all of M3 to M11, as Marshall approved them. 21 approved expectations and their snapshots changed: help text added, plus the message text of E0301 (`005c-first-note`, `012-first-note-alone`) and E0305. M14 and M15 were not chosen.
- **Wording notes:** M1 and M2 name the missing amount as a note ("a quarter note of silence", "a dotted quarter note", or "5/8" when no single note fits) and write the rest from it (`r/4`, `r/4.`, `r/2 r/8`). E0301 also gives help when both the octave and the length are missing (`write both after the letter, such as C4/4`).
- **Evidence:** `./verify` PASS 720/720 and `--selftest` PASS 2/2 at 4503f53. Every changed diagnostics snapshot was read: only the lines above changed.
- **Flaky test:** one earlier full run failed `P8` (share link follows edits) while nothing it touches had changed; the next run passed 720/720. Worth watching in the evaluator step.
- **Next:** the evaluator for 0.3, then `VERIFY.md` and Gate B.

## 2026-12-19 Evaluator findings (loops/0.3/EVALUATION.md) and what was done

The evaluator found no blocker and no major defect (150 hand inputs, a 3,000-input fuzz, music21 and mido agreeing, WASM identical to the CLI). Marshall decided on its minor findings ("Yes fix them all now" for E01 to E04, E06, E09, E11; E05 to 0.4; E07 yes; E08 to 0.4):

- **E01 fixed:** the E0401 rests are found by an exact search (fewest written lengths, up to six). A brute-force run over 266 random short bars found 0 wrong sums (it was 57 of 393). Ten amounts cannot be written at all (1/256 and the like); there the help gives the amount and no "such as".
- **E02, E03, E04, E11 fixed:** `_/4` helps with `r/4`; a bare `r4` with `r/4`; a long bar says "shorten the bar by …"; a lone `R` in a longer block says to write one `R` per bar.
- **E06, E09 fixed:** the 0.1 Blocks entry; spec R7.
- **E07 fixed:** P7 requires the 0.3 topics (checked by a mutation: renaming one topic fails P7); `000-harness-broken-rests-wrong` and `-missing` prove layer 5 catches a wrong and a missing `expected.rests`.
- **Deferred to 0.4 (Marshall):** **E05** (`r.` and `rest` still say "is not a note"; there is no 0.4 contract yet, so it goes on the 0.4 candidate list with the next message audit) and **E08** (MIDI drops a trailing rest). **E10** (header says 0.2) is part of Gate B.
- **Evidence:** `./verify` PASS 756/756 and `--selftest` PASS 4/4 at 71b1c20.
- **Next:** `loops/0.3/VERIFY.md` for Marshall's Gate B.

## 2026-12-19 E05 fixed, E08 and E10 decided

- **E05 fixed now (Marshall: "fix it now with more helpful texts"):** `r.` says "write `r/4.` for a dotted quarter rest" (`r..` the double-dotted form); `rest` says "write `r` for a rest, or `r/4` for a quarter rest". Two fixtures (`020-E0105-dotted-r`, `020-E0206-rest-word`). `./verify` PASS 768/768 and `--selftest` PASS 4/4 at 0040a8c.
- **E08 goes to 0.4 (Marshall: "put the fix as part of 0.4"):** end the MIDI file at the end of the last bar, so a final rest is heard (`melody: C4/4 D E r` sounds 1.5 s today, 2.0 s intended). This changes the sound contract (L7), so it must be written into the 0.4 contract.
- **E10 (Marshall: "playground header should update to 0.3 once verify is complete"):** after Marshall completes `VERIFY.md` and approves, the version in `Cargo.toml` becomes 0.3.0 in the same commit, which updates the header and the `/v0.3/` share links.
- **Next:** `loops/0.3/VERIFY.md`.

## 2026-12-19 Gate B: 0.3 approved

- Marshall completed `VERIFY.md` and approved: "approve 0.3!". The version is now 0.3.0 (`Cargo.toml`, `Cargo.lock`, the playground heading), commit d3762a5. `./verify` PASS 768/768 and `--selftest` PASS 4/4 at the new version, after Marshall stopped his own playground server that held port 4173 (the first run failed every playground test for that reason).
- No `v0.3.0` tag: it is made only if Marshall asks.
- **For 0.4:** E08 (end the MIDI at the last bar, so a trailing rest is heard) goes in the 0.4 contract; M14 (leap hint wording) was not chosen.
