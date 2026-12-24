# Version 0.7 evaluation

2026-12-23, at commit 520d4f4. ./verify: 2302/2342, exit 1; the 40 failures are all layer 8, because port 4173 was in use. The same browser tests on port 4273: 44/44 passed. ./verify --selftest: PASS 11/11.

## Summary

The version is not done yet, but it is close. The core of grace notes holds: pitches, octaves, signs, both timings, chords, ties and piano staves were right on every ordinary input I tried, and the score and the MIDI agreed. Two major findings: any mistake in the note after a grace gives a second, false error (E01), and a valid 0.6 file with a chord named `grace` no longer compiles (E02). Findings: 0 blocking, 2 major, 6 minor, 3 notes. Nothing panicked and nothing gave E0000.

## How the checks were run

- `./verify`, plain, once. Every layer ran except layer 8. Playwright stopped with "http://127.0.0.1:4173/ is already used" (Marshall's server, left running). That gives 39 "did not run" failures and one for the port.
- Layer 8 separately: `sed 's/const port = 4173/const port = 4273/' playground/playwright.config.mjs > playground/tmp-port.config.mjs`, then in `playground/`, `npx playwright test --config=tmp-port.config.mjs --reporter=list`. 44 passed, P1 to P5 and P7 to P40 all among them. The temporary file is deleted. 2302 + 44 = 2346, the total `features.json` claims for F58.
- `./verify --selftest`, plain, after `./verify` had finished: 11/11.
- `python3 tools/protect.py range '17b6c5b^' HEAD`: exit 0.

No single plain `./verify` has been seen green on this machine at this commit, by me or in `progress.md`.

## Findings

### E01 · major · F53, F54 · Any mistake in the note after a grace adds a false E0320
**Input** (each is a whole file):
```
melody: acciaccatura { D4 } c4/1
```
```
melody: acciaccatura { D4 } C4/3
```
```
melody: acciaccatura { D4 } C4/1^3
```
Also with `H4/1`, `[H4]/1`, `dom/1`, `p/2`, and `appoggiatura { D4 } wobble`.
**Expected:** D10: "One error per mistake, no cascade". One error at the note: E0101, E0103 and E0208.
**Observed:** two errors each time. For the first input:
```
E0101 1:29 notes use capital letters (help: write C4)
E0320 1:9 a grace needs a note after it in the bar
```
The second error is false, since a note is written there. `grace_places` in `crates/zhiyin/src/syntax.rs` looks at the parsed items, and the broken note was dropped from them. When another good note follows (`acciaccatura { D4 } p C4/1`) there is one error.
**Kind:** code bug
**Suggested fixture:** `melody: acciaccatura { D4 } c4/1` expects only E0101 at 1:29; `melody: acciaccatura { D4 } C4/1^3` expects only E0208 at 1:33.

### E02 · major · F53 · A chord named `grace` worked in 0.6 and is now an error
**Input:**
```
let grace = [C4 E4]
melody: C4/2 grace
```
**Expected:** section 1: "The score and sound of everything written before 0.7 are unchanged". D1: the grace words are "contextual words, special only before `{`", and "`grace` alone is not a word of the language". `let grace` is accepted (`grace` is not a reserved word, R17), so its use must play the chord. A build of tag v0.6.7 compiles this file with no diagnostics.
**Observed:**
```
E0212 2:14 `grace` is not a word of zhiyin (help: write `acciaccatura { … }` …)
```
`melody: grace/1` with the same `let` still works, so only the form without a length breaks. `let acciaccatura = [C4 E4]` behaves the same way (E0212 "needs its notes in braces"), as does a name within two letters of either word. In `staff_line`, the grace words are tested before the names from `let`.
**Kind:** code bug
**Suggested fixture:** the input above, expecting C4 at 0 for 1/2, then C4 and E4 at 1/2 for 1/2.

### E03 · minor · F55 · `let ornaments` worked in 0.6 and is now E0118
**Input:**
```
let ornaments = [C4 E4]
melody: ornaments/1
```
**Expected:** section 1, as in E02. The contract lists only the eight dynamic words as newly reserved (D12), and the spec's first extension principle says new keywords are special only at the start of a statement, with the dynamic words "the exception". `progress.md` lists this as a choice beyond the contract. `QUESTIONS.md` has no approval for it.
**Observed:** E0118 1:5 "`ornaments` is a word of the language, so it cannot name a chord", and a second error, E0105 2:9, for the use. v0.6.7 compiles it. `part ornaments flute` still works.
**Kind:** contract contradiction, and a decision for Marshall (reserving it matches `tempo` and `time`)
**Suggested fixture:** the input above, with the result Marshall chooses.

### E04 · minor · F53 · A group with mixed lengths has beams that never begin or never end
**Input:**
```
melody: acciaccatura { D4/16 E4/8 } A4/1
```
```
melody: acciaccatura { D4/8 E4/16 F4/32 G4/8 } A4/1
```
**Expected:** D2 lets each pitch have its own length. D8: a group is beamed with "begin, continue, end, and number 2 for sixteenths and 3 for 32nds". Each beam number must begin and end; a sixteenth alone at its level takes a hook (`forward hook` or `backward hook`).
**Observed:** in the first, beam 2 is `begin` on D4 and never ends. In the second, beam 2 is `continue` on E4 and F4 and beam 3 is `continue` on F4, with no begin or end. The file passes the XSD, which does not check this. Verovio still draws it sensibly; I did not test other programs.
**Kind:** code bug
**Suggested fixture:** `acciaccatura { D4/16 E4/8 } A4/1`, with a snapshot in which D4 has beam 1 `begin` and beam 2 `forward hook`, and E4 has beam 1 `end`.

### E05 · minor · F53 · A capital letter in the word gives three errors, not "did you mean"
**Input:**
```
melody: Acciaccatura { D4 } C4/1
```
**Expected:** D1: a word one or two letters away is E0212 "did you mean …". `Acciaccatura` is one letter away. D10: no cascade.
**Observed:** E0104 1:9 "`Acciaccatura` is not a note", E0206 1:22 "`{` is not a note", E0207 1:27 "a line starts with a header item, …". The playground names the item "Acciaccatura" with a capital, so a tester may well type it. `acciaccaturä { D4 }` cascades in the same way.
**Kind:** code bug
**Suggested fixture:** the input above, expecting one E0212 at 1:9, help "did you mean `acciaccatura`?".

### E06 · minor · F57 · Fingering inside a chord is not recognised, and cascades
**Input:**
```
melody: [C4^1 E4^3]/1
```
**Expected:** section 2: "a fingering … in a bar says which version it arrives in"; D12 gives E0208 "fingering arrives in 0.8" at the `^`. The spec's own example of fingering on a chord is `[C4^1 E^3 G^5]/2`. D12 shows only the single-note form, so this is the general sentence in section 2 rather than an approved row.
**Observed:** E0206 "`C4^1` is not a note" (help: notes start with a capital letter), E0206 "`E4^3` is not a note", and E0112 "a chord needs at least one note". This is what 0.6 says too.
**Kind:** code bug
**Suggested fixture:** `melody: [C4^1 E4]/1` expects only E0208 at 1:12.

### E07 · minor · F53, F55 · A very large group makes notes that never stop
**Input:** `part fl flute`, then a line with 31 or more pitches in the braces before a 64th:
```
part fl flute
fl: acciaccatura { D4 E4 F4 (these three, eleven times) } C4/64 r/64 r/32 r/16 r/8 r/4 r/2
```
**Expected:** D6 rounds down to whole ticks. A 64th is 60 ticks, half is 30, and 30 ÷ 33 rounds to 0. The contract does not say what a length of 0 means, but the notes must not go on sounding through the rests.
**Observed:** no diagnostic. Each grace is written to the MIDI file as a note-off and then a note-on at the same tick, so it is never turned off. `zy play` sounds at a steady loudness of about 0.30 through all the rests to the end; with 3 graces the rests measure 0.0. With 30 graces it is right (1 tick each). With `ornaments modern` the same happens at 31 before a plain 64th, and by the same arithmetic at 16 when that note has already given half to its own graces.
**Kind:** code bug in a contract gap
**Suggested fixture:** the input above. Expected: a diagnostic, or at least 1 tick each, or no sound for them; Marshall's choice.

### E08 · minor · F53 · The spec's grammar has no grace notes
**Where:** `spec/grammar-and-core-ir.md`, "Syntactic grammar" and "Core IR".
**Expected:** section 6, "Changed expectations": the spec gains "the 0.7 grammar".
**Observed:** the EBNF gained `ornaments`, but `bar = { NOTE | REST | chord }` has no grace rule, and the `EventKind` listing has no `Grace` variant (it is described only in invariant 12). R19 to R22 do describe the syntax in words. `Chord`, `q` and `let` are missing from these listings too, from earlier versions.
**Kind:** spec gap
**Suggested fixture:** none; a spec edit.

### E09 · note · F53 · Layer 5 does not check beams, a group's slash or a short grace's printed length
I changed correct scores and ran `tools/oracle.py` on them. It caught a slash removed from a single grace, a slash added to an appoggiatura, and a missing sign. It did not catch, in 038b, all beams removed or a slash on both notes of the group; nor, in 038g, the grace printed as an eighth instead of a sixteenth. Only the approved snapshots hold these D8 rules, so a new fixture with a wrong snapshot would pass. E04 is an example of what this misses.
**Kind:** harness gap

### E10 · note · F55 · `ornaments` written twice is accepted
`ornaments modern` then `ornaments baroque` compiles with no message, and the last one wins. A repeated `tempo`, `time` or `title` is E0203 (contract 0.1). The 0.7 contract is silent, and `chord-symbols` repeated is also accepted since 0.6. The oracle disagrees with the compiler here: it reads any `ornaments modern` line as modern.
**Kind:** contract gap

### E11 · note · process · Some approvals are only in commit messages
Between Gate A and HEAD, protected files changed beyond section 6 and `QUESTIONS.md`:
- `fcdaeb7` and `0c5dfa7`: "Zhiyin" became "zhiyin" in the expected messages and snapshots of 003b, 011-E0305, 031e-E0305-piano, 011-E0208 and 038-E0212-spelling, and in text or comments of `tools/oracle.py`, `tools/verify.py` and the P13 test.
- `5ddea48`: P1 clears the editor first, because the page now opens with a tune. `fcdaeb7` also edits `header.spec.mjs`, a test added in 0.6.x.

I read each diff; none weakens a check. Both kinds of change cite Marshall's approval "in chat, 2026-12-23" in the commit message, which I cannot confirm from the repository. The contract still shows the old spelling in the 038-E0212-spelling and 011-E0208 rows.
All other protected changes are the ones section 6 or Q9 allows: 011-E0208, 031c's input, P7, the oracle's `<grace>` reading and timing, and the P1 to P40 list. The oracle's looser "no sound inside a rest" rule (F55) is not named in section 6, but D6 and 040c need it, and it allows only time that a grace borrowed.

## Checked and held

- **F53 acciaccaturas:** single graces and groups of 2, 3, 4 and 30; no spaces around the braces; tabs and CRLF; tempos 4, 60, 97, 173, 300 and 999 with the cap; before chords, `q`, `let` names and named chords with a bass; both piano hands at once; signs in keys, a sign lasting to the main note, reminders in the next bar, `q` and `let` after a grace sign; the chord name printed before the first grace; octaves carried in and out, lengths not. E0212, E0213, E0214, E0320 and E0321 at the right column, apart from E01 and E05. A tie across a barline or from one chord note into a grace is E0321.
- **F54 appoggiaturas:** before whole, double-dotted and tied notes, partly tied chords, and a note the barline cuts in two; dotted and double-dotted written lengths; a length as long as the written note is E0214 even when the note is tied on.
- **F55 ornaments:** after tied notes, a note tied into a chord, a rest, an omitted staff's whole-bar rest, a note with its own graces, and across blocks; several parts. E0119 for no value, a second word, a capital, a number and a string; E0201 after the music.
- **Agreement:** 750 random pieces (chords, ties, rests, keys, tempos, both styles), of which 484 compiled: music21 and mido gave the same notes, starts and lengths in all, and every score passed the XSD. The timing side of this comparison uses `tools/oracle.py`; I checked the listed cases by hand as well.
- **Core IR:** invariant 12 refuses a wrong order, a gap, swapped graces, a missing main note, a wrong time, and an appoggiatura in a group.
- **F56 leftovers:** every row of D11 with other roots, qualities and `let` definitions. A bass one octave higher (`[C1 maj bass E]`) still works.
- **F57 reserved words:** `let` at the top and in a key scope, parts for piano, violin and cello, dynamics in different places, `C4^3/1`, `C4/1 ^3`, `q^3`, `[C4 E4]/1^3`. `pf` and `F` are free.
- **F58 playground:** What's new matches the contract's text; "Try it"; a share link with Chinese text and a grace; a broken link; the last good score kept with one problem shown for E0208, E0212 and E0119; a 375-pixel screen with no sideways scroll; no console errors.
- **Regressions:** 766 inputs (every 0.6.7 fixture, 17 probes, 500 random lines) built with v0.6.7 and with HEAD, ignoring the change to lowercase zhiyin. 32 differ: E02, E03 and the changes the contract asks for.
- **WebAssembly:** 200 of my own inputs give the same bytes as `zy build`.

## For Marshall at Gate B

- **Decide:** E03 (is `ornaments` reserved as a chord name?), E07 (what should an impossibly large group do?), and E10 (should a repeated header be E0203?).
- **Confirm:** the lowercase spelling and the P1 change (E11).
- **Listen:** `ornaments baroque` and `modern` at ♩ = 60 and 180, and a group of four before a sixteenth.
- **Look:** 038l and 039g beside their editions, and `acciaccatura { D4/8 E4/16 F4/16 } A4/2`.
- **Small wording:** `acciaccatura { d4 }` says "`d4` cannot be a grace note", without the usual "write D4"; `{ D4/3 }` does not say that `/3` is the problem.
- The playground's heading still says 0.6, as planned until the version is set.

---

# Second evaluation (after the fixes)

2026-12-23, at commit 4ead435, against section 8 of the contract and Q10 to Q12. CI's plain `./verify` for this commit: PASS 2427/2427, selftest 11/11 (run 51506653605). Run here: `cargo test` passes, the eleven 043 fixtures pass one by one with `./verify --fixture`, `./verify --selftest` is 11/11, and the browser tests on port 4273 are 44/44 (temporary config as before, deleted). I did not repeat the full `./verify` here.

## Summary

Seven of the nine fixes hold: E01, E02, E03, E04, E05, E08 and E10 (E01 and E05 leave a small remainder each, F2 and F4). E07 is not fully fixed: eight graces, which section 8 allows, can still get no time and never stop sounding (F1). E06 is fixed for listed chords but not for a fingering on a named chord's bass or quality (F3). Findings: 0 blocking, 0 major, 4 minor, 1 note. The input in F1 is rare, but the result is a wrong sound with no message, so I would fix it before Gate B.

## Findings

### F1 · minor · E07 not fully fixed · Eight graces can still round to nothing and never stop
**Input:**
```
part fl flute
ornaments modern
fl: appoggiatura { D5/64.. } C5/32 acciaccatura { C4 D E F G A B C5 } E5/32 r/16 r/8 r/4 r/2
```
The same happens across a barline (`… appoggiatura { D5/64.. } C5/32 | acciaccatura { C4 D E F G A B C5 } E5/1`) and with `appoggiatura { D5/64. } C5/64..` before the group.
**Expected:** section 8 allows one to eight notes, and Q11 gives the reason for the limit: large groups "rounded to no time at all and never stopped sounding". `progress.md` claims "nothing can round to zero".
**Observed:** no diagnostic. The appoggiatura leaves C5 15 ticks. Half of that is 7, and 7 ÷ 8 rounds to 0. All eight graces are written as a note-off and then a note-on at one tick, and are never turned off. `zy play` is still at a steady loudness of about 0.05 in the rests, up to the end of the bar; with seven graces the rests fall to 0.0. The oracle gives the eight graces length 0.
**Extent:** I tried `baroque` and `modern`, every main note up to an eighth, with every shorter written appoggiatura, with eight graces of its own, or with none, and then a group of eight. 252 combinations compiled. Only those that leave the note before exactly 15 ticks failed, always with `modern` and all eight graces. Tied and barline-cut notes were right.
**Kind:** code bug
**Suggested fixture:** the input above. Expected: at least 1 tick for each grace (8 of C5's 15 ticks), or a diagnostic; D6's cap of half does not settle it, so it needs a decision.

### F2 · minor · E01 · A real E0320 is now hidden when an unreadable word is not the note
**Input:**
```
melody: C4/1 acciaccatura { D4 } !sym
```
```
melody: acciaccatura { D4 } p r/1
```
```
melody: acciaccatura { D4 } r/3
```
**Expected:** D5: a grace at the end of a bar or before a rest is E0320. These have two mistakes, so two errors. A mark or a dynamic is not a note, and `r/3` is plainly a rest.
**Observed:** only the first mistake is reported (E0116, E0208, E0103). E0320 appears once that is corrected. No score is ever produced from such an input, so nothing wrong gets through. E0320 is still reported at a barline, before a readable rest, before another grace and at the end of a line.
**Kind:** code bug (small)
**Suggested fixture:** `melody: acciaccatura { D4 } p r/1` expects E0208 at 1:29 and E0320 at 1:9.

### F3 · minor · E06 · Fingering on a named chord's bass or quality
**Input:** `melody: [C4 maj7 bass E^1]/1` and `melody: [C4 maj7^1]/1`
**Expected:** one E0208 at the `^` (section 2; R22: "`^` after a note, in a chord too").
**Observed:** the first gives E0208 at 1:24 and a false E0115 "`bass` needs a note after it". The second gives E0206 "`maj7^1` is not a note"; a quality is not a note, so R22 does not strictly cover it.
**Kind:** code bug
**Suggested fixture:** `melody: [C4 maj7 bass E^1]/1` expects only E0208 at 1:24.

### F4 · minor · E05 · `Grace { … }` and a digit in the word still cascade
**Input:** `melody: Grace { D4 } C4/1` and `melody: acciaccatura2 { D4 } C4/1`
**Expected:** one E0212, as for `grace { D4 }` and for a word one letter away (D1, D10).
**Observed:** three errors each: a "not a note" error, "`{` is not a note", and E0207. The second is a step back: at 520d4f4 the near-miss check accepted digits, so it gave one E0212.
**Kind:** code bug
**Suggested fixture:** `melody: Grace { D4 } C4/1` expects one E0212 at 1:9.

### F5 · note · E07 · The spec promises 1.1 for longer runs
R19 says a longer run is "for `run` in 1.1". Q11 records that version as "not yet confirmed". Marshall should confirm it or the spec should not name a version. The message itself names none.

## Each fix, as tested

- **E01 holds:** 12 kinds of broken note after a grace give no E0320 (wrong letter, lower case, length, fingering, dynamic, hidden rest, slur, empty and unclosed chords, unknown names). `[H4]/1` gives E0206 and E0112, as it does without a grace. See F2 for the opposite error.
- **E02 holds:** `grace`, `acciaccatura`, `appoggiatura` and `acciacatura` as `let` names: alone, with a length, a tie and `!sym`, after `|`, before `q`, after a grace, in a key scope (and E0319 outside it). `acciaccatura { D4 } acciaccatura` plays a grace and then the chord.
- **E03 holds (Q10):** one E0118 at the top and in a key scope, whether the use is bare, has a length, a tie or a mark, or follows a grace. `part ornaments flute` still works, with an `ornaments` line too.
- **E04 holds:** all 9,837 groupings of `/8`, `/16` and `/32` from 2 to 8 notes. Every beam number begins, continues and ends correctly, with hooks where a note stands alone at its level. The expected beams came from my own script.
- **E05 holds** for capitals and accented letters, also in a block and after a barline (see F4).
- **E06 holds** for listed chords: one E0208 per chord, also with a tie, for `^a`, and in a `let` (see F3).
- **E07:** nine notes is E0215 at the ninth, and twelve is one error (see F1).
- **E08 holds:** the grammar has `grace`, and `EventKind` has `Chord` and `Grace`.
- **E10 holds (Q12):** a second line is E0203, also when it repeats the same value; a wrong value is still E0119.
- **Regressions:** no existing fixture, snapshot, test or tool changed; the commit only adds 043 files there. Section 8 is an addition to the contract, and the commit is marked approved. Against 520d4f4, 735 inputs: 56 differ. I read all the named ones and most of the random ones, and each is a consequence of these fixes. Against v0.6.7, 766 inputs: 33 differ, all from changes the contract asks for; `let grace` is no longer among them. 250 new random pieces, 159 of which compiled, agree between score and MIDI and pass the XSD.
- **WebAssembly:** 125 of the new inputs give the same bytes as `zy build`.

E09 (the oracle does not check beams) and E11 (approvals only in commit messages) stay open as notes, as `progress.md` says.
