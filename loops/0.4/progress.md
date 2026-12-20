# Progress log, version 0.4

## 2026-12-19 Contract drafted

- `CONTRACT.md` drafted (decisions T1 to T11, features F30 to F34), waiting for Marshall's Gate A. `features.json` is a draft (`"status": "draft"`). Nothing is built.
- Carried in from 0.3: E08 (MIDI ends with the score, T8). Left out on purpose: `zy render` (T9, needs Marshall's decision) and the marketing site.

## 2026-12-19 Contract revised: the automatic split

- Marshall asked for the automatic split in 0.4 ("yes let's include in the 0.4"): a note that runs past its bar is split at the barline and tied (decision T12, fixtures `024a` to `024f`, hint `H0401`, browser test P21). Features are now F30 to F35 (the MIDI end is F34 and the playground F35). Still a draft.
- Ties across blocks were not asked for and stay out of scope (an open question in the conversation).

## 2026-12-19 Draft revision approved; ties across blocks decided

- Marshall approved committing the revised draft ("I approve your action"). That approves the draft revision only, not 0.4: Gate A is still to come.
- Ties across blocks stay out of 0.4. The rule to design with `form` in 1.2 (Marshall: "this sounds good to me"): a tie is checked at each join in the order the music is played. Recorded in section 3 of the contract.

## 2026-12-19 Gate A: contract approved

- Marshall approved the 0.4 contract ("approve 0.4"), with decisions T1 to T12 and the expected results of section 6. `zy render` stays out of 0.4 (T9, option A); ties across blocks wait for `form` (1.2); the automatic split (T12) is in. `features.json` is now `"status": "approved"`: F30 to F35, all `"passes": false`.
- Next: F30, ties within a bar.

## 2026-12-19 F30: ties within a bar

- **Changed:** `~` right after a note (`C4/2~`) ties it to the next note of the same pitch; chains work. Core IR: `Note { pitch, written, tied }`, `tied` left out of the JSON when empty (every existing IR snapshot unchanged); invariants 2 and 8 as in the contract; `as_note_pieces()` and a summed `length()`. MusicXML: one `<note>` per piece with `<tie>` and `<tied>`, divisions computed over pieces, no accidental on a continuing piece. MIDI: one note of the total length. `tools/oracle.py` joins music21 notes linked by a tie (T6). Spec: the `EventKind` sketch and invariants 2 and 8.
- **Evidence:** `./verify` PASS 792/792 and `--selftest` PASS 4/4 at ecf7dd5. Every new snapshot was read: 021a sounds D at 960 for 2880 ticks; 021c one C of 3840; 021d C for 2400 then D at 2400 for 1440; 021i one C at 960 for 1920 with two rests. The IR snapshots hold `tied` only where a tie was written (021c: a quarter, then a quarter and a half). A mutation check (MIDI cut to the first piece) made verify fail.
- **Surprises:** (1) `011-E0208` already passed with `melody: [C4]/1` at 1:9, as the contract expected. (2) The MusicXML divisions had to be computed from each written piece, not from the note's total, or an eighth tied to an eighth would not be a whole number of divisions.
- **Interim behaviour (changed in F32):** a tied note followed by a note of a different pitch is not joined and gives no error yet; a `~` at a line's end or before a rest is dropped. A doubled `~` reads as a malformed note until `E0109` arrives.
- **Next:** F31, ties across a barline and accidentals through ties.

## 2026-12-19 F31: ties across a barline and accidentals through ties

- **Changed:** a note right after a `~` on the same letter and octave keeps the tied note's alteration, whether carried by the key, a written sign or an earlier tie, and does not enter the bar's signs (A4). MusicXML: a continuing piece prints no sign; a tied-over note that sounds away from the key counts as altered at the barline, so the next plain note of that letter and octave gets the reminder, also after a tie chain over several bars. Spec A4 and its prose.
- **Evidence:** `./verify` PASS 816/816 and `--selftest` PASS 4/4 at 1888970. Every new snapshot was read: 021b sounds D at 960 for 2880 ticks and E, F at 3840 and 4800; 021e and 021f sound one F-sharp (66) and one F (65) of 7680 ticks, with the sign in bar 1 only; 021g prints a sharp in bar 1, no sign on bar 2's tied piece and a natural in parentheses on bar 2's second F. I also tried a three-bar chain (`F#4/1~ | F/1~ | F/1 | F/1`: sign in bar 1 only, a parenthesised natural on the fourth bar's F) and a key sharp (`key G major`, `F4/1~ | F/1`: both F-sharp, no signs).
- **Surprises:** `021b` and the reminder in `021g` already worked after F30; only the carried alteration (021e to 021g) needed new code.
- **Next:** F32, the tie errors `E0109`, `E0313`, `E0503`.

## 2026-12-19 F32: the tie errors

- **Changed:** **E0109** (a `~` after a space, doubled, or on a rest) is read as a tie on the note before, or the rest, so no second error follows. **E0313** (the tie has no note to join: line or block end, or a rest or `R` follows) quotes the note as written. **E0503** (the joined note's pitch differs) names both pitches, with `=` for a natural the key would alter (`F=4` against `F#4`). The F30 stopgap (a mismatched or dangling tie dropped silently) is gone. New file `crates/zhiyin/tests/message_style_0_4.rs` checks the new codes. Spec: the NOTE grammar line and a rule R10.
- **Evidence:** `./verify` PASS 864/864 and `--selftest` PASS 4/4 at 28b00f8. All eight new diagnostics matched the contract's text and positions on the first run (the fixtures had failed before the code).
- **Edge cases tried:** `~ C4/1` (E0109 at 1:9, generic help); `C4/2~~~ C/2` (one E0109); `C4/2~ R` (only E0404: the misplaced `R` already skips its bar); `C#4/2~ Db4/2` (E0503, naming both spellings); `tempo 90~` (E0202, as before); a tie before a note in the next bar of a different pitch (E0503 in addition to the bar-sum errors my own bad input caused).
- **One choice:** a stray `~` after a note that already has one reads as a stray tie with generic help ("write `~` right after the note it joins"), not "only once". Rare; the F29-style audit can reword it.
- **Next:** F33, the automatic split.

## 2026-12-19 F33: the automatic split

- **Changed:** the last note of a bar that runs past the barline, but not past the whole next bar, is cut there and tied, each side in the fewest notes (5/8 is a half and an eighth; 3/4 is a dotted half). The held part counts first in the next bar's check. Hint `H0401` quotes the note and shows the tie written by hand. Rests, `R`, the last bar of a line, an empty or `R` next bar and overruns of two barlines stay errors as before. Spec rule R11.
- **Stopped once (Q1):** two expected results in the contract were wrong (024f's help against T12's "fewest notes"; 024c's position 3:9 on a line that does not exist). Marshall chose option A for both; the contract is corrected with his words quoted.
- **Evidence:** `./verify` PASS 900/900 and `--selftest` PASS 4/4 at 63d5ad5. Read: 024a D at 960 for 2880 ticks, a half tied to a quarter; 024b three tied D pieces (half, eighth, dotted quarter); 024f a sharp in bar 1 only, a dotted half then a quarter, no sign on the held piece.
- **Open:** Q2, the draft revision for `zy render` (`REVISION-1-DRAFT.md`), waits for Marshall.
- **Next:** F34, the MIDI end.

## 2026-12-19 F34: the MIDI file ends with the score

- **Changed:** every track's end-of-track is at the end of the last bar (`end_tick` in `zy-midi`); the dump ends with `end <ticks>`. `tools/oracle.py` compares the MIDI's end (longest track, in whole notes) with the score's end from music21. The playground's `readMidi` still returns the array of notes and now also sets `notes.end` (seconds); Play waits for it. Spec: "Where the file ends". Fixtures 023a (ends at 3840) and 023b (`R` alone: no notes, ends at 3840).
- **Evidence:** `./verify` PASS 912/912 and `--selftest` PASS 4/4 at b47a8ce. All 54 changed `__midi` snapshots differ by exactly one added `end` line (checked with `git diff --numstat`: 1 insertion, 0 deletions each). Spot checks: 017a 3840, 017d (three bars of 3/4) 8640, 019b (two bars of 3/4) 5760. The contract said 43 snapshots; 11 more were added by F30 to F33.
- **Mutation checks:** ending every track at its last note made 023a fail layer 5 ("the MIDI file ends at 3/4 but the score ends at 1"). Ending only the part tracks did not fail, because the tempo track already ends at the score's end, and that is fine: the file's end is the longest track.
- **Surprise:** `./verify --fixture` reuses the built `zy`; a mutation needs `cargo build -p zy-cli` first or it checks the old binary.
- **Next:** F35, the playground (What's new for 0.4, P17 to P21).

## 2026-12-19 Revision 1: `zy render` added to 0.4

- Marshall: "approve the render revision". The draft is merged into the contract (Revision 1: R1 to R5, feature F36, fixtures 025a and 025b, T9 marked superseded) and the draft file is removed. F36 is added to `features.json` and is built last, after F35.
- **To confirm at F36:** R3 relies on a `verovio` command on the PATH. None is installed on this machine, and `./verify` uses the Python package instead. If F36 cannot get the program, it stops and asks.
- **Next:** F35, the playground.

## 2026-12-19 F35: the playground for 0.4

- **Changed:** `playground/src/whatsnew.mjs` has a 0.4 section with the four topics `tie`, `tie-barline`, `tie-sign`, `tie-auto`; P7 requires them; new `playground/tests/ties.spec.mjs` holds P17 to P21; `tools/verify.py` requires P1 to P5 and P7 to P21. The playground heading stays 0.3 until Marshall approves 0.4 (then 0.4.0 in the same commit).
- **Evidence:** `./verify` PASS 917/917 and `--selftest` PASS 4/4 at c311390; P17 to P21 each ran and passed in layer 8.
- **How the tests observe things (recorded as the contract asks):** Verovio draws a tie as `g.tie` (and a note as `g.note`). P20 wraps `window.setTimeout` before the page loads and looks for the stop timer Play sets: 2100 ms, which is the 0.05 s lead-in plus the file's 2.0 s end plus the 50 ms margin; the reader's end comes from `readMidi(...).end`. P19 uses the `stale` state of the score for "last good score stays".
- **Mutation check:** making Play wait only for the last note (not the file's end) failed P20 and nothing else.
- **Next:** F36, `zy render`. R3 needs the `verovio` program; none is installed here, so F36 starts by checking whether it can be had.

## 2026-12-19 F36: zy render

- **Changed:** `zy render <file.zy> --out <dir>` in `crates/zy-cli`; it runs the `verovio` program (`--all-pages --xml-id-checksum`) in a scratch folder and moves the pages to `score.svg`, `score-2.svg`, and so on. An error: diagnostics printed, nothing written, exit 1. No `verovio`: a plain message, exit 2. Fixtures `025a` and `025b` carry an `expected.render` file (`pages`, `notes`, `ties`, or `nothing`); `tools/verify.py` has a new check `7-zy-render` that runs it twice. Spec `cli.md`: the command, and the LGPL line (verovio is a separate program, not built into `zy`).
- **Evidence:** `./verify` PASS 931/931 and `--selftest` PASS 4/4 at 87ac7ab. Mutation checks: with the `verovio` program moved away the check failed with the install message (it does not skip); expecting 2 ties instead of 1 failed with "expected 2 ties, the SVG has 1".
- **Surprises:** (1) Homebrew would not install verovio (no bottle for this Mac; Command Line Tools too old), so I built 6.4.1 from source into `~/.local`. (2) Two runs of verovio gave different SVGs because it picks random element ids; `--xml-id-checksum` fixes it. (3) Verovio names pages `score_001.svg` only when there are several; `zy render` renames them to the contract's `score.svg`, `score-2.svg`. (4) The check adds `~/.local/bin` to the PATH it gives `zy render`, so it works from a shell that lacks it.
- **Open:** the CI step is a draft (`CI-VEROVIO-DRAFT.md`); until Marshall approves it, the main-branch job on GitHub fails layer 7 because `verovio` is not installed there.
- **0.4 features are all done.** Next: the independent evaluation, then `VERIFY.md` and Gate B.

## 2026-12-19 Evaluation of 0.4 and its fixes

- **Evaluator:** no blocker; 1 major, 6 minor, 8 notes (`EVALUATION.md`). Marshall: "fix all, approve the CI step".
- **Fixed:** E01 (oracle compares a joined piece's pitch and sign; `--selftest` 6/6 with two tampered-score cases, which fail against the old oracle), E02 and E03 (every misplaced `~` is one E0109), E04 (H0401 help keeps the writer's tie), E05 (spelling help), E06 (style test), E07 and E09 (spec), E12 (stale pages removed). New fixtures: 022-E0109-glued, -leading, -inside, -bar-rest, -before-barline, 022-E0503-spelling, 024g-split-own-tie. No existing snapshot changed.
- **CI:** the verovio build, cache and PATH steps are in `verify.yml` (main job only). It has not run on GitHub's Ubuntu runner yet; the first run may need a fix. Layer 7's `zy render` check counts `g.note` and `g.tie` elements in the SVG (answer to E11b); it proves counts and determinism, not pitch.
- **Left as they are (noted):** E08 diagnostic order, E10 the `r/1~` help names `r/2`, E11 (a, c, d), E13 playground builds to /v0.3/ until Gate B, E14 the command line prints no help line, E15 compile time grows with the square of the bar count.
- **Evidence:** `./verify` PASS 973/973 and `--selftest` PASS 6/6 at e2f2234. The stray server on port 4173 (a leftover of the evaluator's run) was stopped with Marshall's go-ahead.
- **Next:** `VERIFY.md` and Gate B.
