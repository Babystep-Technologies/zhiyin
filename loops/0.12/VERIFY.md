# Verify version 0.12 (Gate B)

For Marshall. Work through this top to bottom, about 45 minutes. Tick the boxes. **Any box left unticked means 0.12 is not done.** When everything is ticked, tell Claude in your own words that you approve 0.12; only then is the version set to 0.12.0 (which also moves the share links to `/v0.12/`).

What 0.12 is: **four complete pieces, and all that they need**: triplets and runs, two voices on a staff, pedal, free bars, small notes, `8va`, clefs, trill endings, ornaments with signs of their own, and a performance in a Romantic style. Use your local playground, http://localhost:4174. The heading says 0.12.

## 1. The checks

- [ ] The newest **verify** run on GitHub is green

## 2. Triplets and runs

```
tempo 80
melody: triplet { C5/8 D E } F/4 tuplet 5:4 { G/16 A B C6 D } E/4 | run 1/2 { C6 B5 A G F E D } C/2
```

- [ ] A 3, a 5 and a 7; the notes inside each group are even, and the next note is on the beat

## 3. Two voices on a staff

```
tempo 80
melody.1: G5/2 F | E/4 F G/2 | C5/1
melody.2: _/4 C5 D B4 | C5/2 B4 | C5/1
```

- [ ] Stems up for the upper voice, down for the lower; nothing is printed on the lower voice's first beat
- [ ] In bar 3 both voices have the same C, and it sounds once

## 4. Pedal

```
tempo 72
part pno piano
pno.rh: E5/2 G | A/2 G | E/1
pno.lh: ped C3/8 G C4 E ped G2 D3 G B | ped F2 C3 F A ped G2 D3 G B | ped C3/1 *
```

- [ ] The notes ring together, and each new *Ped.* clears the old harmony

## 5. `8va`, `8vb` and clefs

```
tempo 72
part pno piano
pno.rh: C6/4 8va { D7 E F } | 8va { G7/2 E } | C6/1
pno.lh: C3/4 clef treble E5 D clef bass C3 | 8vb { C2/2 G1 } | C3/1
```

- [ ] One dashed line above, over the barline; one below in bar 2; a treble clef for two notes in the left hand
- [ ] The sound is as the text says, an octave higher or lower than it is printed

## 6. Trill endings and ornaments with signs

```
tempo 60
melody: F5/2!tr trill-end { E5 F } G/2 | D5/2!tr[Eb] C/2!turn[Db B=] | E/2!mordent[D#] C/2
```

- [ ] Bar 1: two small notes lead out of the trill
- [ ] Bar 2: a flat over the trill; a flat over the turn and a natural under it. Bar 3: a sharp under the mordent

## 7. A cadenza, with `style romantic`

```
style romantic
tempo 60
part pno piano
block 1 {
  pno.rh: p C5/8 D E F G A B C6
  pno.lh: p C3/8 G C4 G3 C3 G C4 G3
}
block 2 free {
  pno.rh: f [E5 C6]/2 small { cresc { E6/16 F D# E G F D# E } dim { F6 E D C B5 A G F } }
  pno.lh: f [C3 G3 E4]/2
}
block 3 {
  pno.rh: p E5/1
  pno.lh: p [C3 G3]/1
}
```

- [ ] Bar 1 grows into the `f`; the small notes hurry and then relax
- [ ] Without the first line it sounds plainer, and the score is the same

## 8. The four pieces

All in "Try this music". Compare each with its edition; the differences we know of are in section 6 of the contract, "Where the scores will differ from the prints". Listen to each to the end.

- [ ] Beethoven, *Für Elise*: the score is right, the performance is musical
- [ ] Chopin, Nocturne in E flat: the score is right, the performance is musical, above all the way into bars 9, 17 and 25, and the cadenza in bar 33
- [ ] Bach, Prelude for cello: the score is right, the performance is musical
- [ ] *La Cucaracha* for guitar: the score is right, the performance is musical

## 9. The playground

- [ ] All syntax has a section 0.12 with eleven examples, and Try opens each
- [ ] While the Nocturne plays, Spotlight, the line and Follow keep up, also in the cadenza

This is what the evaluation found broken. Play it, and click a few notes:

```
tempo 60
time 5/8
part pno piano
pno.rh: run 5/8 { A5 G5 B5 } | D5/4!tr trill-end { C5 D } E5/4.
pno.lh: C3/8 D E F G | triplet { E4/8 G4 C5 } G4/4.
```

- [ ] Each note lights with its own word, in both hands

## 10. The error messages

- [ ] `spec/errors.md` reads well: new are E0118 and E0119 for `style`, E0222 to E0229, E0328 to E0333, E0405 to E0407 and H0101

## Good to know

- The line passes over the small notes that end a trill, as over grace notes. Spotlight lights them.
- `zy render` draws a run such as `run 5/8 { A5 G5 B5 }` a little out of line with the other hand. The score file is right, and so is the playground.
- Repeats and the upbeat come in 0.13.
