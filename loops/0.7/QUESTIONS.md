# Questions for Marshall, version 0.7

Each question has a recommendation. Q3 was revised and Q7, Q8 added on 2026-12-23. The draft contract assumes the recommendation.

## Q1 · 2026-12-21 · Gate A · how to write the long grace

White paper decision 5 asks for `grace { }` for the short grace and "a second spelling for the long one". **Recommendation:** `grace long { D5 }`, which keeps one keyword and reads as English. Alternatives: `lean { D5 }` (a new keyword, shorter), or `appoggiatura { D5 }` (the musician's word, long to type).

## Q2 · 2026-12-21 · Gate A · the default `ornaments` style

`ornaments baroque` plays a short grace on the beat; `ornaments modern` plays it just before the beat. **Recommendation:** `baroque` by default. V1's acceptance pieces (the Minuet in G and the Bach Invention) are Baroque, and on the beat never reaches into the note before (which may be a rest, in the bar before, or absent). The alternative is `modern`, which suits the lo-fi and pop pieces of the benchmark better.

## Q3 · 2026-12-21 · Gate A · how long a short grace sounds

The white paper's worked example uses 1/32 of a whole note as a placeholder (about 60 ms at tempo 120). **Recommendation:** keep 1/32 per grace (an eighth of a beat in 4/4), capped at half of the note it takes time from (D6). It is a length in the music, so a grace is quicker at a faster tempo: 125 ms at ♩ = 60, 62 ms at ♩ = 120, 42 ms at ♩ = 180. A grace never overlaps its note, so the synthesizer strikes each one cleanly; only a group of four or more before a sixteenth at a fast tempo gets very short (12 ms each at ♩ = 160), which sounds like a smear, as it does when a pianist plays it. The alternative is a fixed time in milliseconds, which does not change with tempo but does not land on exact fractions, so the oracle could not check it exactly.

## Q4 · 2026-12-21 · Gate A · the 0.6 leftovers in 0.7

You said at Gate B that the leftover minors (E06, E08 second half, E09, E12) move to 0.7. **Recommendation:** F56 as written (D11), also closing E10 by putting `ChordName` and its `quality` into the spec. E11 stays as it is.

## Q5 · 2026-12-21 · Gate A · the Core IR change (D7) and the protected tests and tools

Approval of D7 (the `Grace` event, `Position.order` below zero, the piece's `ornaments` field, invariant 12), the extension of invariant 11 (D11, E10), and the changes to `011-E0208`, P7, `tools/oracle.py` and `tools/verify.py` listed in section 6 "Changed expectations". **Recommendation:** approve.

## Q6 · 2026-12-21 · Gate A · no tutorial lesson in 0.7

The plan puts lesson 11 ("Ornaments": `grace`, `!tr`, `!mordent`) with 0.8, and at the 0.6 Gate A you said to finish building out the language before the tutorial. **Recommendation:** no lesson in 0.7; lesson 11 is written with the tutorial after 0.8.

## Q7 · 2026-12-23 · Gate A · the slash on a short grace

Modern editions slash a single short grace and print a quick group without a slash; many 19th-century editions print a single quick grace as an unslashed sixteenth (Clara Schumann, Polonaise Op. 1 No. 2, bar 1, in the music21 corpus). **Recommendation:** 0.7 prints the modern way (D8), so `grace { D5 }` is a slashed eighth. A way to ask for the edition's look (an unslashed sixteenth that still plays short) waits for a later version. The alternative is to add it now, such as `grace { D5/16 } !noslash`.

## Q8 · 2026-12-23 · Gate A · a long grace with its own length

Mozart writes the appoggiatura's length: in the "Hunt" Quartet, K. 458, first violin, bar 3, a small sixteenth F before a dotted-eighth E-flat (music21 corpus; the MusicXML has an unslashed `<grace/>` 16th). The half-or-two-thirds rule would play and print it as an eighth. **Recommendation:** a long grace may give its length, which is printed and played as written (D2, D6, fixtures 039f and 039g); without one the rule applies. The alternative is the rule always, which cannot copy Mozart's notation.

## Answers · 2026-12-23 · Marshall

"1-2. For long/short grace notes, use their music term: appoggiatura and acciaccatura, I think it's most natural for musicians? 3 - what would musicians expect? If the recommendation matches what the musicians expect, then use that 4 - sounds good 5 - sounds good 6 - leave all tutorial lessons until AFTER the v1 is ready 7 - recommendation sounds good 8 - recommendation sounds good"

- **Q1:** the keywords are `acciaccatura { }` (short, one note or a quick group) and `appoggiatura { }` (long). `grace` is not a keyword; it gets help naming the two, and a near-miss spelling gets "did you mean" (contract D1, D10, fixtures 038-E0212-spelling and 011-E0208).
- **Q3:** musicians expect an acciaccatura to be as quick as the player can make it, about the same speed at any tempo, which the recommendation (a length in the music) did not give: at ♩ = 60 it would have been 125 ms and sluggish. So an acciaccatura sounds 1/16 of a second (62.5 ms), still capped at half of its note. At ♩ = 120 this is exactly the 1/32 of a whole note in every fixture, and at ♩ = 60 and 180 it falls on whole ticks (fixtures 038m, 038n), so the checks stay exact. An appoggiatura keeps its length in the music, which scales with the tempo, as players expect.
- **Q4, Q5, Q7, Q8:** as recommended.
- **Q6:** no tutorial lesson in 0.7, nor in any version before V1 is ready; the plan in zhiyin-studio is updated to match.
- **Q2 is still open.** The answer "1-2" was about the names; the default timing (`ornaments baroque`, on the beat) is asked again below.

## Q2 again · 2026-12-23 · the default timing of an acciaccatura

Following your rule for Q3, "what musicians expect": players today usually take a Baroque or Classical acciaccatura on the beat and a Romantic or later one (Chopin, and most pop and lo-fi) just before it. Neither default is right for every piece; the header line `ornaments modern` or `ornaments baroque` chooses. **Recommendation:** keep `baroque` (on the beat) as the default, because V1's two acceptance pieces are Bach and Mozart's era, and on the beat never needs time from a note in the bar before. The alternative is `modern`, which suits the benchmark's Chopin and pop pieces.

## Gate A · 2026-12-23 · Marshall

"approved the updated v0.7 version contract". Q2 is approved as drafted: `ornaments baroque` (on the beat) is the default.

## Q9 · 2026-12-23 · F57 · `!p` has two approved answers

D12 and fixture `042-E0208-bang-dynamic` say `melody: C4/1 !p` is E0208 "dynamics are written without `!`: `p`; they arrive in 0.9". The approved 0.5 fixture `031c-E0208-mark` has the same input and expects "marks and slurs arrive in 0.9". Section 6 says no existing fixture has `!p`; that was a mistake, and both cannot pass.

**Recommendation:** in `tests/fixtures/031c-E0208-mark/input.zy`, change `!p` to `!accent`. The fixture then still checks what it was written for (a mark that is not built yet); its expected message, its position (1:14) and its snapshot stay as they are, and `!p` is covered by the 042 fixture. The alternative is to keep the old message for `!p`, dropping that part of D12 and the 042 fixture.

Everything else in F57 is implemented locally and every other fixture's diagnostics match.

**Answer (Marshall, 2026-12-23):** "yes approve": `031c-E0208-mark` now uses `!accent`.

## Q10 to Q12 · 2026-12-23 · after the evaluation

- **Q10 (E03): can a chord be named `ornaments`?** It could in 0.6. **Answer (Marshall):** "why would a chord be named ornaments? Let's block it in 0.7". It stays E0118; using the blocked name gives no second error.
- **Q11 (E07): how many notes may an acciaccatura have?** Very large groups rounded to no time at all and never stopped sounding. Recommended: at most 8 (an octave scale; half a second), because a longer run is a small cadenza, played freely. **Answer (Marshall):** "beyond 8 ornaments, yes let's make it its own feature version with examples". More than 8 is E0215. Longer runs come in 1.1, with `run` (Marshall, 2026-12-24: "yes to 2").
- **Q12 (E10): is a second `ornaments` line an error?** **Answer (Marshall):** "Yes, make it an error". It is E0203, like a second `tempo`.

## Q13 · 2026-12-23 · second evaluation, F1 · eight grace notes that round to nothing

Eight acciaccaturas in `ornaments modern` can still get no time at all, and then never stop sounding, when the note before them has already given almost all of its own time to an appoggiatura: `appoggiatura { D5/64.. } C5/32 acciaccatura { C4 D E F G A B C5 } E5/32`. That leaves 15 ticks; half is 7, and 7 shared by 8 rounds down to 0. D6 says "rounded down to whole ticks" and nothing about zero.

**Recommendation:** each grace note sounds at least 1 tick, even where that passes the half (here 8 of 15 ticks). It changes D6's rounding rule, one line in `crates/zy-midi` and the matching line in `tools/oracle.py`, and adds one fixture. The alternative is an error for a group that does not fit, which would be hard to explain to a musician.

**Revised recommendation (2026-12-24), after Marshall asked what musicians would expect:** when the note before leaves no time for the group, play the group on the beat, taking its time from the main note, as D6 already does when nothing comes before it. Every grace note then has at least 3 ticks, so no new rounding rule is needed. The other options are 1 tick each (as above) and an error. **Answer (Marshall, 2026-12-24):** "Lets do C", the group on the beat.

## Q14 · 2026-12-24 · Gate B · a shorter word for grace notes

Marshall asked whether `acciaccatura` and `appoggiatura` have commonly known short forms. None is standard. `grace { }` could later be a short way to write `acciaccatura { }`; `grace {` is an error today, so adding it breaks nothing. **Answer (Marshall):** "keep 0.7 as it". Adding it later is not decided.
