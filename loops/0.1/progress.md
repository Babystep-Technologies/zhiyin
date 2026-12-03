# 0.1 progress log

Append-only. One entry per session: feature, what changed, evidence, anything surprising.

## 2026-11-29 · F01 harness · PASS

- Rust workspace: `zy-ir` (Core IR types, JSON form, `validate`), `zy-musicxml` (score reading), `zy-midi` (sound reading, 960 ticks per quarter), `zhiyin` (public `compile`, `lower_ir`), `zy-cli` (`zy build`).
- `./verify` runs layers 1–7 and 9; layer 8 (browser) arrives with F13. Report in `target/verify/report.md`.
- Independent checks in `tools/oracle.py`: xmllint with the vendored MusicXML 4.0 XSD; music21 9.5.0 reads the MusicXML and mido 1.3.3 reads the MIDI file, both compared with `expected.notes`; Verovio 6.4.1 renders.
- Protection: `tools/protect.py` as a git commit-msg hook (installed by `./verify`) and as a CI step.
- CI: `.github/workflows/verify.yml`, pinned to Rust 1.97.0.
- Fixture `000-harness`: a C major arpeggio (C4 E4 G4 C5, quarters, 4/4, tempo 120), built directly as Core IR because the parser arrives in F03. Its expectation was not in the contract; Marshall to review at Gate B.
- Evidence: `./verify` PASS 9/9.
- Surprises: the sandbox cannot download Rust toolchains, so `rust-toolchain.toml` follows the installed stable and CI pins 1.97.0. music21 renames parts after their part name, so the reader takes part ids from the MusicXML file itself. Until F04, the score prints a sign on every altered note.

## 2026-11-29 F02: harness self-test

- Added two `.selftest` fixtures: `000-harness-broken` (one wrong expected pitch, caught at layer 5) and `000-harness-broken-diagnostics` (invalid IR whose bar overflows, caught at layer 6).
- Added `crates/zhiyin/tests/harness_protection.rs`: in a throwaway git repo it proves the commit-msg hook blocks an unapproved expectation change, allows it with `approved-by: Marshall`, and allows only passes/evidence changes in features.json. It runs in layer 2 every time.
- Layer 7 (Verovio) renders 000-harness to score.svg.
- Evidence: `./verify` PASS 9/9, `./verify --selftest` PASS 2/2.

## 2026-11-29 F03: one note through compile(source)

- `crates/zhiyin/src/syntax.rs`: lexer (notes by `NOTE = LETTER [ACCIDENTAL] [OCTAVE] [LENGTH]`, names, `:`, `|`, newlines, `//` comments) and a parser for top-level staff lines split into bars.
- `crates/zhiyin/src/resolve.rs`: the default part `melody` (treble, program 1), 4/4, tempo 120, fully written notes to Core IR, then `validate`.
- Anything owned by a later feature (accidentals F04, carrying F07, bar check F08, parts F10, blocks F11, lexical codes F05) gives an `E0000` "arrives in feature Fxx" error instead of a guess. Those placeholders are replaced as each feature lands.
- Fixture `001-one-note` from contract section 6; new snapshots read: treble clef, 4/4, one whole C4 (key 60, 3840 ticks), tempo 500000, no sign.
- Evidence: `./verify` PASS 14/14, `./verify --selftest` PASS 2/2 at 55fa685.
- Surprises: this Mac had no Rust toolchain at all (earlier sessions ran in a sandbox). With Marshall's go-ahead, rustup was installed into `~/.cargo`; `rust-toolchain.toml` (channel `stable`) then pulled rustc 1.100.1, newer than CI's pinned 1.97.0. Layer 6 compares diagnostics with `[]` even when a fixture has only `expected.notes`.

## 2026-11-29 F05: lexical errors

- Started with Q1 answered (A): F04 now depends on F07 (commit 456885f, approved-by: Marshall).
- `syntax.rs`: the lexer reads a whole word, then classifies it. A valid NAME becomes a name; otherwise it is read as a NOTE, and a failure gives E0101 (lowercase note, with a capitalised fix such as "write Bb4 (B-flat)"), E0102 (letter outside A–G; the German H hint for H) or E0103 (bad length, pointing at the `/`). A lowercase name in a bar, such as `b4`, also gives E0101.
- Fixtures 003a–c from contract section 6; new diagnostics snapshots read and match.
- Evidence: `./verify` PASS 29/29, `./verify --selftest` PASS 2/2 at a347e4e.
- Choices where the contract is silent (no fixture covers them): three or more dots give E0103 with the help "a length takes at most two dots"; letters other than H get the help "note letters are A to G"; E0101 for a plain letter has no parenthesis ("write B4"). Words such as `C4x` still get the E0000 placeholder.
- Fixed in passing: F03 reported every bad word twice (lexer and parser).

## 2026-11-29 F07: carrying, first-note rule, leap hint

- Q2 answered A (commit 5541bc7, approved-by: Marshall): F07 first, F06 after it, `005b-carry-reset` moved to F11.
- `resolve.rs`: `carry` desugars each staff line before anything else, so the Core IR and both readings never see carrying. E0301 when the first note lacks an octave or a length (stand-ins keep the rest of the line from producing more errors). H0301 when a carried octave makes a leap larger than a fifth, suggesting the other octave ("write C5 for the step up").
- `compile` now returns hints and warnings along with a score; only errors stop the output.
- Evidence: `./verify` PASS 44/44, `./verify --selftest` PASS 2/2 at 3577d92.
- Choices where the contract is silent: the hint's other forms read "a seventh above C5" / "write B4 for the step down" and "a sixth above C4" / "write A3 for the third down". Only a carried octave triggers the hint; a written octave never does.
- Not yet: line reset across several lines needs blocks (F11, fixture 005b).

## 2026-11-29 F06: lengths and dots

- QUESTIONS.md had nothing open (Q1 and Q2 answered); contract section 5 updated to the new order (2c11628, approved-by: Marshall).
- Fixtures `004-lengths` and `004b-double-dot` from contract section 6. No code change: F03's lexer reads up to two dots, F07 carries the octave, and both writers handled dotted values from F01.
- Snapshots read: dotted half 2880 ticks with one `<dot/>`, double-dotted quarter 1680 ticks with two, divisions 4.
- Evidence: `./verify` PASS 54/54, `./verify --selftest` PASS 2/2 at 533fd4a.
- Surprise: with the order fixed, the fixtures passed on first run except for their missing snapshots. They were never red on layers 4–6.

## 2026-11-29 F04: accidentals and the barline rule

- `resolve.rs`: per bar, a map from (letter, octave) to the written alteration; a plain letter takes what is in force, else natural (no key line). The E0000 "accidentals arrive in F04" placeholder is gone.
- `zy-musicxml`: the same rule read the other way. A sign is printed when a note's alteration differs from the one in force for its letter and octave in the bar, so naturals print and repeats do not. It replaces F01's "a sign on every altered note".
- Fixtures 002, 002b, 002c from contract section 6 with the printed-sign column; layer 5 checks the signs through music21. Snapshots read and match the tables.
- Evidence: `./verify` PASS 69/69, `./verify --selftest` PASS 2/2 at 1f9ebf5.
- Known gap, contract silent: the leap hint (H0301) names a pitch with its written accidental only. A note that is sharp because of an earlier sign in the bar is named without the sharp. Worth fixing when keys arrive in 0.2.

## 2026-11-29 F08: bar-length check

- Q3 answered A (c8b56cd): error positions for 006a/b, 009b, 010b/c, and the three-line layout for 010b/c.
- `resolve.rs`: `bar_check` sums each bar's written lengths. E0401 at the short bar's first note; E0402 at the first note whose end passes the barline, including a note that straddles it. Every bad bar is reported. The old "bar check arrives in F08" placeholder is now an internal-error guard around `validate`.
- Fixtures 006a and 006b: messages from contract section 6, positions from Q3. Snapshots read and match.
- Evidence: `./verify` PASS 79/79, `./verify --selftest` PASS 2/2 at 9dd9507.
- Note: Q3's positions live in QUESTIONS.md, not in contract section 6. Marshall may want them copied into the contract.

## 2026-11-29 F09: several bars, time and tempo

- `syntax.rs`: INT and FRACTION tokens; header lines `time 3/4` and `tempo 100` before the music. They are contextual keywords: `time: C4/1` is still a staff line.
- `resolve.rs`: bars use the header's time signature, and the piece its tempo; 4/4 and 120 when omitted.
- Fixture 007-bars-3-4 from contract section 6. Snapshots read: 3/4, tempo 600000, keys and ticks match.
- Evidence: `./verify` PASS 84/84, `./verify --selftest` PASS 2/2 at 424438c.
- Choices where the contract is silent, all reported as E0000 for now and worth a code at Gate B: a time signature needs 1 to 64 beats and a unit of 1, 2, 4, 8, 16, 32 or 64; tempo must be 4 to 999 (below 4, MIDI's 24-bit tempo overflows; 0 would divide by zero); a repeated `time` or `tempo`, a header after the music, and a header without its value are errors.

## 2026-11-29 F10: header defaults, default part, one-staff parts

- `syntax.rs`: `part NAME NAME` header lines; `pno.rh` lexes as one staff reference (NAME "." NAME).
- `resolve.rs`: `staff_target` applies R1 and R2. Violin (Violin, 41) and flute (Flute, 74) are treble; cello (Cello, 43) is bass; piano gives E0302 at the instrument; no `part` line means the default `melody`. A staff line on a part whose declaration failed adds no second error, so 009b reports exactly one.
- Fixtures 008, 009a, 009b from contract section 6 (009b position from Q3). 008 already passed through F07. Snapshots read: bass clef F4, "Cello", program 43, key 48; E0302 at 1:10.
- Evidence: `./verify` PASS 99/99, `./verify --selftest` PASS 2/2 at 9f2f641.
- E0000 for now, contract silent: an unknown instrument, a duplicate part, `vc.lh` on a one-staff part, an undeclared part, `melody:` when parts are declared, and a second part (it needs a second staff line, which comes with blocks in F11).
- Not done anywhere yet: the `title` header (section 2 lists it, but no feature or fixture covers it). Several parts in one piece depend on F11's blocks lifting the one-line limit.

## 2026-11-30 F11: blocks and bar ranges

- Before this session: Q4 approved (every error gets a code; F16 added before F12) and the `title` header added to F16, both approved by Marshall.
- `syntax.rs`: `{`, `}`, `1..8` tokens; `block [range] { … }` parsing. A missing `{` still reads the block's lines, so one mistake gives one error. E0311 when blocks and top-level lines are mixed.
- `resolve.rs` restructured: `declare_parts` checks the part lines once; top-level lines are one implicit block; bars are numbered across blocks; E0304 (range start), E0303 (range or line bar count), E0309 (missing staff), E0310 (staff twice). Several parts now work. The old "second part arrives with F11" placeholder is gone.
- Fixtures 010a, 010b, 010c, 005b. Snapshots read and match; no existing snapshot changed.
- Evidence: `./verify` PASS 119/119, `./verify --selftest` PASS 2/2 at 8b12f10.
- Checked by hand: a violin and cello piece whose blocks list the staves in different orders writes each part's notes to the right track and staff.
- Wording where the contract is silent, for F16 to review: "this block starts at bar 4; the previous block ended at bar 2" (the spec's own example); "block 3..1 ends before it starts" (E0303); in an unnumbered block, "the lines of this block differ: vn has 2 bars, vc has 1" (E0303 at the line); E0309 in the implicit block reads "the music has no line for vc". Malformed blocks (no `{`, no `}`, text after `}`, a non-staff line inside) still give E0000. Q4 gave them no code, so F16 needs one, probably E0207 or a new E02xx.

## 2026-11-30 F16: every error has a code; the title header

- Approvals this session: Q4 (codes, F16), title added to F16, Q5 (E0209, an empty file is silent, E0207 wording), Q6 (E0501 top end only; spec R9 corrected).
- `syntax.rs`: codes for every lexer and parser error; STRING tokens and `title`; E0208 for constructs from later versions (in words: `r`, `R`, `_`, `~`, `[`, `]`, `!name`, `(`, `)`; in bars: `r`, `grace`; at line start: `key`, whose closing brace is skipped quietly). Unreadable words travel to the parser as tokens carrying their error, so a header line written wrong gives only E0202.
- `resolve.rs`: E0305–E0308 with the nearest-name suggestion (two edits or fewer), E0403 at the closing `|` (staff lines now keep their `|` positions), E0501 by resolved pitch, title, and no output and no diagnostics for a file with no music. No E0309 in a block where a line's staff name was wrong.
- `tests/codes.rs`: no "arrives in feature" message; E0000 appears once, in the internal-error path.
- 32 fixtures generated from the contract's 011 table (sources checked byte for byte); snapshots read; no existing snapshot changed.
- Evidence: `./verify` PASS 279/279, `./verify --selftest` PASS 2/2 at 1be2369.
- Surprises: the approved `011-E0501-low` expected a false message (Cb0 is MIDI key 11). My Q4 proposal caused it; Q6 removed it. Trying to set that fixture aside for a green run was rightly blocked by the permission check, so the work waited, uncommitted, for the answer. Chords spanning words (`[G3 B D4]`) give two E0208s, one at `[` and one at `]`.

## 2026-11-30 F12: compile in WebAssembly, callable from JavaScript

- Q7 answered (option A, swap condition added to the spec).
- New adapter crate `zy-wasm` (no new dependencies) with hand-written `zhiyin.mjs`: `load(wasm)` then `compile(source)` → `{ musicxml, midi, diagnostics }`. The release `.wasm` is about 216 KB.
- New `./verify` layer 10: builds the wasm and requires byte-identical `score.musicxml`, `score.mid` and `diagnostics.json` against `zy build` for every fixture with `input.zy` (000-harness has only Core IR, so it's skipped). Proved it catches a corrupted MIDI file and a changed diagnostic code.
- Evidence: `./verify` PASS 334/334, `./verify --selftest` PASS 2/2 at 6fd0043.
- Surprise: the first run differed on every fixture with diagnostics. `serde_json::json!` builds a `Value` whose map sorts keys, so `code, severity, line…` came out alphabetically. The adapter now serialises a struct that borrows the diagnostics, keeping their field order. Layer 10 caught this at once, which is exactly its job.
- Local Node is 18.20.7 (end of life); CI uses Node 24.

## 2026-11-30 F13: playground: editor, live score, error panel, keeps last good score

- Q8 answered (option A). Node 24.23.0 installed for Marshall: Homebrew here is the Intel build and no longer ships Node, so the official arm64 build from nodejs.org (checksum verified) is in `~/.local/node24`, first on PATH in `~/.zshrc` (backup: `~/.zshrc.before-node24`).
- Verovio browser spike, which the contract requires before F13: it passed. Verovio 6.4.1's JavaScript toolkit rendered compile()'s MusicXML correctly (four quarter notes, the title, two parts), with a first render of 36 ms.
- `playground/`: `src/` (index.html, app.mjs, style.css), `build.mjs` (writes `dist/`), `serve.mjs`. Run it with `cd playground && npm start`, then open http://127.0.0.1:4173/. Pinned dependencies: verovio 6.4.1, @playwright/test 1.65.1.
- Layer 8 "playground" runs P1–P3 in headless Chromium. P1's score appears in about 250 ms. I checked that P2 fails when the last good score isn't kept.
- Evidence: `./verify` PASS 337/337, `--no-render` PASS 279/279, `--selftest` PASS 2/2 at 8cc9cdc.
- Surprises: Verovio nests an inner `<svg>` inside each page's `<svg>`, so the tests compare the whole `#score` markup. That inner svg also sets `color="black"`, which made the score invisible in dark mode until a CSS rule overrode it. The harness already reserved layer 8 for the playground, so that slot is used instead of the new "layer 11" Q8 proposed.

## 2026-11-30 F14: playground playback

- No question needed: decision D7 already settled it (a plain Web Audio tone for every part). No new dependencies, no protected files.
- Playback reads the MIDI file `compile()` writes, through a small reader in `playground/src/midi.mjs`, so the playground sounds exactly what layer 5 checks with mido. Each note gets one triangle-wave oscillator with a 10 ms fade. The Play button plays the score on screen, which is the last good one while the text has errors.
- P4 checks each scheduled oscillator's frequency and start time by wrapping `OscillatorNode.start` before the page loads.
- Extra checks:
  - The reader agrees with mido on all 17 fixture MIDI files, plus three parts at tempo 90 and double dots at tempo 47.
  - P4 fails when notes are an octave off or the tempo is ignored.
- Evidence: `./verify` PASS 338/338, `--selftest` PASS 2/2 at 8a5dda6.
- Surprise: the first draft of the MIDI reader had `at + u32()`, which reads `at` before `u32()` advances it, so every track would end 4 bytes early. I caught it while tidying, before any test ran. P4's tempo-120 melody alone might not have caught it, so the reader is compared with mido.

## 2026-11-30 F15: share links, feedback button, what's new

- **Share links** put the source, compressed with the browser's deflate and base64url-encoded, after the `#` of the versioned path, for example `/v0.1/#ATsA…`. They need no server, as the plan requires. A piece with a Chinese title made a 114-character link that round-trips exactly, and a broken link says "This link could not be opened".
- **Versioned path:** the build writes `dist/v0.1/`, taking the version from `Cargo.toml`, and the root redirects there, keeping the `#`. `npm start` and http://127.0.0.1:4173/ still work.
- **Feedback** is a `mailto:` link with the current piece's share link in the body, following the decision log of 2026-11-29.
- **What's new** is a dialog listing contract section 2's syntax, with one example each and a "Try it" button. P7 also requires every example to compile with no diagnostics.
- **Extra checks:**
  - P5 fails with a broken decoder, and P7 fails with a broken example.
  - No horizontal scroll at phone width.
- **Evidence:** `./verify` PASS 341/341, `--selftest` PASS 2/2 at 8bb74e7. All 16 features of 0.1 now pass.
- **Not built:** deploying the playground online. It's in the plan's 0.1 list but not in the contract, so it's raised as Q9.

- Q9 answered (option B): deploying the playground is carried to 0.2 as its first feature, once hosting is ready. The 0.2 contract must include it.

## 2026-12-01 Evaluation, then F17: evaluation fixes

- **The evaluator** (`.claude/agents/evaluator.md`, run as a fresh agent) wrote `EVALUATION.md`: 1 blocker, 2 major, 11 minor, 7 notes. The blocker and both majors were reproduced before anything was planned.
- **Approvals:** Q10 approved the fixes, their fixtures and the decisions, including wider protection; Q11 approved one fixture's expected notes.
- **F17** fixed every finding Q10 listed. New fixtures `012-*` and browser tests P8–P10. Protection now covers the browser tests, the Rust test drivers, fixture inputs and `.selftest` markers. Layer 8 requires P1–P10 by name, and CI checks protection on pull requests and first pushes.
- **Evidence:** `./verify` PASS 416/416, `--no-render` 339/339, `--selftest` PASS 2/2 at 94fe1c4.
- **Surprises:**
  - I placed the feedback refresh in the Play handler twice: once in F15, which the evaluator found, and once while fixing it, which P8 caught. Both times the cause was a text replacement that matched the first of two identical lines. Anchor edits on something unique.
  - The Q10 table gave a compiling fixture no expected notes, which Q11 fixed. Expected results for a fixture that compiles need notes as well as diagnostics.
- **Accepted as known limitations (Q10, decision 7):** E16 (some mistakes give two errors), E18 (compile time grows quadratically with length), and the approval string being typeable.
- **Next:** `VERIFY.md`, then Gate B.

## 2026-12-03 Gate B: 0.1 approved

- Marshall followed `VERIFY.md` and said "I approve 0.1".
- Workspace version set from `0.1.0-dev` to `0.1.0`; tag `v0.1.0`.
- **Evidence:** `./verify` PASS 416/416 and `--selftest` PASS 2/2 with the version at 0.1.0.
- **Notes:** the playground builds to `dist/v0.1/` from the version in `Cargo.toml`. Deploy is the first feature of 0.2 (Q9). Verovio's LGPL-3.0 notice still needs Marshall's review before the playground goes public.
