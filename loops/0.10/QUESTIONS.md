# Questions for Marshall, version 0.10

Each question has a recommendation, and the draft contract assumes it.

## Q1 · 2026-12-25 · Gate A · what `E4` means on a guitar

Guitar music sounds an octave lower than it is printed. **Recommendation:** `E4` is the note you hear, the open top string, as for every other instrument. The clef with the small 8 puts it in the top space, where a guitarist reads it. So one melody can move from violin to guitar without changing a letter, and the homepage's "Greensleeves" already works this way.

The alternative is the note a guitarist reads, `E5` for the same string. Someone copying from a guitar book would then copy letter by letter, but `E5` would sound different on two instruments.

Some guitar music prints a plain treble clef and leaves the octave unsaid. Ours prints the 8, which says it.

## Q2 · 2026-12-25 · Gate A · are the rules on for every piece?

**First recommendation:** yes, with one line in the text, `perform plain`, that turns them all off.

**Marshall, 2026-12-25:** "One main thesis for zhiyin is to generate human like sounds, would `perform plain` contradict that thesis?" and then "yes, take `perform plain` out and update the draft".

**Answer:** the rules are on for every piece, and nothing in the language turns them off. A `.zy` file describes the music; hearing it as a machine would play it is a wish of tools. So the written sound stays as a second file, which our tests use and `zy piece.zy --written` gives to other music software. Strengths for each rule, 0 included, can come with the `perform` settings in 1.6. The approved sound files do not change.

## Q3 · 2026-12-25 · Gate A · how big is the gap between plain notes?

**Recommendation:** an eighth of the note, at most 1/16 of a second. That is half of what the end of a slur gets, so a slur is now heard along its whole length and not only at its end. I found no published number for plain notes, so this one is for your ear: `minuet-plain` and `minuet-gap` (see "Listening").

## Q4 · 2026-12-25 · Gate A · how strong is "high notes louder"?

The published rule is 3 decibels an octave. **Recommendation:** about 1, one step of MIDI loudness for every two semitones. The published strength was made for one melody line. On a piano, with hands two octaves apart, it would add about 6 decibels between them, more than a whole dynamic word, on top of the softer left hand.

## Q5 · 2026-12-25 · Gate A · melody lead: louder, or also earlier?

Pianists play the melody louder, and it also sounds up to about 30 thousandths of a second early. Research puts most of that head start down to the loudness itself: a key struck harder reaches the string sooner. **Recommendation:** only the loudness, by playing the left hand 8 steps softer, half a dynamic word. It is what the white paper says ("right hand slightly louder"), and every note keeps its place, so Spotlight and the checks stay exact.

It steps aside when you write different dynamics for the two hands, and in bars where the right hand is silent. In the Invention, where both hands have the tune, the left is still a little under; `p:lh`-style dynamics set it as you like.

## Q6 · 2026-12-25 · Gate A · duration contrast at the published strength, or double?

In bar 1 of the Minuet the quarter note becomes 3 percent longer and the eighths 2 percent shorter. That is just about what listeners can notice. **Recommendation:** the published strength, because the rule should be felt and not heard, and because too much makes even eighths limp. Double is 7 and 3 percent: compare `minuet-contrast` with `minuet-contrast2`.

## Q7 · 2026-12-25 · Gate A · when does a piece slow down at its end?

**Recommendation:** in a piece of 8 bars or more, over the next-to-last bar, to three quarters of the tempo. A written *rit.* goes to two thirds, so this one is gentler. Short snippets, which is most of what people type in the playground, never slow down. If you write any tempo word or fermata in the last two bars, your ending is the one that plays. A piece meant to loop stays steady if a tempo stands in its last two bars, such as `a-tempo` before the last bar. That also prints *a tempo*; there is no silent way until the settings of 1.6.

## Q8 · 2026-12-25 · Gate A · one version, or two?

**Recommendation:** one, as planned, in 9 features. The guitar (F73) and `ff | p` (F74) stand alone and come first. If you want the guitar live soon, it could go out alone as 0.10 and the performance as 0.11. If time runs short, the rules can be dropped from the end of the list, one at a time.

## Q9 · 2026-12-25 · Gate A · the release dry run

The plan puts a private dry run of the release pipeline (`dist`: programs and installers for macOS, Linux and Windows) at 0.10. The repository is public now, so a dry run would be visible, and it changes the workflow files rather than the language. **Recommendation:** leave it out of this contract and make it a step of its own between 0.10 and 1.0.

**Answer to Q1 and Q3 to Q9 (Marshall, 2026-12-25):** "approve all recommendations, start with the guitar".

## Listening

A throwaway prototype of the five rules, played with our own SoundFont. The files are only on Marshall's computer, in `/tmp/spike10/wav`, not in the repository: `minuet-plain` and `minuet-all` (all rules), one file for each rule alone (`gap`, `high`, `balance`, `contrast`, `ritard`), `minuet-contrast2`, and `plain` and `all` for `greensleeves` and `invention`.

## Q10 · 2026-12-25 · F74 · the oracle must read a sign that is drawn earlier than it sounds

`057a` to `057c` expect the end of the hairpin and its `ff` a little before the barline (13/16), where they are drawn. In the sound the hairpin still ends at the barline. Until now `tools/oracle.py` knew one place for each sign. Section 6 lists what changes in the oracle, and this is not on the list, though the approved fixtures cannot pass without it.

**The change:** the oracle reads both places: the drawn one for `expected.directions`, the sounding one to work out how loud each note is. It also reads the first of two dynamics as the place where the hairpin arrives. No check is removed or made looser, and no older fixture or snapshot changes.

**Recommendation:** approve it. Everything else in F74 is done and waits for this.

**Answer (Marshall, 2026-12-25):** "approve the oracle change, finish F74".

## Q11 · 2026-12-25 · F75 · two more check scripts must know the performance

Section 6 lists `tools/oracle.py` and `tools/verify.py` as the tools that change. Two small scripts they run need a change too:

- `tools/wasm_check.mjs` compares the playground's compiler with `zy`, byte for byte. It would also compare `performance.mid`. Nothing is removed.
- `tools/synth_check.mjs` compares the sound `zy play` makes with the sound the playground makes. `zy play` now plays the performance (D4), so the script must read `performance.mid` instead of `score.mid`. The comparison is as strict as before.

**Recommendation:** approve both. Everything else in F75 is done and waits for this.

**Answer (Marshall, 2026-12-25):** "double the gap, and approve the two check scripts".

## Q12 · 2026-12-25 · F75 · the gap is too small to hear on the piano

Marshall played `melody: C5/4 D E F | (C5/4 D E F) | G5/1` and heard no difference between the two bars. Measured in the sound: just before each new note the plain bar was only about 4 decibels quieter than the slurred one, because the piano goes on ringing. With a gap twice as long it is about 7.

**Answer (Marshall, 2026-12-25):** "double the gap, and approve the two check scripts". D6 is now a quarter of the note, at most 1/8 of a second (Revision 1 of the contract).

## Q13 · 2026-12-25 · F79 · one Spotlight test must look at the performance's clock

`playground/tests/spotlight.spec.mjs`, "in every tune and example, what lights up is what the sound file plays", takes its moments from the written sound. Spotlight follows the performance (D15), and "Für Elise" has 9 bars, so it now slows down at the end and the test looks too early. Section 6 lets such tests read the written sound instead, but then this one would no longer check what the page plays.

**The change:** the test compares the same notes in the same tunes and examples, and looks at each moment when the performance gets there. It works that out from the two MIDI files, not from Spotlight's own times. With Spotlight put on the written tempos on purpose, the changed test fails, as it should.

**Recommendation:** approve it. Everything else in F79 is done and waits for this.

**Answer (Marshall, 2026-12-25):** "approve the Spotlight test change, finish F79".

# From the evaluation (EVALUATION.md)

E01, E04 and E08 are faults of the playground with no rule to decide: they are fixed, with tests in `playground/tests/evaluation-0-10.spec.mjs`.

## Q14 · 2026-12-25 · E02 · two dynamics after a very short last note

A dynamic at the end of a hairpin stands three quarters of the last note before the barline (D3). When that note is a 1/32 or 1/64, this is too little room: `melody: p cresc { C5/2 D/4 E/8 F/16 G/32 F } fff | ppp G5/1` prints `fffppp`. After a sixteenth or longer the two are apart.

**Recommendation:** never closer to the barline than after a sixteenth (3/64 of a whole note), with a fixture and a browser test. Only the place of the sign changes, not the sound.

**Answer (Marshall, 2026-12-25):** "approve other suggestions". Revision 2 of the contract.

## Q15 · 2026-12-25 · E03 · `zy build piece.zy`

`spec/cli.md` says it is the same as `zy piece.zy`; it prints the usage text instead. Only `zy build <input> --out <dir>` exists.

**Recommendation:** build it, with a test that both commands write the same files.

**Answer (Marshall, 2026-12-25):** "move it to 1.3". Only the row in `spec/cli.md` changes; `zy piece.zy` does the same today.

## Q16 · 2026-12-25 · E05 · the gap of a note that shares its time with grace notes

D6 takes a quarter of the "last written length". In `melody: appoggiatura { D4/8 } C4/4 C r/2` the first C is written as a quarter and sounds for an eighth; its gap is a quarter of that eighth.

**Recommendation:** keep it, since a gap follows from how long the note sounds, and say so in the spec.

**Answer (Marshall, 2026-12-25):** "approve other suggestions". Revision 2 of the contract.

## Q17 · 2026-12-25 · E06 · a `rit` that ends just before the last two bars

`melody: C4/1 | C | C | C | C | rit { C } | C | C`: the `rit` goes from 120 to 80, then the final ritard from 80 to 60. D10 leaves the ending alone only when the writer changes the tempo inside the last two bars.

**Recommendation:** a `rit` or `accel` that ends exactly where the last two bars begin also counts as the writer's own ending, so there is no second slowing. One that ends earlier changes nothing. This needs a new fixture, and the oracle has the same rule.

**Answer (Marshall, 2026-12-25):** "approve other suggestions". Revision 2 of the contract.

## Q18 · 2026-12-25 · E07 · the slowest tempos

A MIDI file cannot be slower than about 4 quarter notes a minute, so at `tempo 4` and `tempo 5` the final ritard cannot reach three quarters.

**Recommendation:** one sentence in the spec; nothing else changes.

**Answer (Marshall, 2026-12-25):** "approve other suggestions". Revision 2 of the contract.

## Q19 · 2026-12-25 · Q14 again · the widest dynamics still touch after a sixteenth or an eighth

Q14 said that after a sixteenth or longer the two dynamics are apart. That is wrong for the widest signs. Measured in the playground, in pixels between the two (below 0 they overlap), by the smallest distance to the barline:

| Pair, last note | 3/64 (Q14) | 3/32 | 1/8 |
| --- | --- | --- | --- |
| `fff \| ppp`, 1/32 | 6 | 17 | 23 |
| `fff \| ppp`, 1/16 | -5 | 1 to 4 | 5 to 10 |
| `fff \| ppp`, 1/8 | -2 | -2 | 2 |
| `ff \| p`, 1/16 | 1 | 7 to 10 | 11 to 16 |
| `ff \| p`, 1/8 | 4 | 4 | 8 |

**Recommendation:** at least 1/8 of a whole note, and at most a dotted eighth as before. Then no pair overlaps. The approved example `057c` moves from 29/32 to 7/8, and `057d` from 61/64 to 7/8. Only the printed place changes.

**Answer (Marshall, 2026-12-25):** "approve Q19".

## Q20 · 2026-12-26 · release dry run · the licence

The repository has no licence, so nobody has permission to reuse the code, and the packages carry none. The plan says "MIT or Apache-2.0" and to choose. RustySynth and other libraries inside `zy` are MIT, which also asks that their licence text travels with the program; `NOTICE` names RustySynth but does not hold the text. **Recommendation:** MIT OR Apache-2.0, the usual pair for Rust, and a file with the libraries' licence texts in every package.

**Answer:** "use MIT" (Marshall, 2026-12-26). MIT alone. `LICENSE` names "The zhiyin authors"; the libraries' texts are in `THIRD-PARTY-LICENSES.txt`, written by `tools/licences.py`.

## Q21 · 2026-12-26 · release dry run · the package name

The files are called `zy-cli-installer.sh` and so on, and Homebrew would say `zy-cli`, because `dist` uses the name of the crate. The plan says `zhiyin`, which today is the name of the compiler library's crate. **Recommendation:** give the name `zhiyin` to the command's crate and rename the library's crate, keeping `zhiyin::compile` as it is in the code.

**Answer:** "accept all recommendations" (Marshall, 2026-12-26). The command's package is `zhiyin`, the library's is `zhiyin-compiler`; the folders and `zhiyin::compile` keep their names.

## Q22 · 2026-12-26 · release dry run · commands missing before 1.0

`zy --version`, `zy help` and `zy check piece.zy` are in `spec/cli.md` for 0.x and do not exist. **Recommendation:** build these three before 1.0; people who install a program need the first two.

**Answer:** "accept all recommendations" (Marshall, 2026-12-26). All three are built.

## Q23 · 2026-12-26 · release dry run · testing Windows

The Windows program was built but never run. **Recommendation:** a step in the dry run that runs the installer and the fixtures on GitHub's Windows machine. It changes a workflow file, so it needs approval.

**Answer:** "accept all recommendations" (Marshall, 2026-12-26). `.github/workflows/test-packages.yml`; a real release waits for it.
