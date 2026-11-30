# Questions for Marshall (0.1)

Newest first. Each question: date, feature, the question, what is blocked, and the answer once given.

## Q1 · 2026-11-29 · F04 · answered

**Question.** F04's approved fixtures need carried octaves and lengths, but carrying is F07, and F04 depends only on F03. How should the order change?

All three fixtures in contract section 6 leave out octaves or lengths:

- `002-accidentals`: `melody: F#4/4 F G Bb3/8 B`. `F`, `G` and `B` carry both.
- `002b-other-octave`: `melody: F#4/4 F5 F4 F=`. `F5` and `F4` carry the length; `F=` carries both.
- `002c-barline-cancels`: `melody: F#4/2 F | F/1`. `F` carries both; `F/1` carries the octave.

Today those notes give "carried octaves and lengths arrive in feature F07", so F04 cannot pass `./verify` without work from another feature.

**Options.**

- **A (recommended).** F04 depends on F07, and its position in the list follows from that. F05 and F06 depend only on F03, so the next sessions run F05, F06 and F07, then F04. Nothing else in the contract changes. Only you can edit `features.json`, in a commit marked `approved-by: Marshall`.
- **B.** Plain carrying (octave and length, within one line) moves into F04. F07 keeps the reset at each line, the first-note error E0301 and the leap hint H0301. This mixes two features in one session.
- **C.** The F04 fixtures write every octave and length out in full. This changes approved expectations, so I don't recommend it.

**Blocked.** F04. Until you answer, CLAUDE.md step 3 picks F04 again (the first feature not passing whose dependencies pass), so the loop is paused.

**Answer (2026-11-29, Marshall in the conversation).** "The answer to your question is A". F04 now depends on F07; the next sessions run F05, F06, F07, then F04.
