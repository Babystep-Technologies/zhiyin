# Questions for 0.14

**Status:** Q1 to Q10 are answered (Marshall, 2027-01-01). Already decided by Marshall (2027-01-01): the mark is `!arpeggio`, the full name, and it is part of 0.14.

## Q1 · how much goes into 0.14

The plan puts three things here: rolled chords, named blocks with `form`, and `zy learn`, the lessons in the terminal (six features of its own). They need each other in nothing. Together they are 16 features; 0.13 had 13.

- **A.** Rolled chords and named blocks now. `zy learn` becomes 0.15, and each later version moves up by one, so 1.0 comes after 0.21.
- **B.** Everything in 0.14.
- **C.** Rolled chords and `zy learn` now, and named blocks in 0.15.

**Recommendation:** A. The plan already says that `zy learn` moves to a version of its own if 0.14 grows too large, and rolled chords have been added since.

**Answer:** as recommended (Marshall, 2027-01-01: "all other questions/recommendations look good").

## Q2 · when a rolled chord starts

- **A. On the beat:** the lowest note is on the beat, and the others follow.
- **B. Before the beat:** the highest note, usually the melody, is on the beat, and the others come before it.

Pianists do both, and teachers disagree. With a pedal that changes on the beat, as in *Clair de lune*, B has the low notes sound a moment in the old harmony.

**Recommendation:** A, and B with `ornaments modern`, because that line already moves the short grace notes before the beat. So both are there, and no new word is needed. Listen to the two samples of bars 23 to 28 first.

**How fast:** 1/16 of a second from note to note, as the short grace notes have. A chord of five notes then takes a quarter of a second.

**Answer:** as recommended (Marshall, 2027-01-01: "all other questions/recommendations look good").

## Q3 · named blocks

```
block verse {
  melody: C5/4 D E F | G/1
}
block chorus {
  melody: G5/4 F E D | C/1
}
form verse verse chorus verse chorus
```

**Recommendation:** this. With a `form`, every block has a name; bar numbers and names are not mixed in one piece. The other choice is a separate word, `section`, around numbered blocks, which is one more level for the same thing.

**Answer:** as recommended (Marshall, 2027-01-01: "all other questions/recommendations look good").

## Q4 · names on the page

Lead sheets and songbooks print *Verse* and *Chorus* in a box. A minuet or a nocturne prints nothing.

The first proposal was quotes alone, `block chorus "Chorus"`. Marshall, 2027-01-01: "make the print option more obvious, not just putting in quotes".

**New recommendation:** a word that says what happens:

```
block chorus print "Chorus" {
```

Without `print`, the name is only for the text and the `form` line.

**Answer:** the new recommendation (Marshall, 2027-01-01: "print "Chorus" sounds good").

## Q5 · a section played three times

```
form verse times 2 chorus times 3
melody: |: C5/1 :| times 3
```

**Recommendation:** the word `times` in both places, and the number is how often the music is played in all. `verse times 2` prints repeat signs, and `verse verse` prints the bars twice, so you choose how the page looks. The plan's draft had `:|x3` for the second.

**Answer:** as recommended (Marshall, 2027-01-01: "all other questions/recommendations look good").

## Q6 · the last chorus a step higher

**a. Spelling.** The first proposal was the short forms of theory books, `up M2`, `down m3`. Marshall, 2027-01-01: "what does that mean? and is it well understood among the musicians?" They are usual in theory classes, and unknown to many who play by ear or from chord sheets. `M2` and `m2` also differ only in a capital letter and are two different notes.

**New recommendation:** the words musicians say:

```
form verse chorus (chorus transpose up whole-step)
form verse chorus (chorus transpose down minor third)
```

`half-step` and `whole-step` for the two most common, and the full names for all: `minor second`, `major second`, `minor third`, `major third`, `perfect fourth`, `perfect fifth`, `minor sixth`, `major sixth`, `minor seventh`, `major seventh`, `octave`, and the rare `augmented fourth` and `diminished fifth`.

The other choices are semitones (`+2`), which cannot say how the notes are spelled, or the new key (`to D major`), which leaves open whether it goes up or down.

**b. Awkward keys.** A half step up from D flat major is, by the rule, E double flat major. **Recommendation:** zhiyin writes D major, as any arranger would, whenever a key would need more than six sharps or flats.

**Answer:** a and b as recommended (Marshall, 2027-01-01: "yes use explicit half-step/whole-step/perfect-fifth etc."). The names of two words have a hyphen, as Marshall wrote them: `minor-third`, `perfect-fifth`.

## Q7 · the bar-repeat sign `%`

The sign for "the same bar again". Verovio draws it in a bar so narrow that it touches both barlines, and adds a count over it.

- **A.** Leave it for a later version, with drums and rhythm charts, where it is used most.
- **B.** Allow `%` in the text, and print the bar in full.
- **C.** Build it as it is drawn now.

**Recommendation:** A. Piano and guitar editions mostly print the bar again, and B would make the page say something else than the text.

**Answer:** A (Marshall, 2027-01-01), who asked which version. It is 0.17, the version with the drum staff, loops and grooves, where the bar-repeat sign is used most.

## Q8 · a complete piece

- **A. Satie, *Gymnopédie No. 1*** (1888), for piano. Its two halves are nearly the same and end differently, so most of it can be written once. It is also the first piece of the benchmark. It does not use `transpose`.
- **B. A song with verse and chorus** in our own piano arrangement, with the last chorus a step higher. It uses everything, but there is no edition to compare it with.
- **C. Both.**

**Recommendation:** A. `transpose` has fixtures and a short example in the playground. What I say about the form of the piece is from memory, and is checked against a print before the text is written.

**Answer:** as recommended (Marshall, 2027-01-01: "all other questions/recommendations look good").

## Q9 · the playground

A note that is typed once can now stand on the page three times.

**Recommendation:** while the music plays, Spotlight marks the one that sounds and its place in the text. When you select text, Highlight marks every place it is printed. When you select a note on the page, its text is marked, and the other places are not. Play from a note on the page starts at that note; Play from the text starts at its first place.

**Answer:** as recommended (Marshall, 2027-01-01: "all other questions/recommendations look good").

## Q10 · a slur that ends on a tie into the next block

Found while writing the Satie. In bars 26 to 31 a long slur ends on a D that is tied over the barline, and the bar after the barline belongs to the next block. A slur ends on the last note of a tie (0.9), and by rule 6 of D3 it may not leave its block, so neither place would be allowed.

**Recommendation:** at the end of a named block, `D5/2.~)` closes the slur, and it is drawn to where the tie ends, as if typed out. Nothing else about slurs changes. It gets a fixture, `096h`, with F125.

The other choice is to begin the next block nine bars earlier, and to type those nine bars twice.

**Answer:** as recommended (Marshall, 2027-01-01: "approve Q10 and the 0.14 contract, start with rolled chords").

## Q11. Spotlight on a rolled chord (F122): answered

The browser test "what lights up is what the sound file plays" fails for *Clair de lune*. The notes of a rolled chord enter one after another in the sound, and Spotlight lights the chord as a whole, from the moment it begins. The contract does not say which is right.

**Recommendation:** the whole chord lights up at once, as the one chord that is printed. A trill already works this way: its one printed note stays lit. Then the test leaves out `!arpeggio` when it reads the sound, as it does for `!tr`, `!mordent`, `!prall` and `!turn`: one word in `playground/tests/spotlight.spec.mjs`. Every note of the chords is still checked. Tried on a copy outside the repository: the test for *Clair de lune* passes.

The other way: each note lights up when it enters. The notes are 1/16 of a second apart, so this is hardly visible, and Spotlight would have to change.

**Answer:** as recommended (Marshall, 2027-01-01: "approve Q11, finish F122").

## Q12. What `verse times 2` starts from the second time (F126): answered

The contract says two things that do not always agree. D6 says that `verse times 2` and `verse verse` sound the same. But `times 2` prints repeat signs, and since 0.13 (D6, Q6) a repeat starts again with the dynamic and the tempo that the place had the first time, as a player reads it off the page.

```
block verse { melody: C5/4 D E F | f G5/1 }
form verse times 2      // the second time starts mf again
form verse verse        // the second time goes on f
```

The two differ only when a block changes its loudness or its tempo and does not say at its start what it begins with. With `mf` before the C they sound the same. 200 random forms, in which every block says its dynamic and its tempo, sound exactly as typed out.

**Recommendation:** `times` is a repeat like any other: the printed page is the same as with `|: … :|`, so it sounds the same too. This is how it is built.

The other way: the second time goes on `f`. Then two pages that look the same would sound different, or the score would have to print the verse twice.

**Answer:** as recommended (Marshall, 2027-01-01: "approve all recommendations, make both page fixes, finish F126").
