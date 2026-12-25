# Verify version 0.9 (Gate B)

For Marshall. Work through this top to bottom, about 25 minutes. Tick the boxes. **Any box left unticked means 0.9 is not done.** When everything is ticked, tell Claude in your own words that you approve 0.9; only then is the version set to 0.9.0 (which also changes the playground heading to 0.9 and its share links to `/v0.9/`).

What 0.9 is: **expression.** Loud and soft, short and held, slurs, faster and slower, and the fermata.

## 1. The checks

GitHub runs the full `./verify` on every push; see the newest **verify** run on `main`. To run it yourself, stop your own playground server first, because the browser tests need port 4173.

- [ ] The newest verify run on GitHub is green, with the selftest at 14/14

## 2. See and hear

Use your local playground, http://127.0.0.1:4173 (restart it with `node serve.mjs` in `playground/`, then reload the page). The public one is still on 0.8. The heading says 0.8 until the version is set.

**2a. The eight loudness steps,** from almost silent to very loud.

```
melody: ppp C5/4 pp C5 p C5 mp C5 | mf C5 f C5 ff C5 fff C5
```

**2b. Growing and fading.** The hairpins are two thin lines each.

```
melody: p cresc { C5/4 D E F } | f G5/2 dim { F5/4 E } | p D5/1
```

**2c. Marks on one note.** Plain, staccato, tenuto, portato; then plain, `!accent`, `!sfz`, plain. Is `!sfz` clearly stronger than `!accent`?

```
melody: C5/4 C5' C5- C5-' | C5/4 C5!accent C5!sfz C5
```

**2d. A dynamic and `!sfz` on one note.** They print side by side, *fsfz* (Q17). Any space between them moves the `sfz` under the next note, so there is none.

```
melody: f C5/4!sfz D p E!sfz F | mf cresc { C5/2!sfz D } | ff C5/1
```

**2e. Slurs.** The last note of each lifts a little early; in a slur of two notes the second is softer.

```
tempo 80
melody: (E5/4 D) (C5 B4) | (C5/8 D E F G5/2) | (C5/4' D' E' F') | C5/1
```

**2f. The piano: both hands, and one hand alone.** The first `p` is for both hands; `f:rh` is for the right hand only.

```
part pno piano
pno.rh: p C5/4 E G E | f:rh C5/4 E G E | p C5/1
pno.lh: C3/2 G | C3/2 G | C3/1
```

**2g. Slowing down, with Spotlight on.** Spotlight slows down with the music, and goes on at the main tempo.

```
tempo 4=112 "Allegretto"
melody: C5/4 D E F | rit { E5/4 D C5 B4 } a-tempo | C5/4 D E F | C5/1
```

**2h. A fermata: everyone waits.** The left hand plays on in time, and then waits too.

```
part pno piano
pno.rh: C5/4 E G/2!fermata | C5/1
pno.lh: C3/4 G E G | C3/1
```

**2i. All of it.**

```
melody: p cresc { (C5/4 D E F) } | f G5/4' A' G5/2!accent | rit { dim { (F5/4 E D C) } } | p a-tempo C5/1!fermata
```

- [ ] The signs look right and nothing prints on top of anything else
- [ ] The eight steps, `!accent` and `!sfz` are what a musician would expect
- [ ] The slur's lift, the shape of the `rit` and the length of the fermata sound natural
- [ ] Spotlight stays on the right note

**Dynamics close under a fermata.** Look at how near the signs stand:

```
part pno piano
pno.rh: f C5/1!fermata
pno.lh: p C3/1!fermata
```

- [ ] I accept where the engraver puts them

## 3. The mistakes

Paste one at a time. Each gives one error. Is the message clear?

| Paste | Expect |
| --- | --- |
| `melody: C5/1 !forté` | **E0120** `!forté` is not a mark of zhiyin |
| `melody: p cresc { C5/4 D E F \| f G5/1` | **E0220** this `{` is not closed on its line |
| `melody: p cresc C5/4 D E F } \| f G5/1` | **E0220** `cresc` needs braces around its notes |
| `melody: rit. { C5/4 D E F }` | **E0220** `rit.` is written `rit` |
| `melody: (C5/2 D` | **E0218** this slur is never closed |
| `melody: C5/4'. D/8 E/2` | **E0216** the whole length comes before `'` |
| `melody: C5/2 tempo Andante D` | **E0221** a tempo word goes in quotes |
| `melody: C5/2 D p` | **E0219** `p` has no note after it in this bar |
| `melody: C5/1 fermata` | **E0206** a mark goes right after its note |

Then press **All syntax** and try the six 0.9 examples.

- [ ] The messages and the six examples are clear

## 4. What the evaluator found

`loops/0.9/EVALUATION.md`: 1 blocker (a crash on letters such as `é` after a mark), 2 major and 5 minor problems, and 3 notes. In 10,200 random pieces it found no wrong note, start or loudness (loudness was not compared for the piano). All the problems are fixed, with your answers to Q17 to Q20. While fixing them Claude found two more, also fixed: `C'5/4` was accepted, and the playground drew hairpins as black wedges. The fixes have tests but were not evaluated a second time.

Left as they are, as you approved in Q20:
- A fermata note that zhiyin cuts at the barline: only the part after the barline is doubled.
- Two fermatas that end at different places can hold one long note more than 2 seconds longer.
- "Grow to `ff`, then suddenly `p`" cannot be written yet; it is on the list for 0.10.

Limits:
- **MIDI:** a very short note under a fermata at a slow tempo waits less than it should (`tempo 4` with a 64th).
- **The checks:** `./verify` does not look for signs that collide, except a dynamic with `sfz`.

- [ ] I accept these limits

## 5. Approval

When every box is ticked, tell Claude you approve 0.9. Claude then sets 0.9.0. The tag `v0.9.0`, which publishes it, is made only when you ask.
