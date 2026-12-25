# Questions for Marshall, version 0.9

Each question has a recommendation, and the draft contract assumes it.

## Q1 · 2026-12-24 · Gate A · does a dynamic belong to one hand or to both?

The white paper leaves this open. **Recommendation:** to both hands, because one *p* printed between the two piano staves governs both. So `pno.rh: p C5/1` also softens the left hand. To make the hands differ, write a dynamic in both lines at the same moment: `f` in the right hand and `p` in the left. A later dynamic in only one line sets both hands again. Other parts never affect each other: the violin's `p` leaves the cello alone.

The alternative is one dynamic per hand, which is easier to explain, but then a pianist must write every `p` twice, and forgetting one leaves a loud left hand under a soft melody.

**Marshall, 2026-12-24:** "Pianist would expect `p` is just one hand right? if so, Let's only have it for 1 hand". **Still open:** checked, and the expectation is the other way round. A dynamic between the staves is read for both hands ([Dorico](https://steinberg.help/dorico/v1/en/dorico/topics/notation_reference/notation_reference_dynamics_placement_c.html) puts dynamics above and below only when each staff needs its own; a [forum post](https://forums.steinberg.net/t/piano-keyboard-dynamics-placement-playback-and-multiple-voices/1041809) quotes Gould, p. 323, to the same effect). The recommendation stays; asked again.

**Answer (Marshall, 2026-12-24):** "'and only places them above and below when each hand needs its own', so there needs to be a way to specify only `p` for one hand right?" So a plain dynamic sets both hands, and one hand alone gets a form of its own: Q10.

## Q2 · 2026-12-24 · Gate A · where `rit` and a new tempo are written

The white paper has `rit 6..7 to 4=90`, a line of its own that names bars. **Recommendation:** write them in the bar, like `cresc { }`: `rit { E5/4 D C5 B4 } | a-tempo C5/1`. A *rit.* often starts in the middle of a bar, which bar numbers cannot say; the words stand where they are printed; and adding a bar earlier does not break them. The tempo is for everyone, so it is written on one staff only. This changes the white paper's decided form, so it needs your word.

**Answer (Marshall, 2026-12-24):** "let `rit` go inside the bar", to match what musicians expect.

## Q3 · 2026-12-24 · Gate A · how loud each word is

MIDI loudness runs from 1 to 127, and everything has played at 80 so far. **Recommendation:** 80 stays `mf`, and the eight words are 30, 40, 52, 66, 80, 96, 112, 127. I measured our piano sound: with the usual numbers (16, 33, 49 …) `ppp` is 28 decibels below `mf` and nearly silent, and with these it is 16 below, with steps of about 4 to 5 decibels among the soft words and 2 to 3 among the loud ones. An accent adds 16 and `!sfz` 32. You can judge them by ear at Gate B; changing a number then is easy.

## Q4 · 2026-12-24 · Gate A · what a slur sounds like next to plain notes

The white paper says a plain note has a small gap after it and a slurred one does not. But since 0.1 plain notes have had no gap, so they already sound joined. **Recommendation:** in 0.9 leave plain notes alone, and make a slur heard at its **end**: the last note lifts a little early, and in a two-note slur the second is also softer. The gap between plain notes then comes in 0.10 with the other performance rules.

The alternative is to add the gap now. Slurs would stand out more, but it changes the sound of every piece written so far, and nearly every approved sound file.

**Marshall, 2026-12-24:** "what would musicians, like concert pianist expect here?" **Still open:** inside a slur the notes are joined; at its end the hand lifts, so the last note is shorter and lighter ([Pianoaddict](https://pianoaddict.com/?p=100), [Piano Adventures](https://pianoadventures.com/blog/2016/02/01/level-1-articulation-and-the-wrist/)); dots under a slur are about three quarters ([Dolmetsch](https://dolmetsch.com/musictheory21.htm)). These are read from search summaries. D8 does all of this. How detached plain notes are depends on the style of the piece, and no source was found for one number.

**Answer (Marshall, 2026-12-24):** "sounds good".

## Q5 · 2026-12-24 · Gate A · the signs for staccato, tenuto and fermata

`'` and `-` have been provisional since the white paper. **Recommendation:** keep them: they look like the dot and the line on the page, and they are the marks people write most. The fermata becomes `!fermata`, because it sits on one note, like the other `!` marks (the white paper has it as a word on its own).

**Answer (Marshall, 2026-12-24):** "yes".

## Q6 · 2026-12-24 · Gate A · how much `rit`, `accel` and a fermata do

**Recommendation:** `rit` slows to two thirds of the tempo and `accel` speeds up to four thirds, unless a `tempo` right after says where to arrive. A fermata doubles its note, but adds at most 2 seconds. These numbers are my choice, not from a source; the shape of the slowing is the measured curve in the white paper. You can judge them by ear at Gate B.

**Answer (Marshall, 2026-12-24):** "good for me".

## Q7 · 2026-12-24 · Gate A · a tempo word without a number

The white paper decided that `tempo "Andante"` works and says which number it chose. **Recommendation:** the nine words in D9, each near the middle of the range usually printed on metronomes, which I wrote from memory. Please check them. Also, `tempo 112` keeps printing nothing, so no old score changes; `tempo 4=112` prints ♩ = 112.

**Answer (Marshall, 2026-12-24):** "if that align with what musicians like concert pianist expect? If so, let's do it". Checked: published tables disagree with one another, and seven of the nine numbers lie inside a range found in one of them ([Wikipedia](https://en.wikipedia.org/wiki/Tempo), [MasterClass](https://www.masterclass.com/articles/music-101-what-is-tempo-how-is-tempo-used-in-music)). The search showed no figures for Larghetto and Allegretto; they are placed between their neighbours.

## Q8 · 2026-12-24 · Gate A · the Core IR change and the protected tests and tools

Approval of D13 (marks on events; dynamics, hairpins and slurs on a staff; the tempo changes on the piece; invariants 15 to 19), and of the changes in section 6 "Changed expectations": nine approved fixtures, one test in `crates/zhiyin/tests/`, P7, `tools/oracle.py` and `tools/verify.py`. **Recommendation:** approve.

## Q9 · 2026-12-24 · Gate A · one version or two

This is the largest version so far: eight features, and the plan gives it 25 to 35 hours where 0.8 had 6 to 10. It could be split into 0.9 (marks, dynamics, hairpins, slurs: F65 to F68) and 0.10 (tempo and fermata: F69 to F71), which moves the performance rules to 0.11. **Recommendation:** keep it as one. The features are already separate steps that you can hear one at a time, and the two halves share the new checks.

**Answer (Marshall, 2026-12-24):** "Yes please": one version.

## Gate A · 2026-12-24 · Marshall

"approve", after asking in the same message for a way to write a dynamic for one hand (Q10). Q3 and Q8 are approved as recommended with it. Implementation starts with F65, which Q10 does not touch.

## Q10 · 2026-12-24 · before F66 · how to write a dynamic for one hand only

**Recommendation:** `p:rh` on the right hand's line and `p:lh` on the left hand's, and the same for hairpins, `cresc:rh { }`. It says what it does, and uses the names of the lines, `pno.rh` and `pno.lh`. It sets that hand and leaves the other as it was; the next plain dynamic, in either line, sets both again. It prints above the right hand's staff or below the left hand's. A plain `p` in both lines at the same moment keeps working as D5 says. On a part with one staff, or with the other hand's name, it is an error.

The alternative is `p:above` and `p:below`, like `^3:above` for fingers: it follows the page, where the place shows whose dynamic it is, but a reader of the text has to know that.

**Answer (Marshall, 2026-12-24):** "take your recommendation, because `rh` and `lh` are already reserved words". The recommendation is taken; `rh` and `lh` are in fact the names of the piano's staves and not reserved (`let rh = [C4 E4]` works), which does not matter here, since `:rh` stands right after a dynamic.

## Q11 · 2026-12-24 · F65 · a line at the start of a tie and a dot at its end

D3 allows both: tenuto goes on the first note of a tie and staccato on the last, `C5/2-~ C5/8'`. Invariant 15 (D13) forbids it: a tied note is one event, with never two of staccato, tenuto and portato. F65 follows the invariant, so the second mark is E0216, "this tied note already has `-` on its first note". Everything else works, for example an accent on the first note and a dot on the last (048e).

**Recommendation:** keep the error. The two marks ask for opposite things from one sound, and the text can be written without the line. Allowing it later breaks no piece.

**Answer (Marshall, 2026-12-24):** "let's keep it as an error (not allowed) and also update the contract to reflect the decision". D3, D15 and the fixture 048-E0216-tie say so now.

## Q12 · 2026-12-24 · F66 · a dynamic before a note that a tie holds

`C4/2~ p C4/2`: the contract does not say. The second C does not start there, and invariant 16 puts a dynamic where an event starts, so F66 makes it an error (E0219): "the note after `p` is held by a tie, so it does not start there", help "write `p` before the first note of the tie, or before the next note".

**Recommendation:** keep the error. A piano cannot change a note that is sounding, and if the other hand plays there, the dynamic can be written in its line.

**Answer (Marshall, 2026-12-24):** "approve": the error stays.

## Q13 · 2026-12-24 · F66 · browser test P40 and the new message for `let f`

Section 6 changes the message to "`f` is a dynamic, so it cannot name a chord". P40 in `playground/tests/grace.spec.mjs` asks for the word "dynamics" in that message, and is not among the approved changes. Until it is, `let f` keeps its old message and `042-E0118-dynamic` is unchanged, so F66 is not marked as passed.

**Recommendation:** change the word in P40 from "dynamics" to "dynamic". The test still checks the same error at the same place.

**Answer (Marshall, 2026-12-24):** "approve": P40 asks for "dynamic". The `one_hand` field in D13 is approved with it.

## Q14 · 2026-12-24 · F67 · three places where the contract does not say what a hairpin does

None blocks F67. It does this:

1. **A dynamic inside the braces,** `cresc { C5/2 mf D }`, is an error (E0219): a hairpin goes from one dynamic to the next, so write two hairpins, `cresc { C5/2 } mf cresc { D }`.
2. **A dynamic after the last `}` of a line,** `dim { C5/1 } pp` at the end of the piece, is an error (E0219), as D15 says: no note follows it. The hairpin then ends one word softer by itself. Scores do end like this, to say how soft the last notes get.
3. **Both hands with different hairpins at once:** each follows its own, and they print above the right hand's staff and below the left's. A dynamic that one hand writes inside the other's hairpin is for the writing hand alone.

**Recommendation:** keep 1 and 3. For 2, allow it: `dim { C5/4 D E F } pp` at the end of a line would fade to `pp` and print it under the end of the hairpin. It needs a change to D15 and to invariant 16.

**Answer (Marshall, 2026-12-24):** "approve, continue with F68": 1 and 3 stay, and 2 is allowed. D6, D13 (invariant 16) and D15 say so, with the fixture 050h. The `one_hand` field of a hairpin is approved with it.

## Q15 · 2026-12-24 · F69 · may the listening check follow tempo changes?

`tools/verify.py` listens to the rendered WAV at the moment each note should sound. It works out that moment from one tempo for the whole piece, so in a piece that changes its tempo it listens at the wrong moments. Section 6 of the contract approves the tempo work in `tools/oracle.py`, but does not list this change in `tools/verify.py`.

**Change:** the moments come from all the tempos printed in the score (`oracle.tempos_of`) instead of the one number in the Core IR. The loudness limits stay as they are, and a piece with one tempo is checked at the same moments as before.

**Recommendation:** yes. With it, the local `./verify --no-render` gives PASS 4671/4671, the selftest 14/14 and the 62 browser tests pass. F69 is built and waits for this answer; nothing of it is committed.

**Answer (Marshall, 2026-12-24):** "approve the listening check change, continue with F69".

## Q16 · 2026-12-25 · F72 · may the older Spotlight test allow for short notes?

The test "in every tune and example, what lights up is what the sound file plays" (`playground/tests/spotlight.spec.mjs`) plays every example of All syntax and expects a printed note's light to go out when its sound stops. D16 says the opposite for this version: "a printed note stays lit until the next one starts, even when it sounds short". Spotlight does what D16 says. The new examples for slurs and for staccato and portato are the first ones with short notes, so the test now fails on them. Section 6 does not list this test among the changed expectations.

**Change:** the test reads the sound of the example without the signs that shorten a note (`( )`, `'`, `-`, `-'`), as it already does without the ornament signs since 0.8. Every printed note is still checked, at the same moments as before in all the older examples.

**Recommendation:** yes. With it the test passes, and it still fails when Spotlight is made 0.3 of a quarter late on purpose. The rest of F72 is built: the local `./verify --no-render` gives PASS 4822/4822, the selftest 14/14, and the other 70 browser tests pass. It waits for this answer; nothing of it is committed.

**Answer (Marshall, 2026-12-25):** "approve the Spotlight test change, finish F72".

## Q17 · 2026-12-25 · evaluation E02 · how should a dynamic and `!sfz` on one note look?

`f C5/4!sfz` prints `f` and `sfz` on top of each other. Tried with Verovio 6.4.1: (a) side by side below the staff, `f sfz`, as one `<dynamics>` with both; (b) `sfz` above the staff and `f` below.

**Recommendation:** (a). A pianist finds both where dynamics always are, between the staves; in (b) a `sfz` of the left hand would have to go somewhere else. The two signs stand close, so I would look for a small space between them.

## Q18 · 2026-12-25 · evaluation E07 · may a tempo stand between the `}` of a `rit` and the barline?

`rit { C5/4 D E F } tempo 60 | G5/1` and `rit { … } a-tempo | G5/1` are errors today, and their help leads to a second error. A dynamic may stand there after a hairpin (D6); D11 does not say.

**Recommendation:** allow both, right after a `}` only, with the same meaning as after the barline.

## Q19 · 2026-12-25 · evaluation E05 · may `tools/oracle.py` work out the lift of a slur in seconds?

D8 says the lift is at most 1/8 of a second. The compiler works that out with the tempo at the end of the slur, so a tempo change or a fermata inside the lift can make it longer (0.53 seconds in the worst example). The oracle has the same shortcut, so fixing the compiler alone makes the two disagree.

**Recommendation:** yes: both measure the lift in real seconds. Pieces whose tempo is steady there do not change.

## Q20 · 2026-12-25 · evaluation E09, E10 · confirm what the contract does not say

1. A note under `!fermata` that zhiyin cuts at the barline: only the part after the barline is doubled, as when the tie is written by hand.
2. Two fermatas that end at different places under one long note: each hold keeps to the 2 seconds, so the long note can last more than 2 seconds longer.
3. The fixtures `051i`, `054f` and `054g`, and the choices listed in `EVALUATION.md`, "For Marshall at Gate B", item 5. One of them: `cresc { … } ff | p G5/1`, "grow to `ff`, then suddenly `p`", cannot be written. `cresc { … } | p G5/1` can, and grows by one word.

**Recommendation:** keep all of them, and put "grow to `ff`, then suddenly `p`" on the list for 0.10.

**Answer to Q17, Q18, Q19 and Q20 (Marshall, 2026-12-25):** "approve Q17 to Q20, make all the fixes".

**Q17, after trying it:** the engraver widens any space between the two signs until the `sfz` stands under the next note, so they are written without one: *fsfz*.
