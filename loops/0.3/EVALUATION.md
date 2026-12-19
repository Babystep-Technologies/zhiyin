# Version 0.3 evaluation

2026-12-19, at commit cd777a4. ./verify: PASS 720/720. ./verify --selftest: PASS 2/2.

## Summary

The rests, whole-bar rests and left-out-staff features do what the contract says in everything I tried: bar sums, carried length and octave, courtesy signs, key scopes, MIDI timing and the playground all held, and the two readings agreed on every compiling input. I found no blocker and no major defect. There are 7 minor findings and 4 notes. Most of the minor ones are in the new "friendlier" help lines (the E0401 fix can be arithmetically wrong, and the E0208 and E0107 helps lead to a second error), which are the point of this version. I would call the version done once Marshall has read E01 and E02 and decided whether to fix them now or in 0.4.

Method: about 150 hand-written inputs through `zy build`, a 3,000-input random fuzz (no panic, no E0000 or E0001), a brute-force check of the E0401 help over 400 random short bars, music21 and mido agreement on about 20 rest-heavy inputs, WASM against `zy build` on 11 new inputs (byte-identical), and a headless Chromium session at phone width.

## Findings

### E01 · minor · F29 (M1) · The E0401 fix can be wrong, and sometimes empty
**Input:**
```
time 3/16
melody: C4/64.
```
(also `melody: C4/2 D/4 E/64.` and `time 3/64` ⏎ `melody: C4/64.. r/64`)
**Expected:** the approved M1 help says "add a … note of silence, such as `r/…`", and L10(2) asks for the fix written out from the person's own text. Adding what the help writes should make the bar the right length.
**Observed:** the help is built from the missing amount, but the amount is cut to what a note can show, so the suggested rests do not add up.
- `time 3/16` / `melody: C4/64.` needs 21/128. The help says "add 21/128 of silence, such as `r/8 r/32`", which is 20/128.
- `melody: C4/2 D/4 E/64.` needs 29/128. The help says "add a double-dotted eighth note of silence, such as `r/8..`", which is 28/128.
- `time 3/64` / `melody: C4/64.. r/64` needs 1/256. The help says "add 1/256 of silence, such as ``". The backticks are empty.
- `time 5/8` / `melody: C4/2 C4/64..` needs 25/256. The help says "add a dotted 16th note of silence, such as `r/16.`", which is 24/256.

Brute force over 393 random short bars (`/tmp`-style script, durations 1 to 1/64 with up to two dots, times 3/16 to 7/2): 57 helps did not add up to the missing amount. Every wrong one had a /64., /64.. or /32.. note in the bar. Most of these amounts can be written (25/256 is `r/64.. r/64.. r/64.. r/64`); the greedy writing in the help loses the remainder. 1/256 cannot be written at all, and there the help should say so.
**Kind:** code bug
**Suggested fixture:** `time 3/16` ⏎ `melody: C4/64.`: the help must name rests that sum to 21/128, or give no "such as" example when no short example is exact. `time 3/64` ⏎ `melody: C4/64.. r/64` must not print empty backticks.

### E02 · minor · F29 (M5) · The `_` help drops the person's length and can lead to a second error
**Input:** `melody: _/4 C4`
**Expected:** L10(2): write the fix out from the person's own text, so `r/4`. L10(3): following the help should not produce another error.
**Observed:** E0208 at 1:9 "hidden rests arrive in 1.1", help "write `r` for a rest the score draws". Writing `r` as told gives `melody: r C4`, which is E0301 "the first rest of a staff line needs a length". The same help is printed for `_`, `_/4` and `C4/4 _ D E`.
**Kind:** code bug (help wording, M5)
**Suggested fixture:** `melody: _/4 C4/4 D E F`: help "write `r/4` for a rest the score draws"; a bare `_` mid-line keeps `write `r``.

### E03 · minor · F25 · The E0107 help for a bare `r4` leads to E0301
**Input:** `melody: r4`
**Expected:** L10(2) and (3).
**Observed:** E0107 at 1:9 "a rest has no octave", help "write `r`". The fixed line `melody: r` gives E0301 "the first rest of a staff line needs a length". `melody: r4/4 D E F` is fine for E0107 (help `r/4`), then reports the missing octave for D afterwards, which is a real second mistake.
**Kind:** code bug (rare)
**Suggested fixture:** `melody: r4` → help should be `write `r/4`` (a first rest needs a length) or the message should mention the length.

### E04 · minor · F29 (M2) · The E0402 "take out a …" names a note that is not in the bar
**Input:** `melody: C4/2. D/2`
**Expected:** M2's help "shorten a note, or end the bar earlier with `|`"; applied wording says "take out a quarter note".
**Observed:** E0402 at 1:15, help "take out a quarter note, or end the bar earlier with `|`". There is no quarter note in the bar (the bar is a dotted half and a half). `time 1/8` / `melody: C4/1` says "take out a double-dotted half note", while the only note is a whole note; following the help literally removes the whole bar's music. For two or more notes' worth it says "take out 5/8" or "take out 2 whole notes".
**Kind:** code bug (misleading help)
**Suggested fixture:** `melody: C4/2. D/2` → the help should say "shorten a note by a quarter note" (or name an actual note), not "take out a quarter note".

### E05 · minor · F29 (M3) · `r.` and `rest` still use the old note-letter words
**Input:** `melody: r.` and `melody: rest`
**Expected:** L10(1), (4), (6): rests exist now, and the message should say so.
**Observed:** `r.` gives E0105 "`r.` is not a note, a name or a number", help "remove it, or check it for a typo". `rest` gives E0206 "`rest` is not a note", help "notes start with a capital letter A to G". `R` words (`R4`, `Rx8`) were reworded by M16, but the lower-case ones were not. A writer who types `r.` or `rest` is not told that `r` is the rest.
**Kind:** code bug (rare); the audit M16 covered only `R`
**Suggested fixture:** `melody: r.` → help "write `r/4.` for a dotted quarter rest" (and `rest` → "write `r` for a rest").

### E06 · minor · F28 · The "Blocks" What's new entry says every part must have a line in every block
**Input:** open What's new, 0.1, "Blocks": "Every part has a line in every block."
**Expected:** contract L6 and spec R5: a staff left out of a block rests, with a hint.
**Observed:** the sentence in `/Users/mshen/Projects/zhiyin/playground/src/whatsnew.mjs` (line 39) is false from 0.3. The new 0.3 entry says the opposite.
**Kind:** spec or contract gap (the contract's F28 lists only the 0.3 entry)
**Suggested fixture:** none (a text fix).

### E07 · minor · harness gap · Nothing checks that the 0.3 What's new entry exists, and `--selftest` has no rest case
**Input:** read `/Users/mshen/Projects/zhiyin/playground/tests/share.spec.mjs` (P7, `TOPICS`) and `tests/fixtures/000-harness-broken*`.
**Expected:** contract section 6, "What's new for 0.3": three items. L8: layer 5 learns to fail on a wrong rest.
**Observed:**
- P7's required `TOPICS` list is still the 0.1 list. Deleting the whole 0.3 entry (or its three examples) still passes P7 and P14 to P16.
- `./verify --selftest` has two deliberately broken fixtures, neither with a rest. The new layer-5 code (a wrong `expected.rests`, a missing `expected.rests`, a note sounding inside a rest) is not proved able to fail by the selftest. The F24 progress note says the author checked it by hand on copies, which is not repeatable.
**Kind:** harness gap
**Suggested fixture:** a `.selftest` fixture whose `expected.rests` has a wrong start; P7 adding the three 0.3 topics.

### E08 · note · F24 (L7) · Trailing rests are not in the MIDI file
**Input:** `melody: C4/4 r r r` and `melody: R`
**Expected:** L7: "nothing is written for a rest; later notes start later". Section 1 goal: "the sound is silent for exactly that long".
**Observed:** the track ends with its end-of-track event at the last note's end (960 ticks for the first input; 0 ticks and no notes for the second). A piece of only rests has a zero-length MIDI file. In a two-part piece the part that ends in a rest is cut off early. This follows L7 as written, and layer 5 only checks "no note inside a rest", so it is not a defect, but the stated goal ("silent for exactly that long") does not hold at the end of a piece. Playback in the browser stops at the last note, so the pause at the end is not heard.
**Kind:** spec or contract gap
**Suggested fixture:** none until Marshall decides (for example: end-of-track at the end of the last bar).

### E09 · note · spec · R7 in the spec still says the first note states its octave and length
**Input:** `spec/grammar-and-core-ir.md`, rule R7 (line 184) and its error column "The first note of a staff line needs an octave and a length".
**Expected:** L4: the first event needs a length, the first note an octave; a rest can supply the length. The F27 commit updated R5, the grammar, `EventKind`, invariant 7 and question 10, but not R7.
**Observed:** R7 and the "Carrying (R7)" paragraph are unchanged. After 0.3 (and M12) the three E0301 messages are different.
**Kind:** spec or contract gap

### E10 · note · F28 · The playground still says 0.2, and share links carry `/v0.2/`
**Observed:** the header reads "Zhiyin 0.2", and a share link made in the 0.3 build is `http://127.0.0.1:4175/v0.2/#…` (the workspace version is still 0.2.0). The contract (section 7) makes the version bump part of Gate B, so this is expected now. It means that until the bump, a 0.3 share link points at the 0.2 path. Worth looking at once when the version is set.
**Kind:** note

### E11 · note · F27 · Block ranges with a short `R` line
**Input:**
```
part vn violin
part vc cello
block 1..3 {
  vn: C4/1 | D | E
  vc: R
}
```
**Observed:** E0303 "block 1..3 has 3 bars; vc has 1", help "write `block 1` to match vc, or give vc 3 bars". This is correct under R4 (Q1/L3 say `R` is one bar). The first half of the help ("write `block 1`") would drop vn's two other bars. It is a plausible mistake for a writer who thinks `R` fills the block; the contract has no sentence for it. Also: an omitted staff alongside a bar-count error gives no H0302 (rests are built only when there is no error), which looks intended.
**Kind:** spec or contract gap (help wording for E0303 when the shorter line is a lone `R`)

## Checked and held

- **F24, rests with a length.** `r/4`, `r/8.`, `r/64..` in bars of 1/64, 3/64, 5/8, 7/8, 7/16, 2/1, 3/2 and 64/4 (with tempo 999 and tempo 4). MusicXML `<type>` and `<dot/>` are right for every length including double-dotted 64ths (divisions 64). music21 and mido agree on notes, times and pitches in all of them; rests sit where the bar sums say. 20,000 bars of `R` compile (slow, 50 s in a debug build, but quadratic for notes as well, so not new).
- **F25, carried rests.** `C5/4 r D E` gives D5, E5; carrying length across a rest, across a bar line, and across `R` all behave (`C4/4 D E F | r r r r | G`, `R | r/4 D4 E F`). Both E0301 forms, E0107 (`r4/4`, `r4`, and in the middle of a line) at the right column, and a part named `r` still works. A rest keeps the bar's accidental state: `F#4/4 r F F | r F4 F5 F` prints the natural courtesy in bar 2 and, in `F#4/4 r F5 F4`, a parenthesised natural on F5.
- **F26, `R`.** In 3/4, 6/8, 5/8, 1/64, 64/4. `R | R | R`; `R/1`, `R/`, `R4`, `Rx8`, `R x8`, `R#`, `C4/4 R`, `R R`, `R C4/1`, `r/4 R`, `C4/4 D E F | R/2 R` each give exactly one message at the word. A misplaced `R` bar is not also length-checked. Empty bars (`R | | R`, `|`) give E0403 with the new help. Trailing `|` is still accepted (as in 0.2).
- **F27, left-out staff.** Hint once per block per staff for ranges (`block 1..3`), with three parts, across key scopes (the key signature carries into the resting staff's measures), and blocks that omit different staves. A mistyped staff gives only E0307; a duplicate staff gives only E0310; an empty block (also with a range, also `block 1..4000000000 {`) gives one E0309 and no flood of rests; the huge range with one short line gives one E0303 instantly. Empty-block help and Q1 as answered.
- **Diagnostics generally.** Positions are character columns after multi-byte text (`"é中😀"` title, CRLF, tabs, no final newline, comments after a rest). Fuzz: 3,000 random mixes of rest tokens, headers, blocks, unicode and CRLF produced no panic, no E0000 or E0001 and no output for a broken file.
- **WASM.** 11 new inputs (rests, ranges, key scopes, hint-only, error-only, CRLF, empty source): MusicXML, MIDI and diagnostics byte-identical to `zy build`.
- **Playground (headless Chromium, 375 px wide).** Rest and whole-bar-rest markers (`g.rest`, `g.mRest`) draw; hint H0302 in the problems panel with its help; no horizontal scroll; Play on two parts with rests at tempo 60 schedules C4 at 0 and D4 at 4 s (silent bar between); an error keeps the last good score with the "last good score" note; share links round-trip for plain text and for `title "é中😀"` with tabs, a rest and a comment; broken links (`#zzzz`, `#%E0%A4%A`, a 5,000-character fragment, `#v1:abc`) show "This link could not be opened" and an empty editor; a bare `#` opens normally. P7, P8, P14, P15, P16 passed 4 runs out of 4 (the P8 flake the progress file mentions did not recur).
- **Harness.** `tools/protect.py range v0.2.0 HEAD` is clean; every commit that changed a protected path in 0.3 carries `approved-by: Marshall` except F25 (a8db793), which touched only `crates/*/src` and snapshots it added, so no approval was needed; the F24 oracle change and the P7 change are covered by the contract (L8, L9, Q2). The new `message_style.rs` is new, so unprotected at creation.

## For Marshall at Gate B

- **How rests look.** Whether a quarter rest, a dotted rest and a whole-bar rest look right in a score, including the whole-bar rest centred in 3/4 and 6/8 and in the 1/64 bar. Agents only know that Verovio draws `g.rest` and `g.mRest`.
- **The new help lines.** Read E01 to E05 for tone. Whether "take out a quarter note" and "add a double-dotted quarter note of silence" read as friendly or fussy for a beginner is a judgement for a person.
- **Decisions the findings need:** (a) E01 to E05: fix now or leave for 0.4 (all minor and rare). (b) E08: should the MIDI end where the last bar ends, so a final rest is heard? That changes what L7 says ("nothing is written for a rest"). (c) E09: update spec R7 (spec text, not protected). (d) E10: set the version and check the share-link path when the version is bumped.
- **Sound.** Playback of a piece with rests and with a long rest at the end, by ear.
