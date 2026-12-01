# Version 0.1 evaluation

2026-11-30, at commit 0496c26. ./verify: PASS 341/341. ./verify --selftest: PASS 2/2.

## Summary

Not done yet. Every fixture and P1–P7 pass, and the two readings agreed on all 129 new inputs I wrote. Even so, `zy build` panics on one input, the Feedback button usually sends no link (P6 passes only because its test presses Share first), and the browser tests that check P1–P7 are not protected. Findings: **1 blocker, 2 major, 11 minor, 7 notes**.

Method: I wrote 129 probe sources outside the repository and worked out each expected result by hand from the contract and spec before building them. For each one I compared music21's reading of the MusicXML with mido's reading of the MIDI file (the agreement property), validated the MusicXML against the XSD, rendered it with Verovio, and compared the WebAssembly output byte for byte with `zy build`. I also fuzzed the WebAssembly build with 30,000 random sources and `zy build` with 1,500, and drove the playground in headless Chromium.

## Findings

### E01 · blocker · F11 · A bar range ending at 4294967295 panics `zy build`; WebAssembly gives a wrong message instead
**Input:**
```
block 1..4294967295 {
  melody: C4/1
}
```
and
```
block 0..4294967295 {
  melody: C4/1
}
```
**Expected:** One E0303 at 1:7, "block 1..4294967295 has 4294967295 bars; melody has 1". For the second input, E0304 at 1:7 and E0303. A broken input never panics (evaluator brief; spec "Diagnostics are data"). The CLI and the playground give the same output (spec, compile interface).
**Observed:** `zy build` exits 101:
```
thread 'main' panicked at crates/zhiyin/src/resolve.rs:235:20:
attempt to add with overflow
```
The second input panics at `resolve.rs:111:24`. The release WebAssembly build wraps around and does not trap, so for the second input the playground prints a false message: "block 0..4294967295 has 0 bars; melody has 1". The causes are `r.last - r.first + 1` (line 111) and `next_bar = start + count` (line 235), both u32 arithmetic with no overflow check.
**Kind:** code bug
**Suggested fixture:** `012-range-overflow`: the first input above. `expected.diagnostics` is E0303 at 1:7, "block 1..4294967295 has 4294967295 bars; melody has 1". Layer 10 would then also prove that the CLI and WebAssembly agree.

### E02 · major · F15 · The Feedback email carries no share link unless Share was pressed, and a stale link after edits
**Input:** Open the playground, type `melody: C4/4 D E F` and press Feedback. Then press Share, change the text to `melody: G4/1`, and press Feedback again.
**Expected:** Contract P6: "An email … opens (`mailto:`), with subject 'Zhiyin playground feedback' and the share link filled in the body", meaning the link to the piece on screen.
**Observed:** Before any Share, the link's `href` is the static `mailto:the author's address?subject=Zhiyin%20playground%20feedback`, with no body and no link. After Share and an edit, the body still holds the earlier link: checked in Chromium, `body contains old link: true`. In `app.mjs`, `setFeedback` runs only from the Share button, and `refreshFeedback` only from the Play button. `update()` calls neither. The P6 test (`share.spec.mjs`) calls Share before it presses Feedback, so it passes for the wrong reason. A tester reporting a bug would send no piece, or the wrong one.
**Kind:** code bug (and a test that passes for the wrong reason)
**Suggested fixture:** a browser test that fills the editor, waits for the score, presses Feedback without pressing Share, and requires the body to contain a link that decodes to the editor's current text. A second step edits the text, presses Feedback again, and requires the new text.

### E03 · major · F02 · The browser tests for P1–P7 and the snapshot test drivers are not protected
**Input:** Run `tools/protect.py`'s `violations()` on a change list (no commit made):
```
('D', 'playground/tests/share.spec.mjs')       -> []
('M', 'playground/tests/playground.spec.mjs')  -> []
('M', 'playground/playwright.config.mjs')      -> []
('M', 'crates/zhiyin/tests/fixtures.rs')       -> []
('M', 'crates/zhiyin/tests/codes.rs')          -> []
```
**Expected:** LOOP-DESIGN section 7 and CLAUDE.md: changing or weakening a test, expectation or verification tool needs `approved-by: Marshall`. P1–P7 are approved contract tests (section 6), and layer 8 is their only check.
**Observed:** `PROTECTED` covers `tests/fixtures/*/expected.*`, `tests/snapshots/*`, `tools/*`, `verify`, contracts and CI, but not `playground/tests/*`, `playground/playwright.config.mjs` or `crates/zhiyin/tests/*`. These are, respectively, the P1–P7 tests, the snapshot driver behind layer 3, and the "no 'arrives in feature'" test. `verify.py` records one check per Playwright test it finds and has no expected list, so deleting `share.spec.mjs` turns 341 checks into 338, all green, and the commit hook allows it. `fixtures.rs` could likewise stop asserting snapshots.
**Kind:** harness gap
**Suggested fixture:** add `playground/tests/*`, `playground/playwright.config.mjs` and `crates/*/tests/*` to `PROTECTED`. Make layer 8 require each of P1–P7 by name, and add a `harness_protection.rs` case for one of these paths.

### E04 · minor · F07 · After E0301, the stand-in length produces a bar error the author never caused
**Input:**
```
block 1 {
  melody: C/1
}
block 2 {
  melody: D4
}
```
**Expected:** Two E0301s, at 2:11 and 5:11, and nothing else. The code comment says "Stand-ins keep the rest of the line quiet after E0301", and the brief says errors don't cascade into noise.
**Observed:** The two E0301s, plus `E0401 5:11 'bar 2 of melody lasts 1/4; 4/4 needs 3/4 more'`. The 1/4 is the invented stand-in length (`resolve.rs:490`), not anything written. `melody: C4 D/4 E F G` likewise adds E0402 on top of E0301.
**Kind:** code bug
**Suggested fixture:** `melody: D4` → exactly one E0301 at 1:9.

### E05 · minor · F07 · The leap hint suggests octaves Zhiyin cannot write
**Input:** `melody: C0/2 A` (also `melody: D0/2 B`)
**Expected:** H0301 (spec R7 and open question 3). Its help names a pitch the author can write; octaves are 0–9 (contract section 2).
**Observed:** `H0301 1:14 'the carried octave makes A0, a sixth above C0' help='write A-1 for the third down'`, and for the second input `'write B-1 …'`. `A-1` would not even lex as a note.
**Kind:** code bug
**Suggested fixture:** `melody: C0/2 A` → H0301 with no help line, or a help line that names no octave below 0.

### E06 · minor · F08 · Bar-length messages give whole notes as bare integers
**Input:** `melody: C4/4 D E F G A B C5 D E F G`
**Expected:** A message that reads as a length, as in the spec's example "lasts 5/8; 3/4 needs 1/8 more".
**Observed:** `E0402 1:20 'bar 1 of melody lasts 3; 4/4 is 2 shorter'`. "3" means three whole notes, but next to "4/4" a reader takes it as 3 beats, which contradicts "2 shorter". The cause is `fmt_time` printing integers without `/1`.
**Kind:** code bug (misleading message)
**Suggested fixture:** this input → "lasts 3/1; 4/4 is 2/1 shorter", or wording Marshall prefers.

### E07 · minor · F16 · A title with a control character produces malformed MusicXML
**Input:** `title "a<BEL>b"` (byte 0x07 inside the string) ⏎ `melody: C4/1`
**Expected:** Either a diagnostic, or a valid score. A STRING is "any character except `"` or newline" (spec, lexical grammar), and a compiled score must pass layer 4.
**Observed:** It compiles with no diagnostics. xmllint reports `PCDATA invalid Char value 7`, and music21 fails with `not well-formed (invalid token)`. XML 1.0 forbids most C0 control characters, and `escape()` passes them through.
**Kind:** code bug (spec gap on which characters a string may hold)
**Suggested fixture:** this input → an error code for a control character in a string, or a score whose title has it removed.

### E08 · minor · F05 · A comment written right after a note is not a comment
**Input:** `melody: C4/1// note`
**Expected:** One whole C4. COMMENT is `"//" …` and the lexer takes the longest token (spec: maximal munch), and NOTE cannot contain `//`.
**Observed:** `E0104 1:9 '`C4/1//` is not a note'` and `E0206 1:16 '`note` is not a note'`. The lexer checks for `//` only at the start of a word.
**Kind:** code bug
**Suggested fixture:** this input → one note, C4 for 1, no diagnostics.

### E09 · minor · F05 · A UTF-8 byte-order mark makes any file fail
**Input:** the bytes `EF BB BF` followed by `melody: C4/1`
**Expected:** One whole C4. Windows editors often save a BOM, and the spec is silent, but the error should at least say what is wrong.
**Observed:** `E0105 1:1 '`﻿melody` is not a note, a name or a number'`. On screen, the backticks show what looks like plain `melody`.
**Kind:** code bug (spec gap)
**Suggested fixture:** this input → compiles like `008-one-line`.

### E10 · minor · F16 · Some block mistakes give a wrong or second E0209
**Input A:** `block 1 {` ⏎ `  melody: C4/1` ⏎ `block 2 {` ⏎ `  melody: D4/1` ⏎ `}`
**Input B:** `block 1` ⏎ `{` ⏎ `  melody: C4/1` ⏎ `}`
**Expected:** A: "this block has no closing `}`" at 1:1 (011-E0209-close). B: one E0209, "`block` needs `{` at the end of its line" (Q5: "one mistake gives one error").
**Observed:** A gives only `E0209 3:1 'inside a block, each line is a staff line'`, pointing at `block 2`. B gives that error at 1:1, then a second one, `E0209 2:1 'inside a block, each line is a staff line'`, at the `{`.
**Kind:** code bug
**Suggested fixture:** Input A → E0209 at 1:1, "this block has no closing `}`".

### E11 · minor · F13 · Clicking a problem puts the cursor in the wrong place after an emoji
**Input:** In the playground, type `melody: C4/4 D E F 🎵 x` and click the E0206 item (column 22).
**Expected:** The cursor lands just before `x`.
**Observed:** `selectionStart` is 21, before the space. Columns count Unicode characters (`lib.rs`), but `goTo` uses them as UTF-16 offsets, so each emoji or other astral character before the error moves the cursor one place too early.
**Kind:** code bug
**Suggested fixture:** a browser test that clicks this diagnostic and expects the text after the cursor to start with `x`.

### E12 · minor · F15 · The "What's new" dialog is cut off at phone width
**Input:** A 360 × 740 viewport. Open "What's new".
**Expected:** No horizontal scroll at phone width (progress.md claims this for F15).
**Observed:** The dialog is 320 px wide, but each `li`, `.text`, `.row` and `button.try` extends to 345 px. The dialog scrolls sideways, and "Try it" and the ends of lines are clipped ("…an octave and a length" is cut off). A screenshot shows it. The main page itself does not overflow.
**Kind:** code bug
**Suggested fixture:** a browser test at 360 px requiring the dialog's `scrollWidth <= clientWidth`.

### E13 · minor · F16 · Where E0310 points with top-level lines: the contract and the code disagree
**Input:** `melody: C4/1` ⏎ `melody: D4/1`
**Expected:** Contract section 6, after the 011 table: "With top-level staff lines, E0309 and E0310 point at the first staff line" (1:1).
**Observed:** `E0310 2:1 'melody already has a line in this block'`, at the duplicate line. That matches what 011-E0310 does inside blocks (3:3, the duplicate line, not the `block` keyword). The contract sentence, which comes from Q4, is consistent with E0309 but not with the E0310 fixture. No fixture covers this case.
**Kind:** spec or contract gap
**Suggested fixture:** after Marshall decides, this input → E0310 at 2:1 (my suggestion, which matches 011-E0310) or at 1:1.

### E14 · minor · F06 · Lengths with leading zeros are accepted
**Input:** `melody: C4/04 D E F`
**Expected:** E0103 at 1:11. The grammar has `BASE = "1" | "2" | "4" | … | "64"`, so `04` is not a length.
**Observed:** It compiles as four quarter notes, because the length is read with `parse::<u8>()`. `time 03/4` and `tempo 0120` are accepted the same way.
**Kind:** code bug (minor deviation from the grammar)
**Suggested fixture:** this input → E0103 at 1:11, "`/04` is not a note length".

### E15 · note · F11 · A block on one line compiles, though the grammar says a staff line ends with a newline
**Input:** `block 1 { melody: C4/1 }`
**Expected:** Spec grammar: `staff_line = … NL`. Q3 chose the three-line layout for 010b and 010c because of that rule.
**Observed:** It compiles to one whole C4. This is harmless and maybe welcome, but it is undocumented, and the formatter may later need to decide.
**Kind:** spec or contract gap

### E16 · note · F16 · Cascades and misleading first errors
**Input and observed:**
- `melody: [C4 E4]/1` → two E0208s, "chords arrive in 0.5", at 1:9 and 1:15. `melody: (C4/2 D4/2)` → two "marks and slurs" errors.
- `block 3..1 {…}` → E0304 and E0303 at the same 1:7.
- `part Vc cello` ⏎ `Vc: C3/1` → E0202, then `E0102 2:1 '`V` is not a note letter'`. Similarly, `Melody: C4/1` gives "`M` is not a note letter", and `Bass: …` gives "`Bass` is not a note".
- `melody C4/1` (no colon) → E0207, "a line starts with a header item, `block` or a staff name", although `melody` is a staff name.
- `tempo 99999999999` → E0202 "needs a number" instead of E0205 "out of range".

**Expected:** One error per mistake, with a message that names the real problem. These follow the classification rule, so they are wording issues, not defects.
**Kind:** code bug (wording) / improvement

### E17 · note · F02 · Other places where the protection is weaker than it looks
- Adding `tests/fixtures/<id>/.selftest` counts as an added file, which is allowed without approval, and it removes that fixture from `./verify`, from layer 10 and from the snapshots. Only CI's `./verify --selftest` would notice, because the fixture would then pass when it must fail. The CLAUDE.md loop runs only `./verify`.
- `input.zy` files are not protected. The fixed `expected.*` limits the damage.
- In CI, `protect.py range` is skipped on a branch's first push (`before` is all zeros) and on `pull_request` events. Commits on a new branch are therefore checked only when they reach `main`.
- `approved-by: Marshall` is a string that any committer can type. This is by design, and stated in CLAUDE.md.

**Kind:** harness gap

### E18 · note · F12/F13 · Compile time grows quadratically with length
**Input:** `melody: C4/4 D E F | …` repeated as one line.
**Observed:** The release WebAssembly build in Node takes 6 ms for 100 bars, 81 ms for 1,000 and 1,871 ms for 5,000. The debug `zy build` takes 9.5 s for 5,000 bars. The playground compiles after every pause in typing. The cause is likely that the MusicXML writer filters all events once per bar (and `validate` searches all bars once per event). This is fine for 0.1's short pieces.
**Kind:** improvement

### E19 · note · F16 · Stale code and comments
`resolve.rs` still has a "below the lowest MIDI note, C0" branch, which Q6 called a false message and which cannot be reached. The comment above it still says "C0 to G9". The module doc in `syntax.rs` says "Other headers and blocks arrive with later features". Neither changes behaviour.
**Kind:** improvement

### E20 · note · process · VERIFY.md does not exist yet
Contract section 7 requires `VERIFY.md` before Gate B. No file by that name is in the repository.
**Kind:** spec or contract gap (process)

### E21 · note · F15 · Share rewrites the address bar, and reloading later loses edits
After Share, `history.replaceState` puts the link in the address bar, and later edits do not update it. Reloading the tab brings back the shared text and silently drops every edit since. This is related to E02.
**Kind:** improvement

## Checked and held

- **F01/F02:** `./verify` passed 341/341 and `--selftest` passed 2/2. The schema, music21, mido and Verovio layers are independent of Zhiyin's code (`oracle.py`). Layer 6 compares hints exactly, as in 005d. `tools/*`, snapshots, expectations, contracts and `verify` are protected, and so is `tools/hooks/commit-msg`, which I checked through `violations()`.
- **F03/F10 defaults:** with no headers, the score is 4/4 with tempo 120 and a treble clef, and the MIDI file has `set_tempo` 500000, a 4/4 time signature and program 0 on track `melody`.
- **F04:** these all held, with signs as P1 and P2 require and with both readings agreeing:
  - `F#4/4 F= F# F` printed sharp, natural, sharp and no sign.
  - `F=4/1` printed no sign, since it is redundant.
  - `F##4/4 Fbb F F` printed double-sharp, flat-flat and then none.
  - Across a barline, `F#4/2 F | F F#` gave F4 with no sign and then a sharp.
  - `B#4/2 Cb5` gave keys 72 and 71.
  - `E#4/4 Fb E F` gave 65, 64, 65 and 64, carried.
  - In another staff (violin and flute), F stayed natural (A3).
  - The lowest note, `Cbb0`, is key 10, and G9 is key 127.
  - `G#9` and `B#9` gave E0501, and so did a carried `G#9/2 G`.
- **F05:** `c4`, lowercase `d e f`, `I4`, `Ç4/1`, an emoji, `%`, `Cx4/4` and CRLF line ends all gave the right code and column. Columns count characters, including after `é`.
- **F06:** `time 7/64` with `/64..` notes (7/256 each, 105 ticks), `time 1/64` bars, `time 64/1` with 64 whole notes, `time 7/4` with `C4/1..`, `time 3/8` with `/16.. /64 /8 /8`, and a carried dotted length (`D5/4. E`) all came out right. `/4...`, `/`, `/128` and `/3` give E0103.
- **F07:** carrying across bars in one line works, and it resets in every line and block (`E/2 F` in a new block gives E0301). H0301 appears for a sixth and a seventh but not for a fifth, and not when the octave is written. Its message includes the accidental (`Cb4`).
- **F08:** E0401 points at the first note of the short bar, E0402 at the first note past the barline, and both errors are reported when both kinds of bar occur. E0403 is right for `| C4/1`, a trailing `| |`, `||` and an empty `melody:` (at the staff name). One trailing `|` is allowed.
- **F09:** tempo 4 (15,000,000 µs) and 999 (60,060 µs), `time 6/8` (MIDI time signature 6/8), `time 2/2`, `64/64`, comments on header lines and blank lines all worked. `0/4`, `65/4`, `tempo 1000`, `tempo -5`, `time 3/4 extra` and a bare `tempo` and `part` give the approved codes.
- **F10:** these all worked:
  - Flute is program 73 (0-based), treble; cello is 42, bass; violin is 40.
  - Three parts go to three tracks and three MusicXML parts, in declaration order, even when the staff lines are written in a different order.
  - Eleven parts skip MIDI channel 10 (drums).
  - `melody.rh` gives E0308. `violim` gives "did you mean `violin`?". A duplicate part gives E0306. A missing staff gives E0309 at the first staff line.
  - The name `a-b` works.
- **F11:** unnumbered blocks, an overlap (E0304, "previous block ended at bar 2"), two gaps, `block 1..2` with one bar, an empty block (E0309), CRLF with no final newline, and comments inside blocks and after `}` all came out right. A `key … { block … }` piece gives one E0208.
- **F16:** E0208 holds for `R/2`, `_/2`, `~`, `!p`, `!tr`, `!mordent`, `(`, `grace { }`, `r` and a `key` line, each at its construct. Empty, header-only and comment-only files exit 0 with `[]` and no score. A `title` with CJK text, an emoji, `&` and `<` is escaped and round-trips.
- **F12:** all 129 probe sources gave byte-identical MusicXML, MIDI and diagnostics in WebAssembly and in `zy build`, except the two inputs in E01. 30,000 random sources caused no WebAssembly trap, and 1,500 random sources caused no CLI panic.
- **F13/F14:** these all held in Chromium:
  - The last good score stays while the text has errors, and Play then plays it.
  - An empty editor gives the empty state, and Play is disabled.
  - An error with no previous score shows "The score appears here once the text compiles."
  - A hint shows together with a current score.
  - Three parts at tempo 90 schedule the right keys, starts and ends (a quarter is 0.667 s, a dotted half 2.0 s).
  - The main page has no horizontal scroll at 360 px.
- **F15:** share links round-trip Chinese text with an emoji, `&` and `<`, a tab, 20,000 characters (a 76-character link), an empty editor and a comment-only text. Five broken fragments (`!!!!`, `AAAA`, `%E4%BD`, `abc`, `_-_-`) show "This link could not be opened" without a crash. The root redirect keeps the `#` part.

## For Marshall at Gate B

- **Decisions the findings need:**
  - E13: where E0310 points with top-level lines.
  - E07: which characters a STRING may contain.
  - E15: whether a block may be written on one line.
  - E09: whether a BOM is accepted.
  - E03 and E17: whether to widen `PROTECTED`, since it changes `tools/` and needs your approval.
  - E02: whether P6's test should also cover pressing Feedback without Share.
- **Only a person can judge:**
  - Engraving: whether signs, clefs, the cello's bass clef and the three-part systems look right, especially 002b, 007, 010a and a `time 64/1` bar, which Verovio warns is "highly compressed".
  - The playback tone, its loudness when parts overlap, and whether the 10 ms fades click.
  - Whether the "What's new" text and examples are clear (and E12 on a real phone).
  - Whether the playground's dark mode looks right.
- **Before the playground is public:** the Verovio LGPL-3.0 notice is in `dist/v0.1/verovio/NOTICE.txt`. Confirm you are comfortable with it (Q8, point 1).
