# Questions for Marshall, version 0.3

## Q1 · 2026-12-19 · F27 · answered

**Question.** A block with no staff line at all (`block 1 {` ⏎ `}`) is not covered by the contract. Decision L6 says a staff left out of a block rests, but it speaks of a block that has other lines. What should an empty block do?

**What I did (a safe default, easy to change).** An empty block keeps the error `E0309`, as in 0.1, with new help: `give the block a line, such as `vc: R``. Two reasons: an empty block is more often a typo than a bar of silence for every staff; and with a written range (`block 1..4000000000 {` ⏎ `}`) there is no line to say how many bars are meant, so rests for every staff could mean billions of events. A block that has at least one line, whatever the range, behaves as the contract says (hint `H0302`, rests for the staves left out).

**Options.**
- **A (current).** Empty block stays an error (`E0309`).
- **B.** An empty block with a written range makes every staff rest for that many bars, with the hint, and the compiler refuses ranges above some limit.
- **C.** An empty block is silently a block of silence for one bar.

**Answer (2026-12-19, Marshall in the conversation).** "agree, empty block should return an error": option A. An empty block keeps `E0309`, with the help `give the block a line, such as `vc: R``. No code change.
