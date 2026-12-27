# Questions for 0.11

Q1 to Q8 answered on 2026-12-27. The contract follows each answer. (First drafted for 1.0. Its questions about the line `zhiyin 1.0`, the public opening and the ways to install went to the implementation plan, "1.0".)

## Q1 · 2026-12-27 · the edition of the two pieces

The plan asks that both "match the edition", and names none. The text in the draft was typed from memory. **Recommendation:** you name the edition you own or trust and check the two scores against it, and I correct the text before any feature is built. For Bach the Bach-Gesellschaft edition is old enough to be free to use. If you have no edition at hand, may I download one to compare with? The one encoding found so far (Mutopia) has a share-alike licence, so I would compare with it and copy nothing.

**Answer:** Marshall, 2026-12-27: "approve all recommendations, find free full classical pieces - one from Bach, Chopin, Mozart, Beethoven". First answer: the Invention No. 1, K. 545 (first movement), Beethoven's Ecossaise WoO 23 and Chopin's Prelude Op. 28 No. 5. The same day Marshall chose better-known ones: "let's do Beethoven Fur Elise, Chopin Nocturne in Eb major, Bach Invention, and Mozart Sonata facil". The Minuet in G, by Petzold, is no longer among them.

## Q2 · 2026-12-27 · the Minuet's repeats

Printed, each half of the Minuet is repeated, and repeat signs arrive in 0.13. **Recommendation:** 0.11 has the 32 bars, each half once, without the signs; 0.13 adds them. The other choice is to move plain repeat signs into 0.11.

**Answer:** The recommendation. (For the pieces it means each half once, without repeat signs, which come in 0.13.)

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

## Q8 · 2026-12-27 · when Für Elise and the Nocturne come

Neither can be written completely today.

| | Für Elise, WoO 59 | Nocturne in E flat, Op. 9 No. 2 |
| --- | --- | --- |
| Triplets and other tuplets | five bars of sixteenth triplets | bars 16, 18, 24 and 29 |
| Two voices in one hand | no | the left hand of bars 31 and 33 |
| A bar in free time | no | the cadenza, bar 32 |
| Pedal | yes | in nearly every bar; it sounds dry without |

All of this is what the plan already gives 0.12. Three things stay approximate even then: the upbeat is a full bar that starts with rests, the repeats of Für Elise come in 0.13, and small notes that end a trill have no version yet.

**Recommendation:** 0.11 has Bach and Mozart; Für Elise and the Nocturne are the two pieces that 0.12 must deliver. The other choices: move only tuplets into 0.11, which brings Für Elise (without pedal) but not the Nocturne; or join 0.11 and 0.12, which brings all four at once, much later.

**Answer:** Marshall, 2026-12-27: "approve both texts and 0.12 plan". The recommendation.

## Q9 · 2026-12-27 · three details of the beam rules (F83)

The contract does not say these. None of its examples depends on them, so F83 is built with the recommendation, and each is one line to change.

1. `/32` and `/64` times (3/32) are allowed, and rule 2 names no beat for them. **Recommendation:** as in `/16`: three units, or two.
2. A note that starts in one beat and ends in the next, as the second of `C/8. D/8.`. **Recommendation:** it belongs to the beat it starts in, so the two are joined.
3. "Beats of nothing shorter or dotted" (rule 3): **Recommendation:** rests count too, so in `C/8 D E r/16 r/16` the E keeps its flag.

**Answer:** open.

## Q10 · 2026-12-27 · a dynamic belongs to the hand it is written in

Marshall: "the `p` should only be for one hand, if I put `p` in `lh`, only `lh` should have the softer effect", then "and I should have the option to specify `p` in both hands too". This replaces Q1 and Q10 of 0.9 (D5 there, R26 and R27 in the spec), where a plain dynamic in either hand set both. The rule is decided. Its spelling for both hands and the changes to approved tests need approval.

**Recommendation:**

1. **One hand:** a plain `p` or `cresc { }` on the piano sets only the hand whose line it is in. It prints above the right hand's staff or below the left hand's, so the page shows whose it is.
2. **Both hands:** `p:both` and `cresc:both { }`, in either line. It prints once, between the staves. The same plain dynamic in both lines at the same moment does the same, as today. `:both` is needed because the other hand may be holding a note where the dynamic starts, and then there is no place to write it there.
3. `p:rh` and `p:lh` go on working and mean the same as `p` on that line.
4. `p:both` on a part with one staff is E0219, as `p:rh` is.

The Core IR keeps its shape. A part with one staff does not change.

**Approved fixtures.** Seven use the old rule. Each gets `:both` where it means both hands, and **every expected note, loudness and sign stays as it is**:

| Fixture | Becomes |
| --- | --- |
| 049d | `pno.rh: p:both C5/2 D` |
| 049e | `pno.rh: f C5/2 mp:both D` |
| 049i | `pno.lh: C3/2 f:both D` |
| 050f | `pno.rh: p:both cresc:both { C5/2 D } \| f:both E5/1` |
| 050g | `pno.rh: cresc:rh { C5/2 D } \| f:both E5/1` |
| 051g | `cresc:both { A C6 }` |
| 060c | `pno.rh: p:both C5/1` |

The Mozart (067a) gets `:both` on each of its dynamics and hairpins, and sounds and prints as approved. Tests in `crates/` and `playground/tests/` that rely on the old rule change in the same way. The What's new text of 0.9 loses "for both hands of a piano"; 0.11 says the new rule.

**New fixtures** (a new feature, F90, before F87), each after `part pno piano`:

| Fixture | Text | Expected |
| --- | --- | --- |
| 068a right hand only | `pno.rh: p C5/2 D` ⏎ `pno.lh: C3/1` | rh 52, 52; lh 80. `p` above |
| 068b left hand only | `pno.rh: C5/1` ⏎ `pno.lh: p C3/2 D` | rh 80; lh 52, 52. `p` below the left hand |
| 068c both, then one | `pno.rh: p:both C5/2 f D` ⏎ `pno.lh: C3/2 D` | rh 52, 96; lh 52, 52. `p` between, `f` above |
| 068d a hairpin in one hand | `pno.rh: C5/1 \| D5/1` ⏎ `pno.lh: p cresc { C3/2 D } \| f E3/1` | rh 80, 80; lh 52, 74, 96. All below the left hand |
| 068-E0219-both | `melody: p:both C4/1` (no `part` line) | E0219 1:9 "`p:both` is for the two hands of a piano, and this line has no hands", help "write `p`" |

**Answer:** open.
