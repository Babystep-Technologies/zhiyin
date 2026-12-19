# Questions for Marshall, version 0.3

## Q1 · 2026-12-19 · F27 · answered

**Question.** A block with no staff line at all (`block 1 {` ⏎ `}`) is not covered by the contract. Decision L6 says a staff left out of a block rests, but it speaks of a block that has other lines. What should an empty block do?

**What I did (a safe default, easy to change).** An empty block keeps the error `E0309`, as in 0.1, with new help: `give the block a line, such as `vc: R``. Two reasons: an empty block is more often a typo than a bar of silence for every staff; and with a written range (`block 1..4000000000 {` ⏎ `}`) there is no line to say how many bars are meant, so rests for every staff could mean billions of events. A block that has at least one line, whatever the range, behaves as the contract says (hint `H0302`, rests for the staves left out).

**Options.**
- **A (current).** Empty block stays an error (`E0309`).
- **B.** An empty block with a written range makes every staff rest for that many bars, with the hint, and the compiler refuses ranges above some limit.
- **C.** An empty block is silently a block of silence for one bar.

**Answer (2026-12-19, Marshall in the conversation).** "agree, empty block should return an error": option A. An empty block keeps `E0309`, with the help `give the block a line, such as `vc: R``. No code change.

## Q2 · 2026-12-19 · F28 · answered

**Question.** The contract's third What's new example, **A staff left out** (`part vn violin` ⏎ `part vc cello` ⏎ `block 1 {` ⏎ `  vn: C4/1` ⏎ `}`), compiles with no error but with one **hint**, `H0302`. The contract says P7 checks that every example "compiles with no error". The approved test `P7` (`playground/tests/share.spec.mjs`, line 59) is stricter: it requires `out.diagnostics` to equal `[]`, so a hint fails it. Both cannot hold. Changing a protected test needs your approval, so I have stopped before writing anything for F28.

**Options.**
- **A (recommended).** Change P7 to fail only on errors: `expect(out.diagnostics.filter((d) => d.severity === "error")).toEqual([])`. This matches the contract's own wording, and the example shows the hint on purpose, as the thing the entry teaches. The change would carry `approved-by: Marshall`.
- **B.** Keep P7 as it is and change the example to compile with no hint, for instance by adding `  vc: R`. That loses the point of the entry (the left-out staff), so it would no longer show the hint it is about.
- **C.** Drop the third What's new entry; the contract's "three items" becomes two.

**Answer (2026-12-19, Marshall in the conversation).** "Ah, yes, go ahead with A". P7 now fails only on errors; hints are allowed.
