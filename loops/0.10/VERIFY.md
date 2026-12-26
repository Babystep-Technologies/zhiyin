# Verify version 0.10 (Gate B)

For Marshall. Work through this top to bottom, about 25 minutes. Tick the boxes. **Any box left unticked means 0.10 is not done.** When everything is ticked, tell Claude in your own words that you approve 0.10; only then is the version set to 0.10.0 (which also changes the playground heading to 0.10 and its share links to `/v0.10/`).

What 0.10 is: **the performance, and the guitar.** Play sounds like a player and not like a machine. The score does not change.

## 1. The checks

GitHub runs the full `./verify` on every push; see the newest **verify** run on `main`.

- [ ] The newest verify run on GitHub is green, with the selftest at 16/16

## 2. The Minuet: as written, and as performed

This is the exit test of 0.10. The two sound files are on your computer only, in `target/gate-b/`:

```sh
afplay target/gate-b/minuet-as-written.wav
afplay target/gate-b/minuet-as-performed.wav
```

The text is in `tests/fixtures/063a-the-minuet-in-g/input.zy`; paste it into the playground to see the score. It starts with `final-rit on`, so the performed one slows down at the end.

- [ ] The score is the Minuet in G, bars 1 to 16
- [ ] The performed one is the more musical of the two

## 3. Each rule by itself

Use your local playground, http://localhost:4174. The heading says 0.10.

**3a. The gap.** Bar 1 has small gaps, bar 2 is joined by the slur, bar 3 is held by its tenuto lines.

```
melody: C5/4 D E F | (C5/4 D E F) | C5/4- D- E- F- | G5/1
```

**3b. The left hand under the melody.** In bar 3 the right hand is silent, so the left hand comes forward at once, at the barline.

```
part pno piano
pno.rh: E5/4 D C D | E5/4 E E/2 | R | E5/4 D C/2
pno.lh: C4/8 G3 E G C4 G3 E G | C4/8 G3 E G C4 G3 E G | C4/8 G3 E G C4 G3 E G | C4/8 G3 E G C4/2
```

**3c. Long and short notes.** Bars 1 and 3 bend a little: the long notes last a little longer, the short ones a little less.

```
tempo 100
melody: C5/4 D/16 E F G A/4 G/8 F | E5/4. F/8 G/2 | C5/4 D/16 E F G A/4 G/8 F | E5/1
```

**3d. The ending.** Without a word about it, the piece keeps its tempo to the last note.

```
melody: C5/4 D E C | C5/4 D E C | E5/4 F G/2 | E5/4 F G/2 | G5/8 A G F E/4 C | G5/8 A G F E/4 C | C5/4 G4 C5/2 | C5/4 G4 C5/2
```

**3e. A slower ending.** With `final-rit on` it slows down over bar 7 and stays there. The score is the same. It works for any piece of two bars or more.

```
final-rit on
melody: C5/4 D E C | C5/4 D E C | E5/4 F G/2 | E5/4 F G/2 | G5/8 A G F E/4 C | G5/8 A G F E/4 C | C5/4 G4 C5/2 | C5/4 G4 C5/2
```

**3f. Your own `rit`.** It wins over `final-rit on`: only yours is heard.

```
final-rit on
melody: C5/4 D E C | C5/4 D E C | E5/4 F G/2 | E5/4 F G/2 | G5/8 A G F E/4 C | G5/8 A G F E/4 C | C5/4 G4 rit { C5/2 } | C5/4 G4 C5/2
```

High notes are also a little louder than low ones; that is hard to hear by itself.

- [ ] The gaps sound natural, also at this tempo, where a quarter note now lasts as long as a portato one
- [ ] The left hand 8 steps softer is right, and so is its return in 3b
- [ ] Long and short notes sound natural
- [ ] 3d keeps its tempo to the last note, and 3e ends in a natural way
- [ ] Spotlight stays on the right note

## 4. The guitar, and suddenly soft

**4a. Greensleeves.** You write the notes you hear. The small 8 under the clef says that a guitarist reads them an octave higher.

```
time 6/8
tempo 90
key E minor
part gt guitar
gt: r/2 r/8 E4/8 | G/4 A/8 B/8. C5/16 B4/8 | A/4 F/8 D/8. E/16 F/8 | G/4 E/8 E/8. D#/16 E/8 | F/4. B3/4 E4/8 | G/4 A/8 B/8. C5/16 B4/8 | A/4 F/8 D/8. E/16 F/8 | G/8. F/16 E/8 D#/8. C#/16 D#/8 | E/4. E
```

**4b. Growing to `ff`, then suddenly `p`.** The second text has the widest signs after a short note (Q19). Paste one at a time.

```
melody: p cresc { C5/4 D E F } ff | p G5/1
```

```
melody: p cresc { C5/2. D/8 E/16 F } fff | ppp G5/1
```

- [ ] The guitar looks and sounds right
- [ ] The two dynamics stand apart, and the sudden change is clear to the ear

## 5. The playground

- [ ] **Highlight:** text selected in the source turns blue in the score; a click on a note, or a rectangle round several, marks their words
- [ ] **Tab** writes two spaces, Shift+Tab takes them back
- [ ] The line numbers and the colours of the text are right
- [ ] **All syntax** has a 0.10 section, and its three examples are clear

## 6. The mistakes

Paste one at a time. Each gives one error. Is the message clear?

| Paste | Expect |
| --- | --- |
| `melody: cresc { C5/2 D/4 } ff p E5/4` | **E0219** this note already has a dynamic, `ff` |
| `melody: cresc { C5/1 } p \| ff D5/1` | **E0219** a `cresc` that starts at `mf` cannot arrive at `p` |
| `part gt banjo` ⏎ `gt: C4/1` | **E0305** `banjo` is not an instrument zhiyin knows |
| `final-rit slow` ⏎ `melody: C4/1` | **E0121** `final-rit` is `on` or `off` |
| `part gt guitar` ⏎ `gt: E4/1^1` | **E0325** fingering for the guitar comes after 1.0 |

- [ ] The messages are clear

## 7. What the evaluator found

`loops/0.10/EVALUATION.md`: no blocker, 1 major and 3 minor problems, and 5 notes. In 3,700 random pieces its own calculation agreed with the performance, and 2,208 older pieces have the same score and written sound as in 0.9.

- **Fixed:** Highlight marked the wrong word on a note with one grace note; an edit during a drag gave an error; a long text put in by a program froze the page; two dynamics after a short note ran together; a `rit` just before the last two bars was followed by a second slowing. The fixes have tests but were not evaluated a second time; nor was `final-rit`, which came after it.
- **Moved to 1.3:** `zy build piece.zy`. Today `zy piece.zy` does the same.

Limits:
- **Both hands on the same key at once:** the shorter note can cut the longer one off. Older than 0.10.
- **Very slow tempos:** at `tempo 4` and `tempo 5` the ending cannot reach three quarters of the tempo.
- **Dynamics that collide:** only the pairs `fff | ppp` and `fff | mp` are tested after short notes. A hairpin round a single very short note has too little room.
- **The checks:** where the contract said nothing, the oracle and the compiler made the same choice, so it cannot question it.

- [ ] I accept these limits

## 8. Approval

When every box is ticked, tell Claude you approve 0.10. Claude then sets 0.10.0. The tag `v0.10.0`, which publishes it, is made only when you ask.
