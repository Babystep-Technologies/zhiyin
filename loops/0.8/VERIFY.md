# Verify version 0.8 (Gate B)

For Marshall. Work through this top to bottom, about 25 minutes. Tick the boxes. **Any box left unticked means 0.8 is not done.** When everything is ticked, tell Claude in your own words that you approve 0.8; only then is the version set to 0.8.0 (which also changes the playground heading to 0.8 and its share links to `/v0.8/`).

What 0.8 is: **ornaments and piano fingering.** `!tr`, `!mordent`, `!prall` and `!turn` right after a note print one sign and play several notes. `^3` prints a finger number and never changes the sound.

## 1. The checks

GitHub runs the full `./verify` on every push; see the newest **verify** run on `main`. To run it yourself, stop your own playground server first, because the browser tests need port 4173.

- [ ] The newest verify run on GitHub is green, with the selftest at 12/12

## 2. See and hear

Use your local playground, http://127.0.0.1:4173 (reload the page first). The public one is still on 0.7. The heading says 0.7 until the version is set. If the logo is missing, restart your server: `node serve.mjs` in `playground/`.

**2a. The four signs.** In G major: a trill, a mordent (down to F-sharp), a prall (up to C) and a turn.

```
tempo 80
key G major
melody: B4/2!tr G4/2!mordent | B4/2!prall G4/2!turn
```

**2b. The trill's first note.** The same trill twice. Without the first line it starts on the upper note, D; with it, on the main note, C.

```
ornaments modern
tempo 60
melody: C5/2!tr C5/2
```

**2c. Bach, Invention No. 1, bar 1.** You checked the notes at Gate A.

```
part pno piano
pno.rh: r/16 C4 D E F D E C G/8 C5 B4!mordent C5
pno.lh: r/2 r/16 C3 D E F D E C
```

**2d. Mozart, Sonata K. 545.** The trill has only four notes, because its note is so short.

```
tempo 132
part pno piano
pno.rh: A5/2 G/4 C6 | G5/4 F/8!tr E/16 F E/4 r
pno.lh: C4/8 A4 F A C4 G E G | B3 G4 D G C G E G
```

**2e. Ornaments beside grace notes, chords and ties, with Spotlight on.** One word and one printed note stay lit while each ornament plays.

```
tempo 80
melody: acciaccatura { D5 } C5/2!tr acciaccatura { E5 } D5/4!turn [C5 E5]!mordent | C5/1!tr~ | C5/2 D5/2
```

- [ ] The signs look right
- [ ] The sound is what a musician would expect
- [ ] Spotlight stays on the right note

**2f. Fingering.** Above the right hand, below the left; chords, a finger change in the left hand, trill fingers, and one number moved below on purpose.

```
part pno piano
pno.rh: [C4^1 E^3 G^5]/2 D5/4!tr^2-3 C5/4^1:below | [D4^1 F^2 B^5]/2!prall acciaccatura { D5^4 } C5/2^3
pno.lh: [C3^5 G^1]/2 G3/2^4-5 | [G2^5 D3^2 G^1]/2 C3/2^5
```

**Two things to judge by eye.** A number can touch its note's stem, and in bar 2 the numbers sit high, above the prall sign. Verovio, the engraver, places them; zhiyin only says above or below.

- [ ] The numbers are on the right side and in the right order
- [ ] I accept where Verovio puts them

## 3. The mistakes

Paste one at a time. Is each message clear?

| Paste | Expect |
| --- | --- |
| `melody: C4/1 !tr` | **E0120** goes right after its note |
| `melody: C4/1!trill` | **E0120** did you mean `!tr`? |
| `melody: C4!tr/1` | **E0216** the length comes before `!tr` |
| `melody: r/1!prall` | **E0216** a rest cannot have an ornament |
| `melody: C5/2!tr~^2-3 C5/2` | **E0109** `~` comes last on a note |
| `melody: [E4 F4]/1!mordent` | **E0506** the chord already holds E4 |
| `melody: [C4 G4~]/2!tr [G4 A4]/2` | **E0506** a chord it is tied into holds A4 |
| `melody: C4/1^6` | **E0217** the piano uses `^1` to `^5` |
| `melody: [C4 E4]/1^3` | **E0217** a chord's fingers go inside it |
| `part vn violin` ⏎ `vn: C4/1^3` | **E0325** fingering for the violin comes after 1.0 |
| `melody: [C4 maj7]/2!sym~ [C4 maj7]/2` | **E0109** the `~` comes before `!sym` |
| `melody: C4/1!accent` | **E0208** marks arrive in 0.9 |

Then press **All syntax** and try the four 0.8 examples.

- [ ] The messages and the four examples are clear

## 4. What the evaluator found

`loops/0.8/EVALUATION.md`: no wrong note, sign or finger; 2 major and 5 minor problems, mostly in messages, and 3 notes. All the problems are fixed except the inputs below; you decided E03, E06 and E07 (`QUESTIONS.md` Q12 to Q14). The fixes have tests but were not evaluated a second time.

Left as they are:
- **E05:** three unlikely mistakes still give two errors instead of one: `[C4 E4]!sym!tr/1`, `melody^3: C4/1` and `C4/1! tr`.
- **E09:** the independent checker would not notice a prall drawn as its long form, which zhiyin never writes, and the selftest has one ornament case.
- **E10:** `!inverted` says marks arrive in 0.9 instead of naming an ornament.

Things built that the contract does not spell out: the wording of the `q` fingering error, and that a named chord's signs count for ornaments (you chose E-flat, Q9).

- [ ] I accept E05, E09 and E10 as they are

## 5. Approval

When every box is ticked, tell Claude you approve 0.8. Claude then sets 0.8.0. The tag `v0.8.0`, which publishes it, is made only when you ask.
