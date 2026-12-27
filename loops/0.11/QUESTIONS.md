# Questions for 0.11

Q1 to Q10 answered on 2026-12-27. The contract follows each answer. (First drafted for 1.0. Its questions about the line `zhiyin 1.0`, the public opening and the ways to install went to the implementation plan, "1.0".)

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

**Answer:** Marshall, 2026-12-27: "approve the test changes and beam details, continue with F84". The recommendations.

## Q10 · 2026-12-27 · a dynamic belongs to the hand it is written in

Marshall: "the `p` should only be for one hand, if I put `p` in `lh`, only `lh` should have the softer effect". Then, to a proposed `p:both`: "no, if I need p in both, I will right `p` separately in each of the lh, rh, but the compiler should be smart enough to handle the engraving for 3 different situations: `lh` only, `rh` only, and in both `lh` and `rh`, the engraving MUST follow the expectation of the musicians". This replaces Q1 and Q10 of 0.9 (D5 there), where a plain dynamic in either hand set both.

**The rule** (R26 and R27 of the spec), for dynamics and hairpins:

| Written in | Heard in | Printed |
| --- | --- | --- |
| the right hand | the right hand | above the upper staff |
| the left hand | the left hand | below the lower staff |
| both, the same at the same moment | both | once, between the staves |
| both, different at the same moment | each its own | above, and below |

`p:rh` and `p:lh` still work and mean the same as `p` on that line. The error "this hairpin is for both hands, so it cannot arrive at `ff:rh`" can no longer happen and is gone. The Core IR keeps its shape: `one_hand` is now true for every dynamic and hairpin on a piano. A part with one staff does not change.

**Approved tests that change.** No expected note, loudness, sign or place changes, and no sound snapshot. What the texts said for both hands is now written in both:

| What | Change |
| --- | --- |
| 049d, 060c | the left hand gains `p` |
| 049e | the left hand gains `mp` before its second note |
| 049i | the right hand gains `f` before its second note |
| 050f | the left hand gains `p cresc { … } \| f` |
| 050g | the left hand gains `f` before its second bar |
| 051g | the left hand gains `cresc { [A3 C4] }` |
| their Core IR snapshots, and 049h's | `one_hand`, the added dynamics, new source places |
| the score snapshot of 049i | one `<direction>` stands earlier in the file, at the same place in the music |
| `crates/zhiyin/tests/arrival.rs` | two texts write the hairpin in both hands; the test of the removed error is replaced by one that `p:rh` means `p` |
| 067a, the Mozart | each dynamic and hairpin is written in both hands. Its sound and performance are the same to the byte, and its score too, but for the place of two `<direction>` lines in the file |

**New fixtures** (feature F90, before F84), each after `part pno piano`:

| Fixture | Text | Expected |
| --- | --- | --- |
| 068a right hand only | `pno.rh: p C5/2 D` ⏎ `pno.lh: C3/1` | rh 52, 52; lh 80. `p` above |
| 068b left hand only | `pno.rh: C5/1` ⏎ `pno.lh: p C3/2 D` | rh 80; lh 52, 52. `p` below the left hand |
| 068c both, then one | `pno.rh: p C5/2 f D` ⏎ `pno.lh: p C3/2 D` | rh 52, 96; lh 52, 52. One `p` between, `f` above |
| 068d a hairpin in one hand | `pno.rh: C5/1 \| D5/1` ⏎ `pno.lh: p cresc { C3/2 D } \| f E3/1` | rh 80, 80; lh 52, 74, 96. All below the left hand |

**Answer:** the rule is Marshall's. The changes to approved tests: Marshall, 2026-12-27: "approve the test changes and beam details, continue with F84".

## Q11: the checker cannot read one key struck by both hands (F86)

**Where.** The Bach, bar 13: the last sixteenth of beat 2 is E4 in both hands, struck and released together. The text is right (all 458 notes agree with the Humdrum encoding), and so is the MIDI file: two note-ons, two note-offs. But `notes_from_midi` in `tools/oracle.py` remembers one note for each key, so the second note-off stops it with `KeyError: 64`. No earlier fixture has such a place. The Mozart has none.

**Proposal.** `notes_from_midi` keeps a list for each key, and the first struck is the first to end. Two lines change:

```
open_notes.setdefault(msg.note, []).append((now, msg.velocity))
start, velocity = open_notes[msg.note].pop(0)
```

**Tried on a copy, outside the repository.** The Bach passes every check of the oracle. The other 536 fixtures give the same results as before. Three deliberate errors in that E4 (one of the two missing, one with a wrong key, one released on a wrong key) are still caught.

**What stays as it is.** The compiler and the sound do not change. The known limit of 0.8 holds: when the hands release a shared key at different times, the first to let go ends the sound.

**Answer (Marshall, 2026-12-27):** "approve the oracle change, finish F86".

## Q12: `./verify` takes more than twice as long with the Mozart

**What.** The full run took 6 min 9 s with 067a, against about 2.5 minutes before. Nearly all of it is one worker on two checks of that piece, which compare each of its 125 rests with each of its 1,334 played notes.

**Proposal.** Ask the same questions once instead of thousands of times; nothing is checked less. In `tools/oracle.py`, `check_reader` works out the notes each staff should leave to its rests once per staff instead of once per rest. In `tools/verify.py`, `check_sound_wav` remembers the second at which each place sounds.

**Tried on a copy, outside the repository.** On 067a the first check takes 1.5 s instead of 18, the second 9 s instead of more than 110. The other 537 fixtures give the same results, and the three deliberate errors of Q11 are still caught.

**Answer (Marshall, 2026-12-27):** "approve the faster checks, continue with F88".

## Q13: Marshall's pass over the error messages (F88, D6)

`spec/errors.md` has one example for each of the 81 codes. Marshall reads it once; each wording they change is a revision of the contract. Noticed while writing it, and not changed:

1. **`zy check` never prints the advice.** It shows `E0101: Error 1:9 notes use capital letters`, but not "write Bb4 (B-flat)". The playground shows both. **Recommendation:** print a second line, `  help: write Bb4 (B-flat)`, from every `zy` command that prints problems.
2. **Nine examples have no advice:** E0206, E0213, E0215, E0216, E0218, E0321, E0322, E0505, E0506. Most say enough. **Recommendation:** give it to E0206 and E0321: "write a note, such as `D4/2`, or define `dom` with `let` first", and "put the grace notes before the first note of the tie, or remove the `~`".
3. **E0320 says "a grace needs a note after it in the bar".** The others say "grace notes". **Recommendation:** "grace notes need a note after them in the bar".

**Answer (Marshall, 2026-12-27):** "approve all three message changes, continue with F89". Revision 3 of the contract.

## Q14: one `sfz` when both hands have it

**What.** With `!sfz` in both hands of a piano at one moment, the score prints two, one under each staff. `p` and `f` print once, between the staves (D8).

**Decision (Marshall, 2026-12-27):** "yes, print `sfz` once when both hands have it".

**What follows from it.** An `sfz` in the right hand alone prints between the staves today, where the shared one now goes, so the page could not say which it is. **Recommendation:** place it as D8 places a dynamic: the right hand's own above its staff, the left hand's own below. An `sfz` and a dynamic are written side by side only when both are for the same hand or hands.

**What changes.** The score only, not the sound. New fixtures 069a (both hands), 069b (one hand) and 069c (with a dynamic); no approved fixture or snapshot changes, since none has an `sfz` on a piano. One approved browser test does change: in `playground/tests/evaluation-0-9.spec.mjs`, "a dynamic and an sfz on one note stand side by side", two piano texts have `!sfz` in both hands. They now print 2 signs instead of 5, and 3 instead of 6, because the `sfz` is there once and the `f` of the left hand stands alone below. `tools/oracle.py` works out the loudness from the page, so it must read an `sfz` between the staves as one for both hands: `printed_touches` gives it to the left hand's note there too, and `marks_from_musicxml` lists the sign once.

**Answer (Marshall, 2026-12-27):** "approve all". Revision 4 of the contract.

## Q15: the evaluation of 0.11

`EVALUATION.md` has 11 findings, none a blocker. F83 to F90 hold.

**Fixed without a question,** because the contract already says what should happen, or it is a plain bug: E01 (the first half of a tied note is cut), E02 (the line is late after small notes), E03 (Escape and a part selected in the source), E05 (Page Down after a click on Play), E06 (the next tune while the sounds load). Each gets a browser test in a new file; no approved test changes.

**For Marshall:**

1. **E04, the player while the text has an error.** Resume, a chosen place and the slider all play from the beginning, although the player shows another place. **Recommendation:** what rules 2 and 4 say, at once and not only when the text compiles again: the first keystroke forgets the place, the part and the pause, so the button says "Play". The last good score can still be played, and the slider moves in it.
2. **E07, two explanations in `spec/errors.md`.** **Recommendation:** E0102: "A letter that is not a note, such as `H`, the German name of B." E0303: "The bars do not match: the lines have different numbers of bars, or the bar numbers of the block are wrong."
3. **E08, a rectangle in the score with Highlight off** does nothing. **Recommendation:** it chooses a part all the same; Highlight only decides about the colours.
4. **E09, a click on a word in the source** puts Follow aside. **Recommendation:** it leaves Follow on, as a click on a note in the score does; scrolling or typing in the source still puts it aside.

**No change recommended:** E10 (the slider at its very end leaves nothing to play). E11 (gaps in the tests) is closed by the new tests, except that no selftest breaks the final barline or the hand of a dynamic; adding two cases changes `tools/verify.py`. **Recommendation:** add them.

**Answer (Marshall, 2026-12-27):** "approve all". Revision 4 of the contract. A click in the source and a scroll there are told apart by whether the box scrolls while the pointer is down.

## Q16: `pp` sounds like another instrument

**Marshall, at Gate B (2026-12-27),** with `pno.lh: pp C4/8 G E G C G E G`: "when I put `pp` the sound doesn't become softer, it just almost different instrument. Make sure that it's still the same instrument, but sound softer. The `p, pp, ppp` / `f, ff, fff` should have consistency".

**Cause.** The piano of GeneralUser GS has a layer for each range of loudness. The softest, below 50, opens its filter wide, and a rule in the file (a modulator) closes it again the softer the note is. `rustysynth` leaves those rules out. So `pp` (40) and `ppp` (30) had the bright overtones of `fff`, and `p` (52) did not. In the bass, where a performance is softer, `p` had the fault too.

**Change.** `crates/zy-synth/src/voicing.rs` writes that rule out as plain settings, one for each loudness, before `rustysynth` reads the file. The loudness numbers of R26, the MIDI files and the scores stay as they are, and there is no new dependency. The guitar, violin, cello and flute do not jump and do not change.

**Measured** on that line: the overtones between 3.2 and 6.4 kHz, in dB against the whole sound.

| | ppp | pp | p | mp | mf | f | ff | fff |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| before | -18 | -18 | -40 | -35 | -30 | -25 | -19 | -18 |
| after | -48 | -45 | -40 | -35 | -30 | -25 | -19 | -18 |

`crates/zy-synth/tests/dynamics.rs` checks five notes from C2 to C6 at all eight dynamics: each step is louder and never duller. It failed before the change.

**Known limit.** Above C6 the soft notes of this sound file lose more than elsewhere: C7 in `ppp` is 20 dB below `mf`, where C4 is 16 below.

**Answer (Marshall, 2026-12-27):** "yes it sounds like one piano now, approve 0.11". Revision 5 of the contract.
