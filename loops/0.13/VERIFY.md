# Verify version 0.13 (Gate B)

For Marshall. Work through this top to bottom and tick the boxes. **Any box left unticked means 0.13 is not done.** When everything is ticked, tell Claude in your own words that you approve 0.13; only then is the version set to 0.13.0 (which also moves the share links to `/v0.13/`).

What 0.13 is: **a piece is written as its edition prints it**: repeats, endings, the upbeat, *D.C.* and *D.S.*, words and tempo words. Use your local playground, http://localhost:4174. The heading says 0.13.

## 1. The checks

- [ ] The newest **verify** run on GitHub is green

## 2. Upbeat, repeat, two endings

```
tempo 100
time 3/4
part pno piano

block upbeat {
  pno.rh: |: p G4/4
  pno.lh: p r/4
}
block 1..4 {
  pno.rh: C5/4 E G | F/4 D B4 | ending 1 { D5/4 B4 :| } ending 2 { f C5/2. }
  pno.lh: C3/2. | G2/2. | ending 1 { G2/2 :| } ending 2 { f C3/2. }
}
```

- [ ] Brackets 1 and 2 stand over the last two bars
- [ ] The G upbeat comes back without a gap, and only the second ending is loud

## 3. Two repeated sections, the sign inside a bar

```
tempo 100
time 3/4

block upbeat {
  melody: G4/4
}
block 1..4 {
  melody: C5/4 D E | G/2 :|: E/4 | F/4 E D | C/2 :|
}
```

- [ ] A double repeat sign stands inside bar 2
- [ ] Each section plays twice, and the beat never stumbles

## 4. *D.C. al Fine*

```
tempo 120
time 3/4
melody: C5/4 E G | C6/2. fine | A5/4 F A | G/2. dc-al-fine
```

- [ ] *Fine* stands at the end of bar 2, *D.C. al Fine* at the end of bar 4
- [ ] It ends on the high C

## 5. Segno and coda

```
tempo 120
melody: C5/4 D E F | segno G/2 E | F/4 D B4 G to-coda | C5/1 ds-al-coda | coda E5/2 D | C5/1
```

- [ ] The segno stands at bar 2, the coda sign at bar 5, with *To Coda* and *D.S. al Coda* at their barlines
- [ ] It plays bars 1 2 3 4, then 2 3, then 5 6

## 6. Words and tempo words

```
tempo 4=72 "Andante"
melody: p "dolce" E5/4 G C6 G5 | "sempre" pp A/4 G F E | rit "poco rit." { D/4 E F D } | tempo 4=100 "Più mosso" C5/4 E G C6 | tempo "Tempo I" C5/1
```

- [ ] *p dolce* and *sempre pp* print in the order written
- [ ] Bar 3 slows a little, bar 4 is faster, and the first tempo returns

## 7. Long trill, marcato, staccatissimo

```
tempo 80
melody: D5/1!tr~ | D/2 C | C5/4!accent E!accent G!accent C6!accent | C5/4!marcato E!marcato G!marcato C6!marcato | C5/4' E' G' C6' | C5/4!staccatissimo E!staccatissimo G!staccatissimo C6!staccatissimo
```

- [ ] A wavy line goes to the end of the tied D; pointed hats in bar 4, small wedges in bar 6
- [ ] Bar 4 is stronger and shorter than bar 3, and bar 6 is shorter than bar 5

## 8. The six pieces

All in "Try this music". Compare each with its edition; the differences we know of are in section 6 of the contract, "Where the scores will differ from the prints". Listen to each to the end.

- [ ] Beethoven, *Für Elise*: the upbeat, and both pairs of endings
- [ ] Chopin, Nocturne in E flat: the words, the wavy lines, and the gentler *poco rit.*
- [ ] Mozart, K. 545: both halves repeat
- [ ] Joplin, *Maple Leaf Rag*: the repeats and endings
- [ ] Tárrega, *Lágrima*: *D.C. al Fine*, ending at bar 8
- [ ] Debussy, *Clair de lune*: from *pp* to the one *f* in bar 41 and back to *ppp*; the rolled chords are still plain

## 9. The playground

- [ ] During a repeat the player shows the pass ("2nd time"), and the line jumps back to the right bar
- [ ] All syntax has a section 0.13 with nine examples, and Try opens each

## 10. The error messages

- [ ] `spec/errors.md` reads well: new are E0230 and E0408 to E0414; E0105, E0401 and E0403 have new texts

## Good to know

- A tie into both endings is drawn only into the first. It sounds in both.
- The wavy line of a trill tied into two endings is drawn only into the first.
- *Poco più mosso* without a number is a full fifth faster, as *Più mosso* is.
- Named blocks and a section played three times come in 0.14.
