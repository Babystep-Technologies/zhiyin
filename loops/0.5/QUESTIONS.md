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
