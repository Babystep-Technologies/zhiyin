# Questions for Marshall (0.1)

Newest first. Each question: date, feature, the question, what is blocked, and the answer once given.

## Q3 · 2026-11-29 · F08 (also F10, F11) · answered

**Question.** Five error fixtures in contract section 6 give a code and a message but no position (line:column), and layer 6 compares diagnostics exactly. Which positions should they use? And do they have no help line, as the contract implies?

I propose to point each error at the text the message is about. Proposed `expected.diagnostics`, with no `help` field:

| Fixture | Source as written to `input.zy` | Code | Proposed position | Points at |
| --- | --- | --- | --- | --- |
| 006a | `melody: C4/4 D E \| F G A B` | E0401 | 1:9 | `C4/4`, the first note of the short bar |
| 006b | `melody: C4/4 D E F G` | E0402 | 1:20 | `G`, the first note that goes past the barline |
| 009b | `part pno piano` / `pno.rh: C4/1` (two lines) | E0302 | 1:10 | `piano`, the instrument that needs two staves |
| 010b | `block 1..3 {` / `  melody: C4/1` / `}` | E0303 | 1:7 | `1..3`, the range that does not match |
| 010c | `block 2 {` / `  melody: C4/1` / `}` | E0304 | 1:7 | `2`, the start bar that leaves a gap |

Layout for 010b and 010c: the contract writes them on one line (`block 1..3 { melody: C4/1 }`). But the grammar ends a staff line with a newline, and 010a says "one staff line per block, on its own line". I propose the same three-line layout as 010a.

**Options.**

- **A (recommended).** The positions and layout above.
- **B.** Every error points at the staff name or the `block` keyword: 006a and 006b at 1:1, 009b at 2:1, 010b and 010c at 1:1. This is simpler, but less helpful in the playground, which underlines the position.
- **C.** Other positions you choose.

**Blocked.** F08 now. F10 and F11 later, for 009b, 010b and 010c.

**Answer (2026-11-29, Marshall in the conversation).** "yes, let's go with option A". The positions and three-line layout in the table above are the approved expected results for 006a, 006b, 009b, 010b and 010c, with no help line.

## Q2 · 2026-11-29 · F06 · answered

**Question.** F06's fixtures need carrying (F07), and F07's fixtures need blocks (F11), which in turn need carrying. How should the order change?

- `004-lengths`: `melody: C4/2. D/8 E/16 F/16`. `D`, `E` and `F` carry the octave.
- `004b-double-dot`: `melody: C4/4.. D/16 E/2`. `D` and `E` carry the octave.
- F07's `005b-carry-reset` is written with `block 1 { … }` and `block 2 { … }`, and blocks are F11.
- F11 depends on F10 → F09 → F08 → F07, and those fixtures use carrying (`006a`: `C4/4 D E | F G A B`; `008`: `melody: C4/4 D E F`).

So moving F06 after F07 alone would create a cycle: F07 → F11 → … → F07. I checked every other fixture in section 6. F08 to F11 use nothing from a feature that comes after them, so this is the last ordering problem.

**Options.**

- **A (recommended).** Carrying goes first, and its block fixture moves to the blocks feature:
  - F07: `depends_on` becomes `["F03"]`; `005b-carry-reset` moves out of its list (fixtures `005-carry`, `005c-first-note`, `005d-leap-hint`).
  - F06: `depends_on` becomes `["F07"]`.
  - F11: `005b-carry-reset` joins its fixtures (it checks that carrying resets at each line, across blocks).
  - Everything else stays the same: F04 already depends on F07, and F08 still depends on F07.
  - Resulting order: F07, F06, F04, F08, F09, F10, F11. No expected result changes.
- **B.** As in A, but `005b-carry-reset` stays in F07, and F07 also builds just enough of blocks for that fixture. F11 then adds ranges and the checks. This mixes two features in one session.
- **C.** Rewrite `004`, `004b` and `005b` without carrying or blocks. This changes approved expectations, so I don't recommend it.

**Blocked.** F06, and with it everything else: CLAUDE.md step 3 picks F06 again.

**Answer (2026-11-29, Marshall in the conversation).** "Yes, let's go with A". F07 depends on F03 and no longer lists 005b-carry-reset; F06 depends on F07; F11 gains 005b-carry-reset. Order: F07, F06, F04, F08, F09, F10, F11.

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
