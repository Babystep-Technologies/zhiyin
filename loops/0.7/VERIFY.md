# Verify version 0.7 (Gate B)

For Marshall. Work through this top to bottom, about 25 minutes. Tick the boxes. **Any box left unticked means 0.7 is not done.** When everything is ticked, tell Claude in your own words that you approve 0.7; only then is the version set to 0.7.0 (which also changes the playground heading to 0.7 and its share links to `/v0.7/`).

What 0.7 is: **grace notes.** `acciaccatura { D4 }` is a short one, slashed, as quick as possible; up to 8 in a group. `appoggiatura { D5 }` is a long one, without a slash. `ornaments modern` plays the short ones just before the beat instead of on it.

## 1. The checks

GitHub runs the full `./verify` on every push; see the newest **verify** run on `main`. To run it yourself, stop your own playground server first, because the browser tests need port 4173.

- [ ] The newest verify run on GitHub is green, with the selftest at 11/11

## 2. See and hear

Use your local playground, http://127.0.0.1:4173 (reload the page first). The public one is still on 0.6. The heading says 0.6 until the version is set.

**2a. Short grace notes on the beat.** Single notes are slashed; the group of three is beamed with no slash. Each small note lands together with the left hand.

```
tempo 80
part pno piano
block 1..2 {
  pno.rh: E5/4 acciaccatura { F5 } E5/4 D5 acciaccatura { E5 } D5/4 | C5/4 acciaccatura { A5 G5 F5 } E5/4 C5/2
  pno.lh: C3/4 G3 B2 G3 | C3/4 G3 C3/2
}
```

**2b. Before the beat.** The same score; now the main note lands with the left hand.

```
ornaments modern
tempo 80
part pno piano
block 1..2 {
  pno.rh: E5/4 acciaccatura { F5 } E5/4 D5 acciaccatura { E5 } D5/4 | C5/4 acciaccatura { A5 G5 F5 } E5/4 C5/2
  pno.lh: C3/4 G3 B2 G3 | C3/4 G3 C3/2
}
```

**2c. Long grace notes.** No slash. In bar 1 the D takes half of the C; in bar 2 the F takes two thirds of the dotted E.

```
tempo 80
melody: C5/2 appoggiatura { D5 } C5/2 | E5/4 appoggiatura { F5 } E5/2.
```

**2d. Mozart, "Hunt" quartet K. 458, first violin, bar 3.** A small sixteenth F, no slash, before a dotted eighth E-flat; the F lasts a sixteenth.

```
time 6/8
part vn violin
key Bb major {
  block 1 {
    vn: appoggiatura { F5/16 } E5/8. D/16 C/8 G4 B A
  }
}
```

**2e. Chords, a sharp, both hands.** The sharp sits on the small F; the whole chord comes in together after the B.

```
tempo 72
part pno piano
block 1..2 {
  pno.rh: acciaccatura { B4 } [C5 E5 G5]/2 acciaccatura { F#5 } G5/2 | appoggiatura { D5 } C5/1
  pno.lh: C3/2 E3 | acciaccatura { B2 } C3/1
}
```

**2f. The longest group, and mixed lengths.** Eight small notes run up to the D; in bar 2 the first small note has a short second beam.

```
tempo 80
melody: acciaccatura { C4 D E F G A B C5 } D5/1 | acciaccatura { D4/16 E4/8 } A4/1
```

- [ ] The scores look right
- [ ] The sound is what a musician would expect

## 3. The mistakes

Paste one at a time. Is each message clear?

| Paste | Expect |
| --- | --- |
| `melody: acciaccatura D4 C4/1` | **E0212** needs its notes in braces |
| `melody: Acciaccatura { D4 } C4/1` | **E0212** did you mean `acciaccatura`? |
| `melody: acciaccatura { C4 D E F G A B C5 D } E5/1` | **E0215** at most 8 notes |
| `melody: acciaccatura { D4 } r/1` | **E0320** a grace needs a note after it |
| `melody: acciaccatura { D4 } p r/1` | two mistakes, two messages: **E0208** and **E0320** |
| `ornaments modern` ⏎ `ornaments baroque` ⏎ `melody: C4/1` | **E0203** already set |
| `let f = [C4 E4]` ⏎ `melody: C4/1` | **E0118** kept for dynamics |
| `melody: p C4/1` | **E0208** dynamics arrive in 0.9 |
| `melody: [C4 maj7 bass E^1]/1` | **E0208** fingering arrives in 0.8 |

Then press **All syntax** and try the three 0.7 examples.

- [ ] The messages and the three examples are clear

## 4. What the evaluator found

`loops/0.7/EVALUATION.md` has two evaluations. The first found 2 major and 6 minor problems, the second 4 minor ones. All are fixed; you decided E03, E07, E10 and F1 (`QUESTIONS.md` Q10 to Q13). The fixes made after the second evaluation (F1 to F4) have tests but were not evaluated a third time.

Left as they are:
- **E09:** the independent checker does not read beams; only the snapshots hold them.
- **E11:** the lowercase "zhiyin" and the change to browser test P1 are recorded only in commit messages as approved by you in chat.

- [ ] I accept E09, and I did approve both changes in E11

## 5. Approval

When every box is ticked, tell Claude you approve 0.7. Claude then sets 0.7.0. The tag `v0.7.0`, which publishes it, is made only when you ask.
