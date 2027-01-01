# Questions for 0.13

**Status:** Q1 to Q10 are answered (Marshall, 2026-12-28: "approve all recommendations, write the full texts of the pieces"). Q11, about the evaluation, is answered ("approve Q11, make all the fixes"). Q12, about one help text, is answered ("approve the help text, fix the short bar 3 message"). Q13, about *Clair de lune*, is answered ("add Clair de lune to 0.13 as it is"). Q14, about the checker, is answered ("approve the checker change and the contract addition").

## Q1 · how much goes into 0.13

The plan puts two large things here: **repeats** (signs, endings, the upbeat, *D.C.* and *D.S.*), and **building a piece from named parts**: `block verse { … }`, then `form verse verse chorus`, with `times` and `transpose`. They need each other in nothing.

- **A.** 0.13 has the repeats, the upbeat and the words. Named blocks, `form`, `times`, `transpose`, a section played three times and the bar-repeat sign `%` become 0.14, and each later version moves up by one, so 1.0 comes after 0.20.
- **B.** Everything in 0.13, about twice as long.
- **C.** Only repeat signs, endings and the upbeat now, and the rest later.

**Recommendation:** A. All the pieces we have need only the first half, and `form` deserves a contract of its own.

**Answer:** as recommended (Marshall, 2026-12-28).

## Q2 · repeat signs

**Recommendation:** as on paper, where the barline stands, and written in one line only, as a new tempo is:

```
pno.rh: |: C5/4 D E F | G/1 :| C5/1
pno.lh: C3/1 | G2/1 | C3/1
```

The other choices are the signs in every line, which is more typing and one more thing to get wrong, or braces around blocks, `repeat { block 1..8 { … } }`, which cannot say that a repeat starts inside a bar, as in *Für Elise*.

**Answer:** as recommended (Marshall, 2026-12-28).

## Q3 · first and second endings

```
melody: |: C5/1 | ending 1 { D/1 :| } ending 2 { E/1 }
```

**Recommendation:** this. It reads like `rit { }`, and the braces show how far the bracket goes. The repeat sign that closes the first ending is written, so the text has every sign the page has.

**Answer:** as recommended (Marshall, 2026-12-28).

## Q4 · the upbeat

**a. Spelling.** **Recommendation:** a block of its own, with no number, so that bar 1 is the first full bar, as editions count:

```
time 3/8
block upbeat {
  melody: E5/16 D#
}
block 1..2 {
  melody: E5/16 D# E B4 D=5 C | A4/4.
}
```

The other choice is a line at the top, `upbeat 1/8`, with the notes in block 1; then block 1 has a bar that no number counts.

**b. Bars that a repeat cuts.** When a section begins with an upbeat, the bar before the repeat sign is short, or the sign stands inside a bar. **Recommendation:** allow both, and check what is heard: at every join the two parts must fill a bar.

**Answer:** as recommended (Marshall, 2026-12-28).

## Q5 · *D.C.*, *D.S.*, *Fine* and coda

**Recommendation:** words of their own, because they belong to a place and not to a note, as `ped` and `clef` do; `!` is for what touches a note.

```
melody: C5/1 | D fine | E | F dc-al-fine
```

*Da capo* always jumps at the end of its bar, and after it repeated sections are played once, with their last ending, as players do.

**Answer:** as recommended (Marshall, 2026-12-28).

## Q6 · how loud and how fast after going back

A section starts `p`, ends `f`, and goes back to a place that has no dynamic of its own.

- **A.** It is `p` again: the player reads what holds at that place on the page. The same for the tempo: after a *rit.* at the end of the section, the second time starts in tempo.
- **B.** It stays `f`, and slow, until something else is written.

**Recommendation:** A, which is what a pianist would do. The plan's draft had B.

**Answer:** as recommended (Marshall, 2026-12-28).

## Q7 · words

**a. Expression.** **Recommendation:** `"dolce" C5/4`, in quotes before the note. It prints and does not change the sound.

**b. *Poco rit.* and others.** **Recommendation:** `rit "poco rit." { … }`. `poco` slows half as much as a plain `rit` (to 5/6 of the tempo, not 2/3), `molto` half as much again (to 1/2).

**c. *Più mosso*, *Meno mosso*, *Tempo I*.** **Recommendation:** `tempo "Più mosso"` inside a piece is a fifth faster than the music before it, *Meno mosso* a fifth slower, and *Tempo I* the first tempo again. The hint says the number, and you can write your own: `tempo 4=120 "Più mosso"`. The fifth is my choice; no rule gives it, and your ear decides at Gate B.

**Answer:** as recommended (Marshall, 2026-12-28).

## Q8 · the wavy line of a trill

**Recommendation:** the line appears by itself where the trilled note is tied, and nowhere else. The other choice is on every trill of a half note or longer, as some editions have it.

**Answer:** as recommended (Marshall, 2026-12-28).

## Q9 · marcato and staccatissimo

The Nocturne has both in a few places, and they have no version yet. **Recommendation:** take them now, as `!marcato` and `!staccatissimo`, so the Nocturne loses two of its listed differences. A slur inside another slur stays out.

**Answer:** as recommended (Marshall, 2026-12-28).

## Q10 · the pieces

**Recommendation:** give *Für Elise*, the Nocturne and the Mozart what 0.11 and 0.12 left out, make the *Maple Leaf Rag* a tested piece with its repeats, and add one short piece that has *D.C. al Fine*: Tárrega's *Lágrima*, for guitar. As far as I remember its form is two repeated sections and *D.C. al Fine*; I check that on a print before the text is written, and propose another piece if it is not so.

With its repeats the Mozart is twice as long: 146 bars. The player can start from any bar, so I propose no switch that skips repeats.

**Answer:** as recommended (Marshall, 2026-12-28). The print confirms the form of *Lágrima*: two repeated sections of eight bars, *Fin* at the end of the first, *D.C. hasta Fin* at the end of the second.

## Q11 · 2026-12-31 · What to do about the evaluation

`EVALUATION.md` has no blocker, 4 major findings, 4 minor and 3 notes. E02, E04, E05, E06 and E09 were reproduced a second time, and the lines named as the cause of E03 were read and are as described. No wrong note was found.

**Plain bugs, to fix as the report says, each with a test:** E02 (a last ending that is short by the upbeat of its own section is refused), E03 (quoted words later on a line break the marks of tied notes), E05 (a second, untrue E0413), E06 (`tempo 60 8va {` is refused; older).

**Decisions:**

1. **E01, `written-out.zy` can be changed without approval.** Recommendation: protect `written-out.zy` and `input.ir.json` in every fixture, and `.githooks/*`, and add a self-test that every file of a fixture is protected. That changes `tools/protect.py` and `tools/verify.py`.
2. **E04, a dynamic and a `!sfz` of the lower voice on the first beat of a bar.** The fault is older than 0.13. Recommendation: fix it now. In a trial, Verovio drew the bar rightly once that direction did not name voice 2 before the upper voice's first note. No score we have changes.
3. **E07, `tempo 60 "dolce"`.** Recommendation: still an error, because a text right behind a tempo is the tempo's own word (`tempo 4=60 "Adagio"`). R50 names this exception, and the help shows both ways.
4. **E07 to E10, the messages.** Recommendation:

| Input | Code | New message | Help |
| --- | --- | --- | --- |
| `tempo 60 "dolce" D5` | E0221 | as now | for the tempo's word, `tempo 4=60 "dolce"`; for words to the player, write them first: `"dolce" tempo 60` |
| `“dolce” C5/1` | E0105 | these are curly quotes | write straight ones: `"dolce"` |
| `tempo "Piu mosso D` | E0221 | this `"` is not closed on its line | such as `tempo "Più mosso"` |
| `melody: :\|: C5/1` in the first bar of the piece | E0408 | as now | write `\|:` here |
| `C5/1 :\| :\| D` | E0403 | this `:\|` is written twice | take one out |
| `rit poco { D }` | E0220, alone | `poco` goes in the words that `rit` prints | such as `rit "poco rit." { C5/4 D E F }` |
| a short bar with `dc`, then a full bar | E0413 | bar 2 is a quarter note short, and the bar after the *D.C.* is a full one | start bar 3 with a pickup of a quarter note, or end the piece with `fine` and `dc-al-fine` |
| `time 3/4`, `G4/4 \| C5/2. \| E/2`: the first bar and the last fill one together | E0401, alone | bar 1 of melody lasts 1/4; 3/4 needs 1/2 more (as now) | if it is an upbeat, write it as `block upbeat { … }`, or else add a half note of silence, such as `r/2` |
| *Più mosso* at `tempo 900`, *Meno mosso* at `tempo 4` | H0203 | … so it plays at 999 quarter notes a minute, the fastest there is (4: the slowest there is) | as now |

5. **E11, what the tests do not see.** Recommendation: the oracle also checks that words are in italics and that a marcato points up, with a self-test case for each, 32 in all; a browser test that in every piece of "Try this music" each tied note has its own word, and that the bar of E04 has two voices on the page. The text of E0410 in `spec/errors.md` also names the jumps. That changes `tools/oracle.py` and `tools/verify.py`.

**Answer:** approved, all of it (Marshall, 2026-12-31: "approve Q11, make all the fixes").

## Q12 · 2026-12-31 · Half of one help text of Q11 does not work

For a short bar with `dc` and a full bar behind it, the table of Q11 has this help: "start bar 3 with a pickup of a quarter note, or end the piece with `fine` and `dc-al-fine`". The first half leads to a new error: only a bar beside a repeat sign may be short, so bar 3 as a pickup is E0401. That was my mistake in the table.

**Recommendation:** give only the half that works: "end the piece there, with `fine` and `dc-al-fine`" (after a *D.S.*, `ds-al-fine`). It is built this way, because the other help would send the writer into an error. The message itself is as approved.

**Answer:** as recommended (Marshall, 2027-01-01: "approve the help text, fix the short bar 3 message"). Q13, about *Clair de lune*, is answered ("add Clair de lune to 0.13 as it is"). Q14, about the checker, is answered ("approve the checker change and the contract addition"). The second half is about a mistake found while answering: where the bar after the *D.C.* is short too, as the last bar of a piece with an upbeat may be, the message still called it "a full one". It now says only "bar 2 is a quarter note short", with the same help.

## Q13 · 2027-01-01 · *Clair de lune* as a test piece

Marshall, at Gate B: "All sounds right, to test the dynamic, can you also add "claire de lune" as one of the test pieces?" It is not in the contract, so a complete text is ready to hear first: now the fixture `094a`, all 72 bars, without errors or hints.

**Followed:** E. Fromont, Paris, 1905, plate E. 1404 F., the scan of the Harold B. Lee Library at the Internet Archive. **Checked:** every note against the Mutopia encoding (public domain). It differs in two bars, and the print is right in both: bar 18 has a C5 in the fourth chord, and the bass of bar 22 is C, not A flat.

**Where the score differs from the print:**

- **Rolled chords** (bars 25, 26, 55, 57 and 72) are plain, because zhiyin has no sign for them yet. This is the one thing the piece needs that the language lacks.
- **Ours:** the tempo numbers, the pedal (the print has none), the hairpins that carry out *peu à peu cresc.*, *dim. molto*, *cresc.*, *più cresc.*, *dim.* and *morendo*, the *ppp* of the last chord, `style romantic` and `final-rit on`.
- Arpeggios that go from one staff to the other stay on the left hand's. Where the print has three voices on a staff (bars 14, 17, 19, 21, 23, 61 and 62), two are written as chords, or a bass note is shorter and the pedal holds it. Some slurs start one note later, after a tie. *m.d.* is left out.

**Options:**

- **A.** Add it to 0.13 as it is, as fixture 094a with its expected files and in "Try this music". The rolled chords come in a later version, and the piece gets them then.
- **B.** Add a sign for rolled chords, `!arp`, to 0.13 first, and then the piece. That is one more feature, with an evaluation of its own.
- **C.** Keep the piece for 0.14, together with `!arp`.

**Recommendation:** A. It tests the dynamics now, and 0.13 stays at Gate B.

**Answer:** A (Marshall, 2027-01-01: "add Clair de lune to 0.13 as it is").

## Q14 · 2027-01-01 · Two gaps in the checker

*Clair de lune* has two combinations that no earlier piece had, and `tools/oracle.py` reads both wrongly. The sound is right in both.

- **Bars 51 to 55:** both voices of the left hand strike one key, the lower voice holds it, and the upper one goes on and then rests. The checker gave the whole long note to the upper voice and said that it sounds inside that voice's rest. It now belongs to the voice that holds it longer.
- **Bar 28:** both hands strike one A flat. It sounds once (Q17 of 0.12), but the check of the loudness expected it twice in the MIDI file. It now expects it once, as loud as the louder hand's.

**Recommendation:** approve both. No other check changes.

**Answer:** approved (Marshall, 2027-01-01: "approve the checker change and the contract addition").
