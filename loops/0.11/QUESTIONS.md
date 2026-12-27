# Questions for 0.11

All answered on 2026-12-27. The draft contract follows each answer. (First drafted for 1.0. Its questions about the line `zhiyin 1.0`, the public opening and the ways to install went to the implementation plan, "1.0".)

## Q1 · 2026-12-27 · the edition of the two pieces

The plan asks that both "match the edition", and names none. The text in the draft was typed from memory. **Recommendation:** you name the edition you own or trust and check the two scores against it, and I correct the text before any feature is built. For Bach the Bach-Gesellschaft edition is old enough to be free to use. If you have no edition at hand, may I download one to compare with? The one encoding found so far (Mutopia) has a share-alike licence, so I would compare with it and copy nothing.

**Answer:** Marshall, 2026-12-27: "approve all recommendations, find free full classical pieces - one from Bach, Chopin, Mozart, Beethoven". The pieces are now Bach's Invention No. 1, the first movement of Mozart's K. 545, Beethoven's Ecossaise WoO 23 and Chopin's Prelude Op. 28 No. 5, each checked against a free edition (contract, section 6). The Minuet in G, by Petzold, is no longer among them.

## Q2 · 2026-12-27 · the Minuet's repeats

Printed, each half of the Minuet is repeated, and repeat signs arrive in 0.13. **Recommendation:** 0.11 has the 32 bars, each half once, without the signs; 0.13 adds them. The other choice is to move plain repeat signs into 0.11.

**Answer:** The recommendation. (For the four pieces it means each half once, without repeat signs, which come in 0.13.)

## Q3 · 2026-12-27 · how eighths are beamed

Editions differ. **Recommendation:** in 4/4, four eighths under a beam, never across the middle of the bar; in 3/4, all six together; sixteenths by the beat. The other choice is beat by beat everywhere, so eighths in pairs. Neither can be chosen in the text in 0.11.

**Answer:** The recommendation. (Four eighths under a beam in 4/4, six in 3/4, sixteenths by the beat.)

## Q4 · 2026-12-27 · the left hand climbs high in the Invention

In bars 9 to 11 it goes up to B flat 4, on ledger lines above the bass staff, where some editions may change to a treble clef. **Recommendation:** ledger lines in 0.11; the notes are right and readable, and a `clef` word comes later. If your edition changes the clef, is that a difference you accept?

**Answer:** The recommendation. (Ledger lines, now for Mozart too.)

## Q5 · 2026-12-27 · the licence of the specification

The plan wants Creative Commons for the spec and corpus; MIT covers everything now. **Recommendation:** CC BY 4.0 for the texts in `spec/`, so that anyone may reuse them if they name the source; MIT stays for the code and the fixtures.

**Answer:** The recommendation. (CC BY 4.0 for the texts in `spec/`, MIT for the code and the fixtures.)

## Q6 · 2026-12-27 · two foundations the plan wanted from the start

The plan's "Built to evolve" lists a lossless syntax tree and note IDs that last. The compiler has neither: its tree drops spaces and comments, and IDs are positions. Nothing in 0.11 needs them, and both can be added without breaking a file. **Recommendation:** move both to 0.16, with the formatter and click-to-source, and say so in the plan.

**Answer:** The recommendation. (Both move to 0.16.)

## Q7 · 2026-12-27 · the reference and the conformance suite, now or at 1.0?

They were planned for a 1.0 that came next. Now eight versions of new syntax come before it, and each would have to update both. **Recommendation:** move F89 and F90 to 1.0, and keep F88 (every error with an example), which helps at once. The draft still has all three, because taking work out is your choice. The other choice is to keep them: tests would hold them in step with the compiler, at some cost in every version.

**Answer:** The recommendation. (The reference and the conformance suite move to 1.0; every error with an example stays.)
