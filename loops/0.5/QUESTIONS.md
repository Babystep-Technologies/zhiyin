# Questions for Marshall, version 0.5

## Q1 · 2026-12-20 · Gate A · answered

Decisions in the draft that need your eye (each has a proposal in the contract):

1. **D9, the Core IR.** A chord is a new event `Chord` whose pitches carry a `tie` flag, so a held note can carry over while the rest of the chord changes. A tied single note stays as in 0.4 (one event, several pieces). The cost: a tie between a single note and a chord is an error (E0505), with the workaround `[C4~]/2`. The alternative, merging chord ties the way notes are merged, cannot express `[G3~ B3 D4]` followed by a different chord.
2. **D5, `[F#4 F=4]`.** Two notes on the same staff line with different signs are an error (E0504) for now. Printed music does allow them, rarely.
3. **D6, the carried octave after a chord.** The next note takes the octave of the **last pitch written** in the chord (`[G3 B D4] E` is E4).
4. **D12, the sound.** F44 and F45 are outlines until the spike (F43) answers: RustySynth in the browser, the SoundFont and its licence, the audio library for `zy play`, and how a test hears sound without a person.

**Answers (2026-12-20, Marshall in the conversation).**
1. D9: "if the previous pitch is a note that also appears in the chord, then it should allow the tie between that note and the chord." The contract now allows a tie between a note and a chord that has its pitch, in either direction; E0505 is gone; the Core IR gains a `tie_next` flag on notes as well as on chord notes (D8, D9).
2. D5: agreed. `[F#4 F=4]` stays an error for now.
3. D6: agreed, and "we should also name the octave rule in the zhiyin language". Proposed name: **the running octave** (partner of **the running length**), written into D6; Marshall may pick another.
4. D12: "SoundFont file sounds good". The sound comes from a SoundFont file; the spike picks which one.

## Q2 · 2026-12-20 · F42 · open, does not block

Contract section 6, `031d-E0208-slur` (`melody: (C4/2 D)`), expected one diagnostic ("positions and the absence of a second diagnostic are confirmed at implementation"). The compiler has always reported **each** parenthesis, so it gives two: E0208 at 1:9 (the `(`) and at 1:16 (the `)`), both "marks and slurs arrive in 0.9". I wrote the fixture with both, since that is what 0.2 onward does and F42 only changes the version number. If you want one message per slur instead, that is a small change in a later version (0.9, when slurs arrive anyway).

## Q3 · 2026-12-20 · F43 spike done · answered

The spike (`loops/0.5/SPIKE.md`) found RustySynth works, in WebAssembly and natively. I need three answers before I write Revision 1:

1. **New dependency `rustysynth`** (MIT, no dependencies of its own), in `zy-cli` and `zy-wasm`. Approve it?
2. **The SoundFont: GeneralUser GS 2.0.3** (32 MB, free to use in software, our own copy hosted, not in git; one note about the author not being certain of every sample's origin). OK to use it, and OK for the playground to download 32 MB on the first Play?
3. **How `zy play` makes sound:** (A, recommended) render to a WAV file and hand it to the system player (`afplay`, `aplay`/`paplay`, PowerShell), plus `zy play --out file.wav` for tests; no audio library. (B) a real-time audio library (`cpal`): smoother but a bigger dependency and system headers on Linux.

Also decide when convenient: whether the tests that listen (loudness of notes and rests, as in the spike) belong in `./verify` layer 5 or a new layer.

**Answers (2026-12-20, Marshall).** 1 and 2: "approve both" (RustySynth, and GeneralUser GS with the first-Play download). 3: "wav file sounds good". 4: "it should go into ./verify". Revision 1 was written from these and approved ("approve Revision 1").

## Q4 · 2026-12-20 · F44 · answered A

**D20 cannot hold as written.** It says the WebAssembly synthesizer and `zy play` make the same WAV file "byte for byte". I built both and compared three fixtures. They are the same length and sound the same, but not byte for byte: in `027a-chord-triad`, **5 of 264,600 samples differ, each by 1 out of 32,768** (the browser's and the Mac's maths libraries round a few values differently; this is normal for floating-point sound code and cannot be removed). The same happens with `026a` and `029b`.

I did not change the check. Choose one:

- **A (recommended).** The two files must have the same header and length, and **every sample may differ by at most 1 step (of 32,768)**. It still catches any real difference (a wrong instrument, a missing note, a different length) and is the right test for "the same sound".
- **B.** Compare only loudness in 100 ms windows (the same listening check as layer 5b, run on the WebAssembly sound). Looser than A.
- **C.** Drop the equality check and rely on layer 5b for the command line and P27 to P29 for the browser.

Everything else in F44 is built and green: `zy-synth`, `zy play`, `tools/fetch_soundfont.py`, the listening check on all 82 fixtures with notes (no floor had to move), the selftest cases (both caught), and the `zy play` fixtures `032a` to `032d`. Only the three `10-synth-equal` checks fail. F44 stays `passes: false` until you answer.

**Answer (2026-12-20, Marshall):** "A": same header and length, every sample within 1 step. D20 and `tools/synth_check.mjs` changed to match.

## Q5 · 2026-12-20 · evaluation of 0.5 · answered

The evaluator (loops/0.5/EVALUATION.md) found one major bug, fixed (E01, a tie into `q`, fixtures 030d to 030f). Three findings need your decision; the rest are minor.

- **E03.** `zy play` on an empty file exits 1 with no message. Should it say "nothing to play" (exit 1), or play silence (exit 0)? Recommended: say "nothing to play", exit 1.
- **E06.** `zy play x.zy --out x.zy` overwrites the source. Recommended: refuse when `--out` is the input file (exit 2).
- **E11.** `zy --version` and `zy help` exit 2 as unknown. Recommended: leave for a later version.
- **Minor, I can fix if you say so (each is a message, not a behaviour change):** E02 a bad chord length gives a false extra E0110; E04 a corrupt SoundFont message names no file; E05 `--soundfont` on a directory says "not found"; E07 `pno.rh.x:` gives E0105 not E0315.

**Answer (2026-12-20, Marshall):** "yes, do all three recommendations now". Done: E03 prints "nothing to play" (exit 1); E06 refuses `--out` equal to the input (exit 2); E11 left for a later version. Tests: `crates/zy-cli/tests/play.rs`. E02, E04, E05, E07 are still unfixed (not asked for).
