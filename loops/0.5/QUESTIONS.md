# Questions for Marshall, version 0.5

## Q1 · 2026-12-20 · Gate A · open

Decisions in the draft that need your eye (each has a proposal in the contract):

1. **D9, the Core IR.** A chord is a new event `Chord` whose pitches carry a `tie` flag, so a held note can carry over while the rest of the chord changes. A tied single note stays as in 0.4 (one event, several pieces). The cost: a tie between a single note and a chord is an error (E0505), with the workaround `[C4~]/2`. The alternative, merging chord ties the way notes are merged, cannot express `[G3~ B3 D4]` followed by a different chord.
2. **D5, `[F#4 F=4]`.** Two notes on the same staff line with different signs are an error (E0504) for now. Printed music does allow them, rarely.
3. **D6, the carried octave after a chord.** The next note takes the octave of the **last pitch written** in the chord (`[G3 B D4] E` is E4).
4. **D12, the sound.** F44 and F45 are outlines until the spike (F43) answers: RustySynth in the browser, the SoundFont and its licence, the audio library for `zy play`, and how a test hears sound without a person.
