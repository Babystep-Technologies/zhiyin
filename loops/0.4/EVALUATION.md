# Version 0.4 evaluation

2026-12-19, at commit 6c28277. ./verify: PASS 931/931 (with `verovio` 6.4.1 in `~/.local/bin`). ./verify --selftest: PASS 4/4.

## Summary

I found no blocker. Ties, the automatic split, the MIDI end and `zy render` all behaved as the contract says on every input I wrote by hand and on about 12,500 generated ones. I checked the contract fixtures' texts and positions, and the 54 changed `__midi` snapshots. Each differs by exactly one added `end` line. There is **1 major finding**: a harness gap, where layer 5 cannot see a wrong pitch or sign on the second piece of a tied note (E01). There are **6 minor findings**, all messages, one help text, spec wording or a style-test gap (E02 to E07). There are **8 notes** (E08 to E15). The version can be called done once Marshall decides what to do with E01. The minor findings are small fixes.

## Findings

### E01 · major · F30 / F34 (T6) · layer 5 does not check a tied piece's pitch or printed sign
**Input:** I built the outputs of fixture `021a-tie-in-bar` (`melody: C4/4 D/2~ D/4`) and, in a scratch copy, changed the **second** D piece in `score.musicxml` to `<step>E</step>`, keeping its `<tie type="stop"/>`. Then I ran `python tools/oracle.py tests/fixtures/021a-tie-in-bar <scratch dir>`.
**Expected:** layer 5 reports that the score draws a tie between D and E. The contract's own aim is that sound and drawing agree (spec: agreement property). T6 says the oracle "joins music21 notes linked by a tie into one note".
**Observed:** `4-schema True`, `5-reader True`, `6-diagnostics True`. In `notes_from_musicxml` (tools/oracle.py), any piece whose tie type is `stop` or `continue` is added to `rows[-1]` and then `continue`s. Its pitch is never compared with the first piece's. Its printed sign is skipped too, because the sign is read after the `continue`. So a continuing piece with the wrong step, octave, alteration or accidental passes layer 5. Only the approved MusicXML snapshots would catch it, and only for fixtures. The checks that do work: splitting the MIDI note in two fails layer 5, shortening the MIDI by a quarter fails with "the MIDI file ends at 3/4 but the score ends at 1", and removing the ties from 024a's score fails.
**Kind:** harness gap
**Suggested fixture:** a `.selftest` fixture, or an oracle unit check, in which the continuing piece's pitch differs (`<step>E</step>` on the stop piece). It should be caught. In the oracle, compare the continuing piece's (step, alter, octave) with the row's pitch, and compare its printed sign with `expected` where a sign column exists. The `sign` column of `expected.notes` is not used by `021e`, `021f` or `021g`, so the contract's "Printed: no sign on bar 2's piece" is checked only by the approved snapshots.

### E02 · minor · F32 (T3) · a stray `~` is E0109 only in one of its forms
**Input (each alone):**
```
melody: C4/2 ~~ C/2
melody: C4/2 ~C/2
melody: C4/2~C/2
melody: C4~/4 C/4
melody: C4/2~. C/4
melody: C4/2 | ~ C/2
```
**Expected:** T3 says E0109 is "a `~` that is not directly after a note: after a space, doubled, or on a rest", and L10 asks for the fix. All six have a `~` in the wrong place.
**Observed:**
- `C4/2 ~~ C/2` gives `E0105 1:14 \`~~\` is not a note, a name or a number`.
- `C4/2 ~C/2` gives `E0105 1:14 \`~C/2\` is not a note, a name or a number`.
- `C4/2~C/2` gives `E0104 1:9 \`C4/2~C/2\` is not a note`. The help is only the generic "a note is a letter, then an accidental, an octave and a length".
- `C4~/4` and `C4/2~.` give E0104 `... is not a note`, with the same generic help.
- Only a lone ` ~` after a space (`C4/2 ~ C/2`) gives E0109.
- `C4/2 | ~ C/2` gives E0109 with the help "write `~` with no space, such as `C4/2~`". A barline lies between the note and the `~`, so that advice is wrong. The fix is `C4/2~ |`.

`C4/2 ~C/2` and `C4/2~C/2` are probably the commonest ways to get a tie wrong, and their messages do not mention ties.
**Kind:** code bug (message coverage)
**Suggested fixture:** `melody: C4/2 ~C/2` expects E0109 at 1:14, "a tie goes right after its note", help "write `~` with no space, such as `C4/2~`". `melody: C4/2~C/2` expects an E0109-style message that says to put a space after `~`.

### E03 · minor · F32 (T3) · `R~` says "is not a rest"
**Input:** `melody: R~`
**Expected:** `R` is a rest, so "a rest cannot be tied" (E0109), as for `r~`.
**Observed:** `E0102 1:9 \`R~\` is not a rest`, help "write `R` for a whole-bar rest, or `r/4` for a quarter rest". The writer did write `R`. The message is false, and the help repeats what they wrote.
**Kind:** code bug (message)
**Suggested fixture:** `melody: R~` expects E0109 "a rest cannot be tied", or a message that quotes `R~` and says the `~` has no place after a rest.

### E04 · minor · F33 (T12) · the H0401 help drops a tie the writer already wrote
**Input:**
```
time 3/4
melody: C4/4 D/2.~ | D/2
```
**Expected:** L10 says to give the fix. A writer who follows the help should get the same sound.
**Observed:** It compiles with `H0401 2:14 \`D/2.\` runs past the end of bar 1, so it is split and tied into bar 2`, help "write the tie yourself, such as `D/2~ | D/4`". The score and MIDI are right: one D of 5 quarters. But `D/2~ | D/4 D/2` is what the help leads to. That is a D of 3/4, then a second D struck again. The hint should end `D/4~` when the note already carries a `~`.
**Kind:** code bug (help text)
**Suggested fixture:** the input above, expecting help `write the tie yourself, such as \`D/2~ | D/4~\``.

### E05 · minor · F32 (T2, T10) · E0503 for two spellings of one sound says "not the same pitch"
**Input:** `melody: C#4/2~ Db/2`, and `melody: B#3/2~ C4/2`
**Expected:** T2 and section 3 say a tie to a differently spelled note of the same sound is an error because "the second must say the same note". L10 says to give the fix.
**Observed:** `E0503 1:16 \`Db4\` is not the same pitch as the \`C#4\` it is tied to`, help "tie notes of one pitch, or remove the `~` to play two notes". They are the same pitch. The writer gets no hint that the cure is to spell the second note as the first. The help is correct for different pitches and wrong for this case.
**Kind:** spec or contract gap (the approved help text covers only the different-pitch case)
**Suggested fixture:** `melody: C#4/2~ Db/2` expects E0503 with help such as "write it as `C#`, the way the tied note is spelled".

### E06 · minor · F32 (T10) · the style test does not cover H0401
**Input:** read `crates/zhiyin/tests/message_style_0_4.rs`.
**Expected:** T10 says the test "checks them for the new codes". H0401 is a new code.
**Observed:** `NEW_IN_0_4` lists E0109 (3 inputs), E0313 (2) and E0503 (2). There is no H0401 input, so its message and help are not checked by the style test, and the test's "exactly one diagnostic" check cannot apply to a hint.
**Kind:** harness gap
**Suggested fixture:** add `("H0401", "time 3/4\nmelody: C4/4 D/2. | E/2\n")` to the list. The one-diagnostic assertion holds for it.

### E07 · minor · spec · stale roadmap row and intro
**Input:** `spec/grammar-and-core-ir.md`, line 432 and line 7.
**Expected:** T11 approved editing "the 0.4 row". The spec should say one thing about the IR.
**Observed:** The roadmap row still says `written: Vec<Duration>`: one sounding note, several written pieces. Line 283 (and T6) say `written: Duration, tied: Vec<Duration>`. The two disagree. The intro (line 7) still says the document covers "0.1, 0.2 and 0.3" and that "Ties (0.4) ... are sketched only". T11 also lists "the codes E0109, E0313, E0503 ... H0401" among the spec edits, but the spec has no code table. They appear only inside rules R10 and R11 (and only as codes in R10's examples; H0401 only in R11's text).
**Kind:** spec or contract gap
**Suggested fixture:** none (a text edit).

### E08 · note · F32 · diagnostics are not in position order
**Input:** `melody: C4/2~ | r`
**Observed:** The order is `E0401 1:9`, `E0401 1:17`, `E0313 1:13`. The tie error comes after the bar errors that lie later in the file, because bar checks run while the line is read and E0313 is added at the end of the line. The contract does not require an order, and the 0.3 outputs were already by phase. It matters only for the playground's problems panel, which lists them in this order.
**Kind:** spec or contract gap

### E09 · note · F31 (T2, T4, A2) · a written sign on the joined piece starts no alteration
**Input:** `melody: F#4/2 F#/2~ | F#/4 F/4 F/2`
**Observed:** bar 2 is F-sharp (tied, no sign), then F natural (`[natural paren]`, sounds 65), then F natural with no sign. This follows T4 ("later notes of that letter start again from the key") and A4. A2 says a written accidental lasts to the barline, so a writer who typed `F#` in bar 2 may expect the following `F` to be F-sharp. Score and sound agree (checked by reading both). The spec does not say which rule wins when T2's "a written sign is allowed if it gives the same pitch" meets A2. Marshall may want one sentence in A4.
**Kind:** spec or contract gap

### E10 · note · F32 (T3) · the E0109 help for a rest names a fixed length
**Input:** `melody: C4/1 r/1~`
**Observed:** help "remove the `~`, or write one longer rest, such as `r/2`". `r/2` is shorter than the whole rest written. The contract's fixture (`r~` in 4/4, a quarter rest) has fixed text, so this follows the contract exactly.
**Kind:** spec or contract gap

### E11 · note · F36 (R4) · what the render check proves
(a) `check_zy_render` counts `g.note` and `g.tie` elements and compares `pages`, `notes`, `ties`. It would not catch a note drawn at the wrong pitch, which is the contract's own scope for R4. (b) R4 says "The implementer records in `progress.md` how notes and ties are counted in the SVG". The F36 entry does not. Only the F35 entry says `g.note` and `g.tie`, for the browser tests. (c) The check is gated on a fixture having `expected.render`, so deleting that file (a protected path) removes the check rather than failing it. This is covered by protect.py. (d) `--no-render` skips it, as the CI branch job does.
**Kind:** harness gap (a, b), note (c, d)

### E12 · note · F36 (R1) · `zy render` after an error leaves an earlier `score.svg`
**Input:** `zy render a.zy --out o` (good), then `zy render bad.zy --out o` (error).
**Observed:** exit 1, diagnostics printed, and `o/score.svg` from the first run is still there. "Writes nothing" holds literally, but a user can mistake the old picture for the new one. The check passes because layer 7 starts from an empty folder. A good run also removes any file named `score-<n>.svg` in the folder, even one the writer made themselves.
**Kind:** spec or contract gap

### E13 · note · F36 / CI · decisions for Marshall
The main-branch CI job runs `./verify` with layer 7 and will fail until the CI step in `CI-VEROVIO-DRAFT.md` is approved and works on Ubuntu. Nobody has run it there. The playground heading and build path stay `0.3` / `/v0.3/` until Gate B (progress.md says so). The contract's "builds to /v0.4/" is not yet true.
**Kind:** note

### E14 · note · cli · diagnostics print without their help line
**Input:** `zy render bad.zy --out o` (and `zy build`).
**Observed:** stderr is `E0503: Error 1:15 \`D4\` is not the same pitch as the \`C4\` it is tied to`, with no help line. `spec/cli.md` rule 3 says diagnostics print "code, position, message, help line". This is as `zy build` has always done, and R1 says "as `zy build` prints them", so it is not a 0.4 regression. The 0.3 principle "give the fix" is lost on the command line (`--format json` is not implemented).
**Kind:** spec or contract gap

### E15 · note · performance, not specific to 0.4
Compile time grows with the square of the bar count: 2000, 4000 and 8000 one-bar notes take 0.5 s, 2.1 s and 6.0 s in a debug build, with ties or without. A 20,000-bar `time 1/64` tied line took 70 s. Ties add no extra cost. No hang or panic occurs on any size I tried.
**Kind:** note

## Checked and held

**Ties (F30, F31).** All of these were hand-written and read back with music21 (`stripTies`) and mido:
- ties within a bar, across a barline, and chains of three to sixteen bars;
- dotted pieces; five eighths; ties between a note and a note that carries its length (`D~ D`);
- ties around rests and `R`; multi-part blocks and `block 1..2` with ties in several bars of each part;
- key signatures: G major `F=` carried; F major `B`; Gb major `Cb`/`C`, which tie as the same sound;
- octave 0 and 9 (`C0`, `G9`); `/64..`; `1/64`-length bars; a 64/1 time signature;
- accidentals: a sharp carried through a chain (sharp in bar 1 only, no sign on tied pieces, a parenthesised natural on the next plain note, also after a chain over several bars); a natural carried in a sharp key; the reminder after a tie; a different octave not carrying.

Score and sound agreed, including end of file, every time. MusicXML was valid against the XSD for every compiled fuzz input.

**Tie errors.** E0109 (space, doubled `~~`, three `~`, rest, `r/1~`, start of line, after `|`), E0313 (line end, `|` then rest, `|` then `R`, block end, a chain ending in `~`) and E0503 (octave, accidental, enharmonic, key-implied) each fire once, at the contract's position (the eight fixtures pass, and my variants give sensible positions). After E0109 the tie is read as written, and after E0503 the tie is kept, so no second tie error follows.

**Automatic split (F33).** I checked:
- 3/4, 4/4, 5/4, 6/8, 7/8, 2/64 and 3/64, and a 64/1 bar;
- fewest-notes spelling both sides: `F#/4~ | F#/4`, `D/4.~ | D/8`, `F/8~ | F/4.`, `D/2.~ | D/4`, `D/1~ | D/2.` and the 024b three-piece case;
- a split with a rest as the next bar's content (compiles);
- an `R` next bar, an empty next bar, the last bar of a line, a block end, a note starting at the barline, two barlines, and an unwritable remainder (3/256): all stay E0401/E0402 with no hint;
- a hint only when the piece compiles (024c);
- one hint per split note (two in one line);
- the hint's bar number inside `block 2..3`;
- an explicit tie plus a split (see E04): the sound and score are right;
- the sign carried through the split in G major and with explicit signs.

**MIDI end (F34).** Every file's tracks all end at the same tick. I checked `R` alone, `R | R | R` at tempo 4, `r r r`, two parts with `R` in each block, 7/8, and 1/64. The 54 changed snapshots differ by exactly one `end` line (git numstat 1/0 each). 023a and 023b match the contract.

**`zy render` (F36).** One page, five pages (a 300-bar line), repeated runs give byte-identical files, and a smaller piece after a bigger one removes stale `score-N.svg`. I also tried spaces and non-ASCII in the paths, a leading `-` in the input name (`./-x.zy` works; `-- -x.zy` gives usage), a BOM, an `--out` that is a file (exit 2, "cannot write to"), a missing file (2), a missing program (the message in plain words, exit 2, no folder made), a bad score with the program missing (still exit 1 and the diagnostics), and hints printed on a success.

**Playground (F35).** Headless Chromium on a build of this commit:
- What's new has the four 0.4 topics;
- ties and the split draw with the right `g.note`/`g.tie` counts, including 24 ties on one line and two parts;
- E0109 and E0503 keep the last good score (`stale`); an H0401 hint leaves the score `current`;
- Play at tempo 999 sets a stop timer of 340 ms (the file end plus lead-in and margin). Play on `R` alone at tempo 4 sets 60100 ms. Play returns to "Play" at the end;
- a share link with `~`, non-ASCII text and a comment round-trips, and the diagnostics match after reload;
- at 390 px wide there is no sideways scroll and the tie draws.

I did not rerun the broken-link cases; they are unchanged since 0.2.

**WebAssembly.** `tools/wasm_check.mjs`, run on 511 inputs of my own (500 generated, including mutated and broken ones, plus 11 hand-written: CRLF, BOM, no final newline, empty file, non-breaking space, a fullwidth tilde), gave the same musicxml, midi and diagnostics bytes as `zy build` in every case.

**Core IR.** Invariants 2 and 8 in `zy-ir` `validate()` match the spec text. Each piece is checked to lie inside one bar, each is a supported length, pieces are contiguous because the cursor advances piece by piece, and a tied note is one event. The spec text of both invariants agrees with T6.

**Fuzz.** About 8,000 generated pieces (4 seeds with 25% mutation, 4 seeds with 50%), mixing time signatures, keys, ties, rests, over-long last notes and one or two parts, plus 4,500 random token soups. About 4,400 compiled, about 1,600 of them with `~` and about 570 with H0401. Results:
- no panic, no hang, no score written on an error;
- every compiled score is valid against the XSD;
- note start, pitch and length agree between MusicXML (ties merged) and MIDI;
- MIDI end equals the score end;
- no MIDI "double note-on".

I also tried a 20,000-note tied line, NUL bytes, invalid UTF-8 (exit 2, "cannot read"), CRLF, tabs, U+2028, a BOM, no final newline, and 5,000 `C4/64~~` tokens. None panicked.

**Message wording.** Every new message I saw is lower case, has no full stop, is one sentence, quotes the writer's note, and has a help line that is a fix (E02 to E05 are the exceptions). The contract's eight tie messages match to the character.

**Process.** Every change to a protected path from F30 to F36 carries `approved-by: Marshall` and quotes his words (checked with `git log`). `features.json` evidence hashes match the report lines. Fixtures `021h` is not in the contract and not in the tree.

## For Marshall at Gate B

- **Decision:** E01 (the oracle accepts a wrong pitch or sign on a tied piece). The fix touches `tools/oracle.py`, which is protected, so it needs your approval. Say whether to approve it.
- **Decision:** E05 (help for `C#4~ Db4`) and E09 (does an explicit `#` on a joined note count for later notes in the bar?). Both are contract or spec wording, not code.
- **Decision:** E13: approve or reject the CI step in `CI-VEROVIO-DRAFT.md`. Until then the main-branch CI job is red by design, and nobody has run the build on Ubuntu.
- **To look at, not judged by me:**
  - How a tie looks: the curve above or below, across a barline and across a line break; the reminder natural in parentheses; two tied notes in two parts one above the other.
  - A tie that Verovio breaks over two systems (long lines in the playground: I saw 24 ties drawn but did not judge them).
  - `zy render` pages for a long score (five pages for 300 bars): their size and margins.
  - Playback of a held note and of a trailing rest: whether the 50 ms margin after the end sounds right.
  - The "What's new" wording for 0.4.
  - Whether the hint on the automatic split ("so it is split and tied into bar 2") reads well in the problems panel on a phone.
