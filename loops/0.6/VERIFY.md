# Verify version 0.6 (Gate B)

For Marshall. Work through this top to bottom, about 35 minutes. Tick the boxes. **Any box left unticked means 0.6 is not done.** When everything is ticked, tell Claude in your own words that you approve 0.6; only then is the version set to 0.6.0 (which also changes the playground heading to 0.6 and its share links to `/v0.6/`).

What 0.6 is: **chords by name.** `[C4 maj7]` is C E G B; `[G3 7 b9]` adds alterations; `[C4 maj7 bass E]` puts E at the bottom. `let dom = [D4 F A C5]` names a chord (at the top, or inside a key, where plain letters take that key). `chord-symbols on` prints the names above the staff; `!sym` and `!nosym` choose one chord. Sound is the same as the written-out chord. Also message fixes from the 0.5 evaluation.

Setup as in `loops/0.1/VERIFY.md` section 1, plus `verovio` on your PATH. Run commands from the repository root. Port 4173 must be free.

## 1. Run the checks

```bash
./verify
./verify --selftest      # expect: PASS: 10/10 checks
```

Expect **`PASS: 1906/1906 checks`** (a few more or fewer if fixtures changed), every line `PASS`. New: the oracle reads `<harmony>` itself (layer 5 "names"), `names N` in the render check, and browser tests **P1 to P5 and P7 to P34**.

- [ ] `./verify` ends with `PASS` and `--selftest` with `PASS: 10/10`

## 2. See the scores (playground)

Start it with `cd playground && npm start`, open http://127.0.0.1:4173/ in Chrome (the heading says 0.5 until the version is set). Paste each text.

| Paste | Look for |
| --- | --- |
| `melody: [C4 maj7]/2 [A3 m7]/2` | Two chords of four notes; **no names** (off by default) |
| `chord-symbols on` ⏎ `melody: [C4 maj7]/2 [A3 m7]/2 \| [C4 maj7 bass E]/2 [G3 7 b9]/2` | Names above the staff: **Cmaj7, Am7, Cmaj7/E, G7b9**. Do they read like a lead sheet? |
| `chord-symbols on` ⏎ `melody: [C4 maj7]/2 !nosym [A3 m7]/2` | Only **Am7** printed |
| `melody: [C4 maj7]/2 !sym [A3 m7]/2` | Only **Cmaj7** printed |
| `chord-symbols on` ⏎ `melody: [F#4 m7 b5 bass A]/2 [Eb4 7 #9]/2 \| [C4 maj7]/2~ [C4 maj7]/2` | Sharps and flats in the names look right; a tied chord prints its name on both halves (question 6.3) |
| `melody: [C4 aug]/2 [C4 9 bass D]/2` | C augmented has **G-sharp**; the second chord has its **D at the bottom, below the C** |
| `melody: [C4 m]/2 E4/2` | The E in the chord is flat; the plain **E4 after it has a natural sign** |
| `key G major {` ⏎ `  let dom = [D4 F A C5]` ⏎ `  block 1 {` ⏎ `    melody: dom/1` ⏎ `  }` ⏎ `}` | The chord has **F-sharp** (the key's F) |
| `let tri = [C4 E4 G4]` ⏎ `melody: tri/2 tri/2` | Two C major triads |

- [ ] Every score looks right

## 3. Hear it

Press Play on each. A named chord must sound **exactly like** its written notes.

| Text | Hear |
| --- | --- |
| `melody: [C4 maj7 bass E]/2 [E3 G3 B3 C4]/2` | The two halves are **identical** |
| `let dom = [D4 F A C5]` ⏎ `melody: dom/2. dom/4` | The same chord twice, long then short |
| `melody: [C4 m]/2 E4/2` | A minor chord, then a **natural E** |

- [ ] Named chords sound like their notes

## 4. Try it yourself, and the mistakes

Press **What's new**: a 0.6 section above 0.5 with three items (Chords by name, Name a chord, Print the names); press **Try it** on each. Is the wording clear?

| Paste | Expect |
| --- | --- |
| `melody: [C4 major7]/1` | **E0113** 1:13 with help naming `maj7`; the last good score stays |
| `melody: [C4 maj7 D5]/1` | **E0114** "a named chord cannot also list notes" |
| `melody: [C4 maj bass D]/1` | **E0115** "`D` is not a note of this chord" |
| `melody: [C4 maj7 bass E5]/1` | **E0115** "`bass` takes a letter and its sign, not `E5`" |
| `let x = [C4 E4 G4]` ⏎ `melody: x/1 !sym` | **E0116** 2:13 |
| `chord-symbols maybe` ⏎ `melody: C4/1` | **E0117** 1:15 |
| `melody: C4/1` ⏎ `let x = [C4 E4]` | **E0118** (a `let` after the music) |
| `let tri = [C4 E4 G4]` ⏎ `let tri = [D4 F A]` ⏎ `melody: tri/1` | **E0316** |
| a name used outside its key (see `tests/fixtures/034-E0319/input.zy`) | **E0319** |
| `melody: [C4 E4]/3` | **E0103** 1:16 `/3` is not a note length (was two confusing errors) |
| `part pno piano` ⏎ `pno.rh.x: C4/1` | **E0315** 2:1 |

Judge the wording. Tell Claude which read badly.

- [ ] Scenarios behave and messages are acceptable

## 5. What the independent evaluator found

`loops/0.6/EVALUATION.md`: **1 blocker, 4 major, 5 minor, 2 notes**; nothing panicked on 1,500 random inputs and 2,700 chord combinations. **Fixed after your answers:** E01 (`bass` on a ninth: now the lowest note), E02 (octave/length/tie after `bass` is E0115), E03 and E04 (the `zy play` SoundFont checks of D13: the kept copy's SHA-256, empty path, file named), E05 (a chord name's signs do not carry: E natural), E07 (`let pno` before `part pno`), E08 first half (`!sym` after a `let` of listed notes). Six new fixtures (037) and three `zy-cli` tests.

**Left, minor, your call:** E06 (a bass below C0 writes octave -1), E08 second half (`!sym !sym` message wrong), E09 (`[C4 bass E]` cascades into two errors; `7b9` and `Maj7` give the generic "not a note"), E10 (the IR name has a `quality` field D10 does not list), E11 (tied chord prints its name twice), E12 (older messages: `dom/2` with no `let` says E0105, `]/1!sym` shows a `C` you did not write).

- [ ] I accept these as handled or deferred, or I have told Claude what to change

## 6. Questions for you

1. Should the leftover minors (E06, E08b, E09, E12) be fixed in 0.6 or moved to 0.7?
2. E10: keep `quality` in the IR (the printer needs it) and add it to the spec, or drop it and print from `text` alone?
3. E11: print a tied chord's name on **both halves** (today) or only the first?

- [ ] I have answered or deferred each

## 7. Things outside the language

- `spec/` has the 0.6 rules R16 to R18, codes E0113 to E0118, E0316, E0319 and invariant 11; the same text is copied to `zhiyin-studio`.
- The deploy workflow has not run for 0.6 (a `v*` tag runs it); no tag is made unless you ask.

- [ ] I accept these as known

## 8. Approval

When every box is ticked, tell Claude you approve 0.6. Claude then sets 0.6.0 (heading, `/v0.6/` links). No tag is made unless you ask.
