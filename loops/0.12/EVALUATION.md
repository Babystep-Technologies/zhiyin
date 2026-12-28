# Version 0.12 evaluation

2026-12-28, at commit 7088ae8. `./verify`: PASS 16365/16365, run here with rendering and browser tests. `./verify --selftest`: PASS 22/22.

## Summary

The language side of 0.12 holds: in the score, in `score.mid` and in the four pieces I found no wrong note, sign, stem, beam, number, slur, mark, clef or pedal. The version is not done yet, for three reasons. Highlight, Spotlight and the line fail with two of the new signs in ordinary music (E01, E02), which breaks D13, and a cadenza that ends in a tie is played by the wrong rule (E03). Findings: 0 blockers, 3 major, 4 minor, 3 notes.

| Finding | Severity | What it is | New in 0.12? |
| --- | --- | --- | --- |
| E01 | major | Where the end of a trill meets the same key in the other hand, the playground marks wrong notes, or stops marking until the page is reloaded | Yes |
| E02 | major | After a run in a length such as 5/8 or 9/8, Highlight, Spotlight and the line are wrong to the end of the piece | Yes |
| E03 | major | `style romantic`: a cadenza whose last small note is tied on is shaped over the whole tied sound | Yes |
| E04 | minor | A short tied note before `trill-end` can never be lit | Yes |
| E05 | minor | A note tied out of a run, with no length written after it, lights together with the next one | Yes |
| E06 | minor | A space before an ornament's bracket gives a message about the bar, or none at all | Yes |
| E07 | minor | Four messages say something untrue or out of date | Three yes, one older text |
| E08 | note | The build still calls itself 0.11 | Yes |
| E09 | note | What the tests do not see | Yes |
| E10 | note | An extra `}` gets a message about line starts | Older |

E01 is a page error (an uncaught exception), but the compiler does not crash and the sound goes on, so I call it major and not a blocker. Marshall may see that differently.

## How the checks were run

- My own reader for zhiyin text and my own model of score, sound and performance, written in Python from the spec and the contract. It shares nothing with the compiler or with `tools/oracle.py`. It was compared with the MusicXML and both MIDI files. When I broke a beam rule on purpose in a copy, the comparison caught it.
- Random pieces that mix the new signs, malformed inputs, and about 150 messages read by eye.
- The playground in headless Chromium on port 4190. Unless it says "real playback", the player's clock was held by the test.
- Every finding was reproduced and reduced. Scripts are in `/tmp/eval012`.

## Findings

### E01 · major · F99, F105 · The end of a trill on a key the other hand strikes at the same moment
**Input:** a trill over a triplet accompaniment:

```zy
part pno piano
pno.rh: D5/4!tr trill-end { C5 D } D5/2.!tr trill-end { C5 }
pno.lh: triplet { E4/8 G4 C5 } G4/2.
```

Press Play.
**Expected:** each note and its word light in turn, and the line moves. D13: "Highlight, Spotlight, the line and Follow work with every new sign."
**Observed:** `TypeError: Cannot read properties of undefined (reading 'start')`, at `printedNotes` in `spotlight.mjs`. The sound plays, but nothing is lit, there is no line, the slider stays at 0, and Highlight finds nothing. **It does not recover:** with real playback I then wrote `melody: C5/4 D E F | G/4 F E D | C/1`, and it played with no Spotlight and a line that did not move, until the page was reloaded.
**More cases:** usually there is no error, only wrong notes. With `pno.rh: D5/4!tr trill-end { C5 D } E5/4 D5/2` and `pno.lh: triplet { E4/8 G4 C5 } C4/4 G4/2`, the word `D` lights the C, and the D is never lit. The two small notes of a trill on a quarter start exactly where the third note of a triplet does, so this is ordinary music.
**Cause:** where two voices strike one key, their sounds become one, with the ids of both notes. `timeline` in `crates/zy-wasm/src/lib.rs` looks for the sound of a `trill-end` note with `n.events == [end.id]`, which fails for a shared sound, so the note is left out of the timeline and every later small note of that voice is matched one place too early. `printedNotes` then reads `words[at + 1]` past the end. After the exception, `Spotlight` and the player keep believing that they are running.
**Kind:** code bug.
**Suggested test:** both inputs above in P74 to P77. Also: no page error, and marks return with the next text.

### E02 · major · F93, F105 · A run in a length that no printed note has
**Input:**

```zy
time 5/8
melody: run 5/8 { A5 G4 B4 } | C5/4 D/8 E F | G/4 A/4. | B/8 C/2
```

**Expected:** each word lights its own note, and the line stands on it when it sounds (D13, P74 to P77). The score, `score.mid` and the performance are right here.
**Observed:** selecting `A5` lights A5, G4 and B4; `G4` lights the C5 of bar 2; `C5/4` lights E and F. In Spotlight the text and the score differ to the end: with `G4` marked in the text, B4 is lit; with `B4` marked, C5 of bar 2. A click on the printed C5 of bar 2 starts playing at 0.42 s, not at 1.25 s.
**More cases:** I tried runs of 2 to 13 notes in nine lengths. These fail: 5/8 with 2, 3 or 4 notes; 7/8 with 3, 5 or 6; 5/4 with 2, 3 or 4; 9/8 with 2, 4, 5, 7 or 8. All tried runs of 3/8, 3/4, 6/8 and 3/2 are right.
**Cause:** `<time-modification>` says 6 in the time of 5, and the printed number is 3. Verovio takes its times from a different ratio, so its run lasts a quarter and not 5/8, and every later note comes early. The playground takes the printed notes' times from Verovio.
**Kind:** code bug.
**Suggested test:** the input above in P74 to P77, and `time 9/8` with `run 9/8 { C5 D E F G A B }`.

### E03 · major · F107 · A cadenza whose last small note is tied on
**Input:**

```zy
style romantic
tempo 60
block 1 free {
melody: small { C5/16 D E F G A B C6~ } C/1
}
```

**Expected:** D16: without a `cresc` the top is halfway, the loudness falls to the end, and the tempo bends "up to the end of the small notes". By hand: 54 53 63 66 81 67 64 55, with D at 0.2307 s. The held whole note is in the written tempo.
**Observed:** 54 49 55 54 65 60 66 66, with D at 0.2382 s. The cadenza grows to its last note, with no top. The tempo goes on bending through the whole note: 106 at tick 2760, 59 at its end.
**More cases:** the same when the note is tied over a barline into the next free bar.
**Cause:** in `gestures()` in `crates/zy-midi/src/romantic.rs`, `to` is the last event's start plus its `length()`, which counts the whole tie.
**Kind:** code bug. The Nocturne is not affected. `tools/oracle.py` follows the contract here and rejects this output, so a fixture is enough to catch it.
**Suggested fixture:** the input above, with the loudness given under "Expected".

### E04 · minor · F99, F105 · A short tied note before `trill-end` can never be lit
**Input:** `melody: D5/2.!tr~ D/8 trill-end { C D E F } E/8`
**Expected:** the word `D/8` lights its note (P75).
**Observed:** it lights nothing, and no click or moment of playing lights that note. In the timeline `D/8` runs from 3.0 to 2.8 quarters: it ends before it starts. The sound is right.
**More cases:** `D5/4!tr~ D/16 trill-end { C D } E/16 E/8 F/2`. When the small notes fit into the last tied note, all is well.
**Cause:** `timeline` in `crates/zy-wasm/src/lib.rs` ends the last tied word where the small notes begin, even when that is before the word starts.
**Kind:** code bug, and a gap: the contract does not say what such a note does.
**Suggested test:** the input above: no word ends at or before its start.

### E05 · minor · F93, F105 · A tie out of a run
**Input:** `melody: C5/4 8vb { run 1/4 { A4 E D~ } D } C/4`
**Expected:** the word `D~` lights the last note of the run, and `D` lights the quarter after it.
**Observed:** `D~` lights both, and `D` alone finds nothing. The same happens without `8vb`: `C5/8 run 3/8 { A4 E D C D E D C F D C D~ } D C/4 C/8`. With the length written (`D/8`) it is right.
**Cause:** `tied_words` in `crates/zy-wasm/src/lib.rs` gives two words without a length equal shares, but the first has the run's length.
**Kind:** code bug.
**Suggested test:** the input above in P74 and P75.

### E06 · minor · F100 · A space before an ornament's bracket
**Input:** `melody: C5/1!turn [Db B=]`
**Expected:** a message that points at the space, since R44 reads the bracket as the ornament's signs only without one.
**Observed:** `E0402: Error 1:19 bar 1 of melody lasts 2 whole notes; 4/4 is 1 whole note shorter`. In a free bar there is no message at all: the signs become a chord of two whole notes.
**Kind:** spec gap. A chord after an ornament is correct language, so this needs a decision and not only a new text.
**Suggested fixture:** the input above, with the message Marshall chooses.

### E07 · minor · F94, F96, F105, F107 · Four messages that say something untrue
**Kind:** code bug (wording). **Suggested fixtures:** the four inputs, each with its corrected message.

| Input | Observed | What is wrong |
| --- | --- | --- |
| `style romantic romantic` | E0119 "`romantic` is not a style", help "the one style so far is `style romantic`" | The two lines contradict each other. The fault is the second word |
| `melody.1: C5/1` ⏎ `melody.1.2: C5/1` | E0308 "melody has one staff, so there is no `melody.1`" | `melody.1` is on the line above |
| `block 1 free free {` | E0209 "`block` needs `{` at the end of its line" | It has one. The fault is the second `free` |
| `acciaccatura` with 10 notes | E0215, help "write a longer run as ordinary notes" | The text is from 0.11. `run` and `small { }` now exist for this |

### E08 · note · The build still calls itself 0.11
`Cargo.toml` has version 0.11.0, so the playground is built at `/v0.11/` while its heading says 0.12, and Share makes links to `/v0.11/`. If it were published like this, it would take the place of 0.11, and new links would open the wrong version. It must be raised at release.

### E09 · note · What the tests do not see
**Kind:** harness gap.

- P74 to P77 use one short text for each sign, never two signs together or both hands. So E01, E02, E04 and E05 all pass.
- No fixture has a cadenza that ends in a tie (E03).
- Among the 22 selftest cases I found none that breaks `style romantic`, `8va`, a clef change, small notes or the end of a trill on purpose. The layers do check these, but nothing proves that they can fail.
- I found no weakened check. `tools/protect.py range v0.11.0 HEAD` passes, and every commit that changes protected files quotes Marshall's approval.

### E10 · note · An extra `}`
`melody: C5/1 }` gives E0207 "a line starts with a header item, `block` or a staff name", placed at the brace. It is the same in 0.11, but 0.12 has many more braces to miscount. "This `}` closes nothing" would help more.

## Checked and held

- **The four pieces (F101 to F104):** the texts equal the contract, apart from the approved `style romantic` line in 080a and the approved changes. The score, `score.mid`, pedal, loudness and tempo of all four have no difference from my model. In the playground, every word in all nine tunes lights its own note.
- **Tuplets, runs, voices, hidden rests, pedal, free bars, small notes, `8va`, clefs, `trill-end`, ornament signs (F92 to F100), one key in both hands (F106):** about 10,000 valid random pieces, with these signs mixed in five different ways. The remaining differences (about 90) come from my model's rounding, from E03, or from one older case: with `ornaments modern`, a tied chord before grace notes gives up half of its last written piece only.
- **`style romantic` (F107):** in 863 random pieces, `score.musicxml` and `score.mid` were the same, byte for byte, with and without it. Apart from E03, D15 and D16 agree with my model, with `rit`, `accel`, fermatas, two voices and cadenzas near the limit of eight notes.
- **Messages (F105):** 2,654 malformed inputs gave no crash, no hang, no empty list and no score beside an error. Six or more errors at once came only where a word such as `triplet {` cut another construct in two.
- **WebAssembly:** 700 random inputs, byte for byte the same as `zy build`.
- **Playground (F105):** all eleven examples in the 0.12 section compile and light correctly. Playing a selected part (small notes, a tie out of a triplet, one of two voices, one key in both hands, the pedal) sends the right notes. Playing from a place is right, by a click in the text or in the score, except for E02. At 360 pixels wide neither the page nor All syntax scrolls sideways. Share links carry Chinese, emoji, quotes and the new signs. In 240 random pieces the line never went back.

The three known points in my instructions (the oracle and a left-hand grace note before a barline, the line passing over small notes, the small tempo changes within a phrase) are as described, and no worse.

## For Marshall at Gate B

- **Sound:** whether the cadenza and the leading-in of `style romantic` sound right in the Nocturne, and whether D16's rule suits a cadenza that ends on a held note (E03).
- **Look:** the four pieces beside their editions: two voices with close noteheads, `8va` lines across systems, small notes, pedal signs, and the bracket and number of a run such as `run 5/8 { A5 G4 B4 }`, which prints as an ordinary triplet of quarter notes.
- **Decisions:** what E06 should say, and what the short note in E04 should do.
- **Not checked:** Safari, Firefox and a real phone; how the four pieces sound through the SoundFont. I read the four pieces against the contract's text, not against the printed editions.
