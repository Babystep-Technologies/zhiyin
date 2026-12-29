# Questions for 0.13

**Status:** Q1 to Q10 are answered (Marshall, 2026-12-28: "approve all recommendations, write the full texts of the pieces"). No question is open.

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
