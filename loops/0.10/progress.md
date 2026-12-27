# Version 0.10 progress

(2026-12-25) Contract drafted for Gate A, from the newest zhiyin-studio docs; nothing built.

- **Verovio 6.4.1 spike** (throwaway): `<clef-octave-change>-1` draws the treble clef with an 8 below, passes the MusicXML 4.0 schema, and music21 reads the pitch as the sounding one. `ff` and `p` at one barline print on top of each other; ending the hairpin and its `ff` three quarters of the last note earlier separates them, tried after a quarter and after an eighth.
- **Prototype of the five rules** in Python on the Minuet (16 bars), the Invention's first bar and "Greensleeves", rendered with our SoundFont. Duration contrast bends the tempo by -1.7 to +3.3 percent in the Minuet and up to 6 percent in "Greensleeves"; the final ritard adds 0.75 s to the Minuet's 25.71 s. Nobody has judged them by ear yet.
- **Contract texts** that use only existing syntax were tried on the 0.9.0 compiler and compile. The expected seconds of 061a, 061b and 062 come from a separate script, not from the prototype.
- **What the version would touch:** 244 approved sound snapshots if the rules changed `score.mid`; none with a second file (D4).
- **Same day, Marshall:** `perform plain` is out of the draft (Q2). The rules are always on; `zy piece.zy --written` gives the written sound.

## Gate A · 2026-12-25 · Marshall approved the 0.10 contract

"approve all recommendations, start with the guitar". Implementation starts with F73.

## F73 · 2026-12-25 · guitar

`part gt guitar`: "Guitar", General MIDI program 25, and a third clef in the Core IR (`treble_octave_down`), printed as a treble clef with an 8 below. Pitches are the ones heard, in the text, the Core IR, the MusicXML and the MIDI file.

- **Checks:** `056a` to `056c`, `056-E0325`, and the changed help of `011-E0305` and `031e-E0305-piano`. `crates/zhiyin/tests/guitar.rs` covers the `gt` suggestion of E0323.
- **New layer `5-clef`** in `tools/oracle.py`, on every fixture: a guitar, and nothing else, has the clef with the 8. music21 reads the same pitch with and without it, so no other check would see it missing. Tried on a guitar without the 8 and a violin with one; it catches both.
- `056a` also has an `expected.rests` for the two rests of its first bar, which the harness always asks for; section 6 does not list the file.
- The full local `./verify` cannot run its browser layer while a preview server holds port 4173. Every other check passed, and the 74 browser tests passed on another port.

## F74 · 2026-12-25 · two dynamics after a hairpin

`cresc { … } ff | p`: the hairpin arrives at `ff`, and `p` starts suddenly. The Core IR keeps the first on the hairpin (`arrives`) and the second as a plain dynamic, so there is still one dynamic at a time (invariant 16), and invariant 17 says when `arrives` may stand.

- **Score:** the hairpin and its `ff` are drawn a little before the barline with a visual `<offset>`; for a reader that plays the file the hairpin still ends at the barline. `tools/oracle.py` reads both: the drawn places for `expected.directions`, the sounding ones for the loudness.
- **Checks:** `057a` to `057c`, `057-E0219-two`, `057-E0219-way`, the invariant's unit test, and `crates/zhiyin/tests/arrival.rs` for the piano. 1354 random valid pieces, half of them for piano, give the same loudness read from the score and from the MIDI file.
- **Choices the contract leaves open**, for Gate B: after `cresc:rh { … }` the first dynamic may be `ff` or `ff:rh`, both for the right hand; after a hairpin for both hands `ff:rh` before the barline is E0219, "this hairpin is for both hands, so it cannot arrive at `ff:rh`".
- The message "this note already has a dynamic, …, at the end of the line before" (0.9) is gone: what it refused is now `057c`.

## F75 · 2026-12-25 · the performance and the gap

`compile()` gives a second MIDI file, `performance`, beside the written `midi`. Plain notes stop a quarter early, by at most 1/8 s (first built as an eighth and 1/16 s; Marshall could not hear it against a slur on the piano, and doubled it: Revision 1); slurs, tenuto, staccato, portato, fermata and grace notes do not. Play, `zy play` and `zy piece.zy` use the performance. `zy piece.zy` is new: it was in `spec/cli.md` but had never been built. `--written` gives the written sound.

- **Checks:** `058a` to `058d`, selftest `000-harness-broken-performance`, `crates/zy-cli/tests/beside.rs`, `playground/tests/performance.spec.mjs`, and the new layer `5-performance`, which works out the performance of every fixture from its score.
- 601 random valid pieces with ties, graces, ornaments, slurs, marks and tempo changes give the same performance from the score and from `performance.mid`.
- `score.mid` and every approved snapshot are unchanged, and no existing browser test had to change.
- `tools/wasm_check.mjs` and `tools/synth_check.mjs` also changed, which section 6 does not list: approved in Q11.
- A plain note of a quarter or shorter at 120 is now as long as a portato note (three quarters): the performance no longer tells the two apart by length.

## F76 · 2026-12-25 · high loud

In the performance a note is one step louder for every two semitones above C4 and one softer for every two below, within 30 and 127. The rule comes after ornaments and grace notes are worked out, so each of their notes follows its own pitch.

- **Checks:** `059a` to `059c`, a unit test for the rounding and the limits, and the oracle's own calculation for every fixture (`5-performance`).
- D11, "a note already softer than 30 keeps its loudness", is read exactly: such a note does not get louder either. Only the second of two slurred notes at `ppp` (22) is that soft.
- 552 random valid pieces, with high and low notes, give the same performance from the score and from `performance.mid`.
- One browser test, "a tied note with a trill moves on in the source when it does in the score", failed once in a full `./verify` on a busy computer. It uses a fixed clock and not the performance. It then passed 15 times of 15 alone and in the next full run. The cause is not found.
- Found on the way, older than 0.10 and not changed: when both hands hold the same key at once (`pno.rh: C4/1`, `pno.lh: C4/4 r r r`), the MIDI file has two notes of one key on one channel, and the end of the short one may cut the long one off.

## F77 · 2026-12-25 · the left hand under the melody

In the performance a piano's left hand plays 8 steps softer in every bar in which the right hand has a note, unless the writer gives the two hands different dynamics or hairpins there.

- **Checks:** `060a` to `060d`, and the oracle's own calculation for every fixture, read from the printed page. 557 random valid pieces, with silent right-hand bars, notes tied over the barline and dynamics for one hand, give the same performance from the score and from `performance.mid`.
- **Read closely, for Gate B:** a right-hand note tied over from the bar before counts as sounding. A left-hand note belongs to the bar it is printed in, with its grace notes and ornament. The hands are compared at each left-hand note, so after `p:lh` the rule stays away until both hands have the same dynamic again. The limits 30 and 127 hold for D7 and D8 together, not after each.
- `Part::agree_at` in `zy-ir` is new; no Core IR type or invariant changes.

## F78 · 2026-12-25 · duration contrast

Inside a bar the performance's tempo bends: long pieces a little slower, short ones a little faster, and the bar lasts as long as before. `tempo_track` takes a `Reading`; the playground's timeline has the tempos of the performance, so Spotlight follows what plays.

- **The numbers are checked, as the contract asks.** Friberg 1991, page 60, "Rule DDC 1. Durational Contrast": 30, 200, 400, 600 ms change by 0, -16.5, -10.5, 0 ms ([the paper](https://www.diva-portal.org/smash/get/diva2:1246590/FULLTEXT01.pdf)). Friberg's program has the same: 0, -11, -7, 0, times 1.5 ([`frules2.lsp`](https://github.com/docfry/Director-Musices/blob/master/dm-source/rules/frules2.lsp)). The paper also makes short notes up to 0.8 dB softer, and the program skips the rule for a long note, a short one half as long and then a longer one; the contract has neither.
- **Checks:** `061a` to `061d`, a `zy-wasm` test for the timeline, and for every fixture the oracle's own seconds at each note and barline (`5-performance`). The listening check follows the performance's tempos. 166 random valid pieces agree to 0.02 ms, 136 of them with a bent bar.
- No existing browser test had to change.
- `tools/verify.py` now checks fixtures in processes, not threads (its own commit, approved): the same 6615 checks. In a trial on the same computer the fixtures took 59 s instead of 208; in CI the whole run is not faster (248 s, before 226).

## F79 · 2026-12-25 · final ritard

In the performance a piece of 8 bars or more slows down over the bar before the last one to three quarters of its tempo, and stays there, unless the writer says how it ends.

- **Checks:** `062a` to `062d`, selftest `000-harness-broken-ritard` (16 selftests now), the `zy-wasm` timeline test, and the oracle's own seconds for every fixture. 158 random valid pieces agree to 0.03 ms; 44 of them slow down, and 49 long ones do not because of a written tempo, `rit`, `accel` or fermata.
- **Read closely, for Gate B:** three quarters is exact, not rounded to a hundredth. A `rit` that ends right where the last two bars begin is over, so the piece slows down once more from there.
- One browser test had to change, "in every tune and example, what lights up is what the sound file plays": Q13, approved.

## F80 · 2026-12-25 · all rules together on the Minuet

Fixture `063a`: the Minuet in G, 16 bars, piano. Nothing in the compiler changes.

- **Checks:** 101 notes, read from the contract's text by a small reader of its own (not the compiler), and the contract's four times in seconds. The oracle's calculation of loudness, gaps and tempos agrees for all rules together.

## F81 · 2026-12-25 · All syntax for 0.10, and browser tests P54 to P58

The 0.10 section with its two items, word for word from the contract, above 0.9. `performed.spec.mjs` has P54 to P58; `tools/verify.py` requires P1 to P5 and P7 to P58, as the contract approves.

- **Only the playground's text changed:** P55 to P58 passed at once, on what F73 to F79 built. P54 failed until the section was there.
- **P55 and P57** listen to the sound the page plays: the guitar is heard after its rests, and the last of eight bars at 14.270 seconds, not at 14.
- **The version** shown on the page is still 0.9; it changes at Gate B.

## 2026-12-25 · the playground, beside the contract's features

Asked for by Marshall: syntax colours, line numbers, and **Highlight** (what is selected in the source or in the score shows on both sides, in blue, with a switch of its own). Each has browser tests; the language does not change.

## 2026-12-25 · the evaluation

`EVALUATION.md`: no blocker, 1 major, 3 minor findings and 5 notes. Fixed at once, because they are plain faults of the playground: E01 (a note with one grace note was linked to the word before; Spotlight also lit it a little early, since before 0.10), E04 and E08. Each has a test that fails on the old code. E02, E03, E05, E06 and E07 wait for Marshall (Q14 to Q18).

## 2026-12-25 · the evaluation's findings, after Marshall's answers

"approve other suggestions" (Q14, Q16 to Q18) and "move it to 1.3" (Q15): Revision 2 of the contract. New fixtures `057d`, `062e`, `062f`; the oracle has the same rule for a `rit` that ends where the last two bars begin. No older snapshot changed.

- **Q14's reason was partly wrong:** `fff | ppp` still overlaps after a sixteenth or an eighth. Q19 (approved) makes the smallest distance an eighth.
- **Playground, asked for by Marshall:** Tab in the source box writes two spaces or indents the selected lines, Shift+Tab takes them back, and after Escape Tab leaves the box.

## 2026-12-25 · ready for Gate B

`VERIFY.md` is written. The two sound files of the Minuet are in `target/gate-b/` on Marshall's computer (not in git): `score.mid` and `performance.mid` of `063a`, both made with `zy-synth`.

## F82 · 2026-12-25 · `final-rit off`

Marshall noticed at Gate B that an 8-bar tune slows down at its end and asked for a setting. `final-rit off` at the top of the file keeps the tempo (Revision 3, D16). The Core IR gains `Piece.final_rit`, left out of the JSON when true, so no older snapshot changes.

- **Checks:** `064a` to `064d`, six fixtures for mistakes, P59 and P60. The score does not say whether the line is there, so the oracle reads it from the text, as it does for `ornaments modern`.
- With the rule off, duration contrast (D9) works in the last two bars as in the others (`064d`).

## Gate B · 2026-12-25 · Marshall approved 0.10

"approve 0.10, set the version to 0.10.0". The version is 0.10.0 and the playground's heading is 0.10; it builds to `/v0.10/`. The tag `v0.10.0`, which publishes it, waits for Marshall.

## Revision 4 · 2026-12-26 · `final-rit` is off by default

After Gate B and before publishing, Marshall decided: "final-rit should be off by default". A piece keeps its tempo to the end, and `final-rit on` asks for the final ritard. The pieces that test the ritard now have the line and keep their approved times; `064b` tests the default. "Für Elise" in the playground's tunes, with 9 bars, no longer slows down.

## Revision 5 · 2026-12-26 · no 8-bar limit

"remove the 8-bar limit": `final-rit on` works for a piece of two bars or more, since the writer now asks for it. New fixtures `062g`, `062h`, `062i`; `062b` changes. In a piece of two bars the tempo printed at the start stands inside "the last two bars"; the compiler already took it for the piece's tempo, and the oracle now does too (`062i`).

450 random pieces of 1 to 12 bars with `final-rit on`: the 422 valid ones agree with the oracle to 0.02 ms, and 28 were refused with a right error.

## Published · 2026-12-26 · v0.10.0

"yes, tag v0.10.0 and publish it". The tag is on 27757d7 (CI green, 7001/7001). https://playground.zhiyin-lang.org opens `/v0.10/`; the older versions stay at their own addresses.

## Release dry run · 2026-12-26 · after 0.10

"switch deploy to `stable`, then start the release dry run". Not a feature of 0.10; its own step before 1.0 (Q9).

- `dist` 0.34.0 packages `zy` for macOS (Apple silicon, Intel), Linux (x86-64, ARM) and Windows (x86-64), and writes the shell and PowerShell installers and a Homebrew formula. Settings: `dist-workspace.toml`.
- The workflow `Release` starts by hand only, never from a version tag. Its default input, `dry-run`, builds and publishes nothing; a real tag typed there makes a public GitHub Release.
- **Evidence:** local `./verify` 7001/7001 and selftest 16/16 at 169cd4f, CI green; dry run 52036229673 green on all five platforms; no GitHub Release exists. The packaged Mac (both) and Linux (both, in Ubuntu 22.04) programs give the same files and exit codes as the development build on all 517 fixtures. The shell installer works into an empty home folder on a Mac.
- **Not tested:** the Windows program and its installer were built but never run. The Homebrew formula was not installed.
- **Found:** Alpine Linux is refused, with a clear message (no musl build). The Mac programs are not signed by Apple; installed with the script they run, but one downloaded in a browser would probably be blocked at first. On a Mac without `sha256sum` the installer skips its checksum check and says so. `zy --version` prints the usage text. Q20 to Q23 are open.

## After the dry run · 2026-12-26 · Q20 to Q23 answered

"use MIT, accept all recommendations".

- MIT licence; the package is named `zhiyin`, so the files are `zhiyin-installer.sh` and so on; `zy check`, `zy --version` and `zy help` exist; `verify.yml` and `deploy.yml` say Rust `stable`.
- The release workflow now installs the Windows package on Windows and compares every fixture with the Linux package. A real release waits for it. When a library changes, run `python3 tools/licences.py`; the same job checks that file.
- GitHub had no free Apple silicon machine for 15 minutes, which failed one run (52038388829, green on its second try). An Intel Mac now builds both Mac programs.
- **Evidence:** local `./verify` 7001/7001 and selftest 16/16, CI green at e77345b; dry run 52042027533 green, with Windows 517 fixtures the same byte for byte; its Apple silicon program, installed here, the same on all 517.
- **Not tested:** `zy play` on Windows, and the Homebrew formula.
