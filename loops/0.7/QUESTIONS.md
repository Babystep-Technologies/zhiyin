# Questions for Marshall, version 0.7

Each question has a recommendation. The draft contract assumes the recommendation.

## Q1 · 2026-12-21 · Gate A · how to write the long grace

White paper decision 5 asks for `grace { }` for the short grace and "a second spelling for the long one". **Recommendation:** `grace long { D5 }`, which keeps one keyword and reads as English. Alternatives: `lean { D5 }` (a new keyword, shorter), or `appoggiatura { D5 }` (the musician's word, long to type).

## Q2 · 2026-12-21 · Gate A · the default `ornaments` style

`ornaments baroque` plays a short grace on the beat; `ornaments modern` plays it just before the beat. **Recommendation:** `baroque` by default. V1's acceptance pieces (the Minuet in G and the Bach Invention) are Baroque, and on the beat never reaches into the note before (which may be a rest, in the bar before, or absent). The alternative is `modern`, which suits the lo-fi and pop pieces of the benchmark better.

## Q3 · 2026-12-21 · Gate A · how long a short grace sounds

The white paper's worked example uses 1/32 of a whole note as a placeholder (about 60 ms at tempo 120). **Recommendation:** keep 1/32 per grace, capped at half of the note it takes time from (D6). It is a length in the music, so a grace is quicker at a faster tempo. The alternative is a fixed time in milliseconds, which does not change with tempo but does not land on exact fractions, so the oracle could not check it exactly.

## Q4 · 2026-12-21 · Gate A · the 0.6 leftovers in 0.7

You said at Gate B that the leftover minors (E06, E08 second half, E09, E12) move to 0.7. **Recommendation:** F56 as written (D11), also closing E10 by putting `ChordName` and its `quality` into the spec. E11 stays as it is.

## Q5 · 2026-12-21 · Gate A · the Core IR change (D7) and the protected tests and tools

Approval of D7 (the `Grace` event, `Position.order` below zero, the piece's `ornaments` field, invariant 12), the extension of invariant 11 (D11, E10), and the changes to `011-E0208`, P7, `tools/oracle.py` and `tools/verify.py` listed in section 6 "Changed expectations". **Recommendation:** approve.

## Q6 · 2026-12-21 · Gate A · no tutorial lesson in 0.7

The plan puts lesson 11 ("Ornaments": `grace`, `!tr`, `!mordent`) with 0.8, and at the 0.6 Gate A you said to finish building out the language before the tutorial. **Recommendation:** no lesson in 0.7; lesson 11 is written with the tutorial after 0.8.
