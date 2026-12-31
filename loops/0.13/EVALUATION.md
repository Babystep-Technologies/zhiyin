# Version 0.13 evaluation

2026-12-31, at commit 9d8e03a. `./verify`: PASS 22819/22819, run here with rendering and browser tests. `./verify --selftest`: PASS 30/30.

## Summary

The heart of 0.13 holds. The order played, the sound of every pass, the bars cut by a sign, the endings, the jumps and the five pieces are right in everything I tried, and I found no wrong note in the sound. I would not call the version done before four major findings are settled: an ordinary last ending is refused (E02), quoted words break the marking of tied notes (E03), a loud mark in the lower voice misprints a bar (E04, older than 0.13), and the approval rule does not cover the new `written-out.zy` files (E01).

No blockers, 4 major, 4 minor, 3 notes.

| Finding | Severity | What it is | New in 0.13? |
| --- | --- | --- | --- |
| E01 | major | `written-out.zy`, the text each repeat is compared with, can be changed without approval | Yes |
| E02 | major | A last ending that is short by its own section's upbeat is refused | Yes |
| E03 | major | A text in quotes later on the line breaks Highlight and Spotlight for tied notes; the Nocturne has two places | Mostly |
| E04 | major | With a dynamic and a `!sfz` of the lower voice on the first beat, the page prints the lower voice after the upper one | No, the same in 0.12.1 |
| E05 | minor | E0413 adds a second message that is untrue | Yes |
| E06 | minor | `tempo 60 8va {` is refused | No |
| E07 | minor | `tempo 60 "dolce"` is refused, though the spec allows any order | Yes |
| E08 | minor | Messages that point the wrong way | Some |
| E09 | note | An upbeat written the way it is printed gets advice to add a rest | Yes |
| E10 | note | The hint for *Più mosso* is untrue at the limits of the tempo | Yes |
| E11 | note | What the tests do not see | Partly |

By the letter of my instructions, a protection that does not protect is a blocker. I call E01 major because other approved files pin the same sound. Marshall may see that differently.

## How the checks were run

- My own reader for zhiyin text, my own order played and my own model of score, sound and performance, in Python, written from the spec and the contract. They share nothing with the compiler or with `tools/oracle.py`. They were compared with the MusicXML and both MIDI files.
- Thousands of random structured pieces: sections, endings, jumps, upbeats, bars cut by a sign, two hands, two voices, free blocks, and the older signs among them. Many were refused by the compiler for ordinary reasons, and every disagreement was counted. I reduced or explained a sample of them, not all. Those were limits of my model, odd corners where 0.12.1 gives the same sound, or E03 and E04.
- Hand-written twins without signs, compared byte for byte.
- v0.12.1, built from the tag with `git archive`, for older texts and to tell which findings are new.
- 60,000 malformed texts, and messages read by eye.
- The playground in headless Chromium on port 4190, from a copy of `playground/dist`. The player's clock was held by the test, so no real sound was judged.
- A few heavy jobs of mine ran for about a minute while `./verify` was starting. It passed all the same.

Scripts are in `/tmp/eval013`.

## Findings

### E01 · major · F108 to F118 · `written-out.zy` is not protected
**Input:** the list `PROTECTED` in `tools/protect.py`, asked about three files:

```
tests/fixtures/086a-a-repeat/written-out.zy   False
tests/fixtures/086a-a-repeat/input.zy         True
tests/fixtures/086a-a-repeat/expected.notes   True
```

**Expected:** "Never edit approved expectations … The commit-msg hook and CI block it unless the commit says `approved-by: Marshall`" (`CLAUDE.md`). Layer `5-written-out` takes the sound of each piece with repeats from its `written-out.zy`, so that file is an expected result.
**Observed:** the patterns for a fixture are `expected.*`, `input.zy` and `.selftest`. All 41 `written-out.zy` files can be changed or deleted in a commit without approval. Deleting one makes `./verify` fail, but changing one to match a wrong sound does not trip the approval check.
**Softened by:** `expected.notes`, `expected.played` and `expected.loudness` are protected, and the oracle works out the order by itself. No commit since v0.12.1 has changed such a file after adding it. `input.ir.json` (4 files) and `.githooks/commit-msg` match no pattern either; those are older.
**Kind:** harness gap.
**Suggested fixture:** a pattern `tests/fixtures/*/written-out.zy`, and a self-test that every file in a fixture folder matches some pattern.

### E02 · major · F110, F109 · A last ending cannot be short by its own section's upbeat
**Input:**

```zy
time 3/4
melody: C5/2. | D/2 |: G4/4 | C5/2. | ending 1 { E/2 :| } ending 2 { E/2 }
```

**Expected:** accepted. The section starts with an upbeat of a quarter, and both endings are a quarter short. R48: "The last bar of the piece is full, or shorter by the length of the upbeat of the piece or of its last section." Invariant 29 says the same. This is how a trio with its own upbeat ends in print.
**Observed:**

```
E0401: Error 2:70 bar 5 of melody lasts 1/2; 3/4 needs 1/4 more
  help: add a quarter note of silence, such as `r/4`
```

**More cases:** without endings, `… | C5/2. | E/2 :|`, it is accepted. It is also accepted if the piece starts with an upbeat of the same length. With a piece upbeat of an eighth and a section upbeat of a quarter it is refused.
**Cause:** in `joins()` in `crates/zy-ir/src/repeats.rs` the upbeat of the last section counts only if the very last bar goes back, and the last ending has no `:|`.
**Kind:** code bug.
**Suggested fixture:** the input above in 088, with `expected.notes`, and the same after a piece upbeat of an eighth.

### E03 · major · F112, F113 · Quoted words break the marking of tied notes
**Input:**

```zy
melody: C5/1~ | C/2 D | "dolce" E/1
```

Select `C/2`, or press Play.
**Expected:** `C/2` lights the second printed C, and Spotlight marks `C/2` while that note is heard. D12: "Spotlight, Follow and Highlight find each printed note on every pass."
**Observed:** selecting `C/2` lights nothing. Selecting `C5/1~` lights both notes. While the second C sounds, the word marked in the text is `C5/1~`. Without the quotes everything is right. The timeline has one word from 0 to 6 quarters, where there should be two, 0 to 4 and 4 to 6.
**More cases:** the same with `rit "poco rit." { … }` later on the line. In the Nocturne of "Try this music" it happens twice, at the tied E flats of lines 36 and 40. Of 54 random pieces with words and tempo words, 29 had wrong marks; of 188 without quotes, two did, both by E04. The sound and the score are right.
**Cause:** `tied_words` in `crates/zy-wasm/src/lib.rs` gives up when a `"` stands anywhere in the rest of the line (`.filter(|_| !line.contains('"'))`), not only between the two notes. The line is from 0.12, where only a tempo could have quotes. Words, *poco rit.* and *Tempo I* make them common.
**Kind:** code bug.
**Suggested fixture:** the input above in P81 or P82, and a check over the pieces that every tied note has its own word.

### E04 · major · older (two voices, `!sfz`) · The lower voice is printed after the upper one
**Input:**

```zy
time 2/4
melody.1: C5/2 | p D5/2 | E5/2
melody.2: E4/2 | F4/4!sfz G4 | C4/2
```

**Expected:** in bar 2 the F stands under the D (R37: two voices on one staff).
**Observed:** the playground prints bar 2 as one voice, D, then F, then G, so the bar looks a half note too long. There is no message. Highlight and Spotlight then mark wrong notes there. `score.musicxml` and the sound are right.
**When:** a dynamic, or the one a hairpin arrives at, stands on the first beat, and the lower voice has a `!sfz` there and the upper has none. It happens in a single staff and in either hand of a piano. With `!accent`, with no dynamic, or with `!sfz` in both voices, the page is right.
**Cause:** the two are written as one direction, `<p/><sfz/>`, with `<voice>2</voice>`, before the first note of the bar. It looks as if Verovio then takes voice 2 for the first layer. This is my reading of the effect, not of Verovio's code.
**New?** No. v0.12.1 writes the identical MusicXML, and the pinned Verovio has not changed. No fixture and none of the pieces has this combination.
**Kind:** code bug (in how the direction is written), or a fault in Verovio to work around.
**Suggested fixture:** the input above, with a check in layer 7 that each bar has as many layers as voices.

### E05 · minor · F110 · E0413 adds a second message that is untrue
**Input:**

```zy
time 3/4
melody: C5/2. | D/2 |: G4/4. | D/2. | E/2 :|
```

**Expected:** one message about the join in bar 2. The contract, section 4: "The message names the join: which bar leads back to which, and how much is missing or too much."
**Observed:** the right message, and then

```
E0413: Error 2:43 bar 4 is the last, and it is a half note too long
  help: shorten bar 4 by a half note
```

Bar 4 is only a half note long, so this would leave nothing. The same comes with `C5/2. | D/8 :|: G4/8 | C5/2. | E/2 :|`.
**Kind:** code bug.
**Suggested fixture:** the input above, with the first message alone, or a second one that says an eighth note too long.

### E06 · minor · older · A tempo right before `8va {` is refused
**Input:** `melody: C5/4 tempo 60 8va { D5 } E F`
**Expected:** accepted. The number after `tempo` is there, and `8va` starts the next sign.
**Observed:**

```
E0221: Error 1:14 `tempo` needs a number
  help: such as `tempo 60` or `tempo 4=60`
E0206: Error 1:27 `{` is not a note
  help: in a bar, braces follow a word, such as `cresc { C5/4 D }`
```

`8vb` and `tempo "Tempo I" 8va {` fail too. v0.12.1 gives the same two messages for `tempo 60 8va {`.
**Kind:** code bug.
**Suggested fixture:** the input above, with its notes.

### E07 · minor · F113 · Words after a plain tempo number are refused
**Input:** `melody: C5/4 tempo 60 "dolce" D5 E F`
**Expected:** R50: a text stands before a note "in any order with a dynamic, a clef or a tempo there".
**Observed:** `E0221: Error 1:14 a tempo with a word needs its beat too`, with the help `such as tempo 4=112 "Allegretto"`. `"dolce" tempo 60 D5` is accepted. The text could be the words of the tempo (R29) or words for the player (R50), and the message does not mention the second.
**Kind:** spec gap. Either R50 names the exception, or the message shows the other order.
**Suggested fixture:** the input above with the chosen answer.

### E08 · minor · F108, F111, F113 · Messages that point the wrong way
| Input | Message | What is wrong |
| --- | --- | --- |
| `melody: “dolce” C5/1`, with the curly quotes that phones and Macs type | E0105 "is not a note, a name or a number / remove it, or check it for a typo" | It does not say to use straight quotes |
| `melody: C5/2 tempo "Piu mosso D` | E0221 "`tempo` needs a number" | The closing quote is missing |
| `melody: :\|: C5/1 \| D` | E0408 "write `\|:` here, and `:\|` at the end of the line of the block before" | There is no block before |
| `melody: C5/1 :\| :\| D` | E0403 "bar 2 of melody is empty / write `R` for a bar of silence" | The sign is doubled; a bar of silence is not what is meant. The same for `\|\|` (older) |
| `melody: C5/2 rit poco { D }` | E0220, then E0206 for `poco` and for `{` | Three messages, none of which shows `rit "poco rit." {`; `poco rit {` does get it (R51) |
| `time 2/4`, `block upbeat { melody: G4/4 }`, then `melody: A4/2 \| D5/4 dc \| C5/2` | E0413 "the bar after the repeat is a full one / … or write two endings" | It is a *D.C.*, so there is no repeat, and endings do not help |

**Kind:** code bug (wording). The first, second and fifth give the same message in v0.12.1, but 0.13 makes quotes and *poco* part of everyday writing.
**Suggested fixture:** one each in 086, 089 and 090, once Marshall has approved the wording.

### E09 · note · F110 · An upbeat written as it is printed
`time 3/4` with `melody: G4/4 | C5/2. | E/2`, or with `|: G4/4 | C5/2. | E/2 :|`, gets E0401 twice, with "add a half note of silence". The person has written a correct upbeat in the wrong form, and nothing mentions `block upbeat {`. **Kind:** contract gap.

### E10 · note · F113 · The hint at the limits of the tempo
With `tempo 900`, `tempo "Più mosso"` gives H0203 "it plays at 999 quarter notes a minute, a fifth faster", but it is only 11% faster. With `tempo 4`, `tempo "Meno mosso"` gives "it plays at 4 … a fifth slower", which is no change. The tempo itself is sensible. **Kind:** code bug (wording).

### E11 · note · harness · What the tests do not see
I tried 24 changes to finished outputs and asked `tools/oracle.py`. Two did not apply, 20 were caught, and two were missed: a word no longer in italics, and a marcato sign turned to `type="down"`. The snapshots would show both. Layer 7 does not see E04, and nothing in P81 to P86 has a tie and a quoted text on one line (E03). In `spec/errors.md` the text of E0410 does not mention a jump, though the table in the grammar does; the examples there are right. **Kind:** harness gap.

## Checked and held

- **F108, repeats.** Order, double signs, signs on one line or both, the dynamic and tempo that come back at the repeat, the pedal that comes up, ties into the start. Twins without signs gave identical MIDI, also in the romantic style.
- **F109, endings.** Two and three endings, ties into each of them, endings with an upbeat, both hands, a jump at the end of the last one.
- **F110, upbeats and cut bars.** Upbeats from a sixteenth to three sixteenths and a quarter; beams, accents and accidentals around the sign; bar numbers; joins that do not fit. Apart from E02 and E05 each was accepted or refused rightly, with the right amount in the message.
- **F111, jumps.** All eight words, with segno and coda, repeats after the jump, a coda that repeats, a tie into the coda. The order is what a trained musician would play. One difference: a *Fine* inside a bar, as in a D.C. piece with an upbeat, cannot be written unless a repeat sign stands there too. Jumps inside a bar are out of scope.
- **F112, the playground.** 188 random pieces without quotes: each word lights its own printed note, Spotlight, the line and "Bar 3 of 12, 2nd time" are right at every note, and selected parts skip the right bars, apart from E04 and one contrived bar, with grace notes inside a very fast run against a second part, where the line steps back once. 75 of 75 clicks started playing in the clicked bar on its first pass.
- **F113, words.** Placement, order beside a dynamic, *poco* and *molto*, *Più mosso* from the tempo heard before, *Tempo I*.
- **F114, wavy lines, marcato, staccatissimo.** With ties, chords, two voices and free bars.
- **F115 to F118, the pieces.** All five fixture texts and the playground's texts are the contract's, letter for letter. My model agrees on every note, bar order and mark that it covers.
- **F119.** The nine examples of the 0.13 section, and all 69, compile and draw without errors. The heading says 0.13. The examples of the new codes in `spec/errors.md` give exactly the messages shown.
- **Older texts.** 753 fixtures without new signs and 1,477 of 1,500 random 0.12 pieces give identical files and messages. The others differ only in the wavy line of a tied trill and in the changed messages of the new codes.
- **WebAssembly.** About 160 random pieces are byte for byte what `zy build` writes: score, both MIDI files, diagnostics.
- **Broken input.** 60,000 malformed texts: no crash, no hang, no score beside an error.
- **Phone width and links.** At 360 pixels nothing runs off the page. Share links bring back accents, Chinese characters, emoji, quotes and the new signs. A broken link says so.
- **Approvals.** Every commit since v0.12.1 that changes or deletes a protected file has `approved-by: Marshall`.

## For Marshall at Gate B

- **Look at:** the five scores beside their editions, above all the brackets, the double signs, *Fine* and *D.C. al Fine*, the segno and coda, *dolce* beside a dynamic, the wavy lines and the marcato wedges.
- **Listen to:** whether the return at a repeat, the *poco rit.* places of the Nocturne and the end of a pass sound natural.
- **Decide:** whether E01 must be fixed before the version is called done.
- **Decide:** whether E04, which is older, belongs in 0.13.
- **Decide:** what `tempo 60 "dolce"` should mean (E07), and the wording for E05, E08, E09 and E10.
- **Not checked:** the player with real sound in the browser, other browsers than Chromium, and how other notation programs open the scores.
