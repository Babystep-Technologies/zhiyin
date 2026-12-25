# Questions for Marshall, version 0.9

Each question has a recommendation, and the draft contract assumes it.

## Q1 · 2026-12-24 · Gate A · does a dynamic belong to one hand or to both?

The white paper leaves this open. **Recommendation:** to both hands, because one *p* printed between the two piano staves governs both. So `pno.rh: p C5/1` also softens the left hand. To make the hands differ, write a dynamic in both lines at the same moment: `f` in the right hand and `p` in the left. A later dynamic in only one line sets both hands again. Other parts never affect each other: the violin's `p` leaves the cello alone.

The alternative is one dynamic per hand, which is easier to explain, but then a pianist must write every `p` twice, and forgetting one leaves a loud left hand under a soft melody.

## Q2 · 2026-12-24 · Gate A · where `rit` and a new tempo are written

The white paper has `rit 6..7 to 4=90`, a line of its own that names bars. **Recommendation:** write them in the bar, like `cresc { }`: `rit { E5/4 D C5 B4 } | a-tempo C5/1`. A *rit.* often starts in the middle of a bar, which bar numbers cannot say; the words stand where they are printed; and adding a bar earlier does not break them. The tempo is for everyone, so it is written on one staff only. This changes the white paper's decided form, so it needs your word.

## Q3 · 2026-12-24 · Gate A · how loud each word is

MIDI loudness runs from 1 to 127, and everything has played at 80 so far. **Recommendation:** 80 stays `mf`, and the eight words are 30, 40, 52, 66, 80, 96, 112, 127. I measured our piano sound: with the usual numbers (16, 33, 49 …) `ppp` is 28 decibels below `mf` and nearly silent, and with these it is 16 below, with steps of about 4 to 5 decibels among the soft words and 2 to 3 among the loud ones. An accent adds 16 and `!sfz` 32. You can judge them by ear at Gate B; changing a number then is easy.

## Q4 · 2026-12-24 · Gate A · what a slur sounds like next to plain notes

The white paper says a plain note has a small gap after it and a slurred one does not. But since 0.1 plain notes have had no gap, so they already sound joined. **Recommendation:** in 0.9 leave plain notes alone, and make a slur heard at its **end**: the last note lifts a little early, and in a two-note slur the second is also softer. The gap between plain notes then comes in 0.10 with the other performance rules.

The alternative is to add the gap now. Slurs would stand out more, but it changes the sound of every piece written so far, and nearly every approved sound file.

## Q5 · 2026-12-24 · Gate A · the signs for staccato, tenuto and fermata

`'` and `-` have been provisional since the white paper. **Recommendation:** keep them: they look like the dot and the line on the page, and they are the marks people write most. The fermata becomes `!fermata`, because it sits on one note, like the other `!` marks (the white paper has it as a word on its own).

## Q6 · 2026-12-24 · Gate A · how much `rit`, `accel` and a fermata do

**Recommendation:** `rit` slows to two thirds of the tempo and `accel` speeds up to four thirds, unless a `tempo` right after says where to arrive. A fermata doubles its note, but adds at most 2 seconds. These numbers are my choice, not from a source; the shape of the slowing is the measured curve in the white paper. You can judge them by ear at Gate B.

## Q7 · 2026-12-24 · Gate A · a tempo word without a number

The white paper decided that `tempo "Andante"` works and says which number it chose. **Recommendation:** the nine words in D9, each near the middle of the range usually printed on metronomes, which I wrote from memory. Please check them. Also, `tempo 112` keeps printing nothing, so no old score changes; `tempo 4=112` prints ♩ = 112.

## Q8 · 2026-12-24 · Gate A · the Core IR change and the protected tests and tools

Approval of D13 (marks on events; dynamics, hairpins and slurs on a staff; the tempo changes on the piece; invariants 15 to 19), and of the changes in section 6 "Changed expectations": nine approved fixtures, one test in `crates/zhiyin/tests/`, P7, `tools/oracle.py` and `tools/verify.py`. **Recommendation:** approve.

## Q9 · 2026-12-24 · Gate A · one version or two

This is the largest version so far: eight features, and the plan gives it 25 to 35 hours where 0.8 had 6 to 10. It could be split into 0.9 (marks, dynamics, hairpins, slurs: F65 to F68) and 0.10 (tempo and fermata: F69 to F71), which moves the performance rules to 0.11. **Recommendation:** keep it as one. The features are already separate steps that you can hear one at a time, and the two halves share the new checks.
