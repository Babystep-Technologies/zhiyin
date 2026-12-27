# Questions for 1.0

All for Gate A. The draft contract follows each recommendation.

## Q1 · 2026-12-27 · the edition of the two pieces

The plan asks that both "match the edition", and names none. The text in the draft was typed from memory. **Recommendation:** you name the edition you own or trust and check the two scores against it, and I correct the text before any feature is built. For Bach the Bach-Gesellschaft edition is old enough to be free to use. If you have no edition at hand, may I download one to compare with? The one encoding found so far (Mutopia) has a share-alike licence, so I would compare with it and copy nothing.

**Answer:** open.

## Q2 · 2026-12-27 · the Minuet's repeats

Printed, each half of the Minuet is repeated, and repeat signs arrive in 1.2. **Recommendation:** 1.0 has the 32 bars, each half once, without the signs; 1.2 adds them. The other choice is to move plain repeat signs into 1.0.

**Answer:** open.

## Q3 · 2026-12-27 · must a file have the line `zhiyin 1.0`?

The plan says every file starts with it. Then `melody: C4/4 D E F` is no longer a whole piece, and every fixture and example needs a line more. **Recommendation:** optional. With the line, a file is protected by the promise; without it, it follows the program that reads it.

**Answer:** open.

## Q4 · 2026-12-27 · how eighths are beamed

Editions differ. **Recommendation:** in 4/4, four eighths under a beam, never across the middle of the bar; in 3/4, all six together; sixteenths by the beat. The other choice is beat by beat everywhere, so eighths in pairs. Neither can be chosen in the text in 1.0.

**Answer:** open.

## Q5 · 2026-12-27 · the left hand climbs high in the Invention

In bars 9 to 11 it goes up to B flat 4, on ledger lines above the bass staff, where some editions may change to a treble clef. **Recommendation:** ledger lines in 1.0; the notes are right and readable, and a `clef` word comes later. If your edition changes the clef, is that a difference you accept?

**Answer:** open.

## Q6 · 2026-12-27 · does the public opening wait?

The plan leaves open whether it waits for the tutorial, and wants the name "Zhiyin" reviewed before a release, because a new name after 1.0 is costly. It notes a live US trademark in Class 9, the class for software; the white paper lists that check as outstanding, and I found no record that it was done. **Recommendation:** finish and tag 1.0 without announcing it, and announce when the tutorial is ready and the name is checked. The check is yours to arrange, with a lawyer if you want certainty; the repository and the programs already carry the name.

**Answer:** open.

## Q7 · 2026-12-27 · the licence of the specification

The plan wants Creative Commons for the spec and corpus; MIT covers everything now. **Recommendation:** CC BY 4.0 for the texts in `spec/`, so that anyone may reuse them if they name the source; MIT stays for the code and the fixtures.

**Answer:** open.

## Q8 · 2026-12-27 · ways to install

**Recommendation:** in 1.0, one line for macOS and Linux and one for Windows, both from the GitHub Release. Later: Homebrew (it needs a second repository), `cargo install zhiyin` (it needs seven packages on crates.io, under names that cannot be taken back) and Apple's signature (it needs a paid account).

**Answer:** open.

## Q9 · 2026-12-27 · two foundations the plan wanted from the start

The plan's "Built to evolve" lists a lossless syntax tree and note IDs that last. The compiler has neither: its tree drops spaces and comments, and IDs are positions. Nothing in 1.0 needs them, and both can be added without breaking a file. **Recommendation:** move both to 1.5, with the formatter and click-to-source, and say so in the plan.

**Answer:** open.
