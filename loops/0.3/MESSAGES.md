# Message audit, version 0.3 (F29)

Decision L11. Every diagnostic the compiler can raise, read against the principles of L10:

1. **Quote** the writer's own text. 2. **Say what to do**, with the fix written out. 3. **One mistake, one message.** 4. **Plain words**, no compiler vocabulary. 5. **Point at the exact place.** 6. "**Arrives in 0.x**" only for planned things, never for what can be done now. 7. **Short**: one plain sentence, lower case, no full stop; help is one sentence.

**Status (2026-12-19, Marshall in the conversation):** M1, M2, M12, M13 and M16 approved ("M1, M2: approved", "M12: approve", "M13: do not show version number", "M16: your suggestion makes sense"); "apply all of M3 to M11". All of these are applied in the second F29 commit. M14 and M15 were not chosen and stay as they are. Every other row below is shown as proposed, for the record.

Wording as applied differs from the proposals in small ways: M1 says "a quarter note of silence" (not "beat"), and the E0301 forms for a missing octave and length together also got a help line, `write both after the letter, such as `C4/4``. The messages 0.3 itself adds (E0107, E0108, E0404, H0302, the new E0301 forms, the new E0403 and E0309 help) already follow the principles, and a unit test (`crates/zhiyin/tests/message_style.rs`) keeps them that way.

## What F29 found and fixed in 0.3's own messages

- **E0309 gave one message per staff for one empty block** (principle 3). With two parts, `block 1 {` ⏎ `}` said "block 1 has no line for vn" and "block 1 has no line for vc". It now says it once: **"block 1 has no lines"**, help "give the block a line, such as `vn: R`". This message was written in 0.3 (Q1) and is in no approved fixture.

## Proposed rewrites of earlier messages

Grouped by what is wrong. The "now" column is the message and help as they stand.

### A. Help that can now point at rests (principle 2; rests exist since 0.3)

| # | Code | Now | Proposed | Why |
| --- | --- | --- | --- | --- |
| M1 | E0401 (bar too short) | `bar 1 of melody lasts 3/4; 4/4 needs 1/4 more`, no help | same message; help **"fill it with a rest such as `r/4`"** | The most common mistake, and until 0.3 there was no fix to offer. The rest's length would be written from the missing amount (`r/4`, `r/8.`) when it is one note long, otherwise the help says "add 1/4 more" |
| M2 | E0402 (bar too long) | `bar 1 of melody lasts 5/4; 4/4 is 1/4 shorter`, no help | same message; help **"shorten a note, or end the bar earlier with `|`"** | No help now |

### B. Help missing where one sentence would unblock the writer (principle 2)

| # | Code | Now (message) | Proposed help |
| --- | --- | --- | --- |
| M3 | E0105 | `%` is not a note, a name or a number | "remove it, or check it for a typo" |
| M4 | E0203 (time, title) | the time signature / title is already set | "keep one `time` line, at the top of the file" (and the same for `title`) |
| M5 | E0208 | `ties arrive in 0.4`; `hidden rests arrive in 1.1` | for `_`: "write `r` for a rest the score draws"; ties: none (nothing to do now) |
| M6 | E0209 | a block's closing `}` ends its line | "put anything after `}` on the next line" |
| M7 | E0301 (first note, two missing) | `the first note of a staff line needs an octave and a length` | see M12 |
| M8 | E0302 | `piano needs two staves; two-staff instruments arrive in 0.5` | "use violin, flute or cello for now" |
| M9 | E0303 | `block 1..3 has 3 bars; melody has 1` | "write `block 1` for one bar, or add bars to the line" (worked out from the real numbers) |
| M10 | E0304 | `this block starts at bar 2; the piece starts at bar 1` | "start the block at bar 1" (the bar the piece expects) |
| M11 | E0306, E0310, E0501 | `part vc is already declared`; `melody already has a line in this block`; `A9 is above the highest MIDI note, G9` | "give the part another name"; "write the staff once and put all its bars on one line, separated by `|`"; "write a lower octave, such as `A8`" |

### C. Wording that does not match what happened (principles 1, 4, 6)

| # | Code | Now | Proposed | Why |
| --- | --- | --- | --- | --- |
| M12 | E0301 (two missing) | `the first note of a staff line needs an octave and a length` | say only what is missing: **"the first note of a staff line needs an octave"** when only the octave is missing (as 0.3 already does after a rest), **"needs a length"** when only the length is, and the old sentence only when both are | `melody: C/4 D E F` already has its length, yet is told it needs one. This changes the approved `005c-first-note` and `012-first-note-alone` expectations, so it needs your approval |
| M13 | E0305 | `tuba is not an instrument in 0.1` | **"`tuba` is not an instrument Zhiyin knows"**, help unchanged ("use violin, flute or cello") | The version number is stale (this is 0.3) and means nothing to a writer |
| M14 | H0301 | `the carried octave makes A0, a sixth above C0` | "A0 is a sixth above the note before it, because the octave carried over" | Says what the writer sees (the note before) in the order they read it. Optional |
| M15 | E0303 | `block 1..4294967295 has 4294967295 bars; melody has 1` | keep, but the text is only reached by a huge range; no change needed | Listed so the audit is complete |
| M16 | R words | `R x8` says "`x8` is not a note"; `R4` says "`R` is not a note letter" | "`R4` is not a note: write `R` for a whole-bar rest, or `r/4` for a quarter rest" | Both used to say "rests arrive in 0.3", which became wrong when rests arrived |

### D. Reviewed and fine (no change proposed)

E0101, E0102, E0103, E0104, E0106, E0107, E0108, E0201, E0202 (all four), E0203 (key, tempo), E0204, E0205, E0206, E0207, E0209 (the others), E0210 (all seven), E0211 (all four), E0307, E0308, E0311, E0312, E0403, E0404, E0502, H0301 (the first), H0302.

### E. Internal messages (not for writers)

- **E0001** ("invalid Core IR: …") and **E0000** ("internal error: …") should never appear for a writer's mistake; they report a compiler bug. "Core IR" is compiler vocabulary, which the audit leaves because you chose that prefix (0.2, Q4) so a bug report names its source. No change proposed.

## What I could not check from the messages alone

- **Principle 5 (the exact place).** The approved positions point at the right word for every code I checked: E0401 and E0402 at the first note of the bar (`melody: C4/4 D E | F G A B` reports 1:9), E0303 and E0304 at the block's range (1:7). No change proposed.
