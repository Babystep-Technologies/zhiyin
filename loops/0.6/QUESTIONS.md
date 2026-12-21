# Questions for Marshall, version 0.6

Each question has a recommendation. The draft contract assumes the recommendation.

## Q1 · 2026-12-20 · Gate A · order: 0.6 before the tutorial editor T1?

The plan says the order is 0.5, T1 (the tutorial editor), T2 (lessons 1 to 9), then 0.6. You asked for 0.6 now, so this draft is 0.6. **Recommendation:** go ahead with 0.6; the plan is updated to say T1 and T2 follow it.

## Q2 · 2026-12-20 · Gate A · `let` holds one chord only

White paper 3a speaks of `let` for "named chords and phrases". D7 limits 0.6 to one bracketed chord (listed or named); phrases (several notes in a bar) come with 1.2. **Recommendation:** accept. The alternative is to allow any bar content now, which needs rules for length carrying and bar sums inside a `let`.

## Q3 · 2026-12-20 · Gate A · include the four small fixes from the 0.5 evaluation (F50, D13)?

E02 (a bad chord length gives a false second error), E07 (`pno.rh.x:` names the wrong error), E04 (a corrupt SoundFont message names no file; the cached copy is not re-checked), E05 (a directory as SoundFont says "not found"). **Recommendation:** yes, they are small and message-only.

## Q4 · 2026-12-20 · Gate A · tutorial lesson 10 in 0.6 (D14)?

The plan lists "tutorial lesson 10: chords by name" under 0.6, but the tutorial site does not exist yet (T1 and T2 are not started). **Recommendation:** leave lesson 10 out of 0.6 and write it when T2 exists; F52 is then dropped.

## Q5 · 2026-12-20 · Gate A · the Core IR change (D10) and protected tools

Approval of D10 (the optional `name` on a chord, invariant 11) and of the changes to `tools/oracle.py`, `tools/verify.py` and P7 listed in section 6 "Changed expectations". **Recommendation:** approve.

## Answers · 2026-12-20 · Marshall

"1. Yes, finish building out before we do the tutorial 2. sounds good 3. yes 4. yes, same as 1 5. yes". Q1 to Q5 are all as recommended. F52 and lesson 10 are dropped from 0.6; the tutorial (T1, T2) follows 0.6.

## Q6 · 2026-12-20 · F47 · open, does not block

Contract section 6 says a note line's `start` is "inside the bar". The oracle (and every earlier fixture, such as 029c) counts `start` from the beginning of the piece. For the one-bar fixtures nothing differs; the multi-bar ones (033c to 033f, 033h) use absolute starts, with the same pitches and lengths as the contract. Only that sentence is wrong. **Also decided in F47:** a named chord gives no leap hint (so 033k has no diagnostic, as the contract expects), and `bass` equal to the root changes nothing. If you want the sentence corrected, say so and I will edit it with your approval.

## Q7 · 2026-12-20 · F51 · answered

The contract's "What's new" example for `named-chord`, `melody: [D4 m7]/2 [G3 7]/2 [C4 maj7]/1`, is two bars of music in one 4/4 bar (E0402), and P7 and P30 need every example to compile. Marshall chose to add a barline: `melody: [D4 m7]/2 [G3 7]/2 | [C4 maj7]/1`. The contract is corrected in the same commit.
