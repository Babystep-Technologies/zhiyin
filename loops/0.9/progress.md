# Version 0.9 progress

(2026-12-24) Contract drafted for Gate A; nothing built.

- **Verovio 6.4.1 spike** (throwaway): dynamics, `sfz`, hairpins, slurs, staccato, tenuto, portato, accents, fermatas on notes and rests, a tempo word with a metronome mark, *rit.* and *a tempo* all draw in the right place, and the test file passes the MusicXML 4.0 schema. Without a side in the file, Verovio puts dots, lines and accents by the note head and slurs on the usual side. A dashed line after *rit.* draws as one stray dash, so D14 leaves it out.
- **Loudness, measured** with our SoundFont on C4 (decibels, from 50 to 150 ms after the note starts): 30 is -51.6, 40 -46.6, 52 -42.6, 66 -38.7, 80 -35.4, 96 -32.9, 112 -30.9, 127 -29.0. The usual 16 and 33 are -63.3 and -49.9. A note at 30 is below the listening check's fixed floor (0.003), hence the change to `tools/verify.py`.
- **Real music:** Clara Schumann Op. 1 No. 1 (051g) and Robert Schumann, *Dichterliebe* No. 2 (051h) come from the music21 corpus.
- Spotlight's timeline and the ornaments' speed both assume one tempo for the whole piece; hence D16 and the `zy-wasm` tests.

## Gate A · 2026-12-24 · Marshall approved the 0.9 contract

"approve". Q10 (a dynamic for one hand only) is open and must be answered before F66. Implementation starts with F65.

## F65 · 2026-12-24 · marks on one note

`'`, `-`, `-'`, `!accent` and `!sfz` on notes, chords, named chords, `q` and `let` names: read in `syntax.rs`, checked against ties in `resolve.rs`, kept as `marks` on the Core IR event (invariant 15), printed as articulations, heard as length and loudness. `tools/oracle.py` works out both from the printed score on its own; `expected.loudness` is a new check (`5-loudness`).

- **A `-` is a mark only where the end of the word, another mark, `~`, `/` or `)` follows**, so `a-tempo`, `min7-5` and `^4-5` read as before.
- **Fixtures written to the contract** all pass, and three approved expectations changed as section 6 lists: `031c-E0208-mark`, `042-E0208-caret`, and the same help in `evaluation_0_8.rs`.
- **More than the fixtures:** 76 further valid pieces (58 of them random: ties, graces in both styles, ornaments, chords, three tempos) give the same notes, lengths and loudness when read from the score and from the MIDI file.
- **Found on the way and fixed:** a mark on a grace note compiled silently (now E0213); a very short last note of a tie whose time grace notes had taken could have been lengthened by its dot.
- **`000-harness-broken-loudness`** uses `p` and `f`, which arrive with F66, so until then it is caught because the text does not compile. The loudness check itself was tried by hand with a wrong number in a copy of 048c: `5-loudness` failed for the score and for the MIDI file. F66 must confirm that the selftest is caught by `5-loudness`.
- **Q11** (new, not blocking): `-` on the first note of a tie and `'` on its last; D3 and invariant 15 disagree. The invariant is kept: E0216.

**Evidence:** CI `verify` PASS 3818/3818 at 5601e23; selftest 13/13; the 61 browser tests pass.

## Q10 and Q11 answered · 2026-12-24

Q10: `p:rh` and `p:lh` (D5); 049i, 050g and two E0219 rows are proposed in the contract for F66 and F67. Q11: the error stays; new fixture 048-E0216-tie, which passed as it was built.

## F66 · 2026-12-24 · dynamics

The eight words set the loudness of a part from the note they stand before; `p:rh` and `p:lh` set one hand (Q10). They are kept beside the bar's items in `syntax.rs` (`StaffLine::dynamics`), so carrying, bar lengths and barline splits did not change. `Staff.dynamics` in the Core IR (invariant 16) says what is written; `Part::level_at` says which one holds on a staff. The oracle reads the loudness from where each word is printed; `expected.directions` is a new check (`5-directions`).

- **`000-harness-broken-loudness` is now caught by `5-loudness` and nothing else**, as F65 asked to confirm.
- **More than the fixtures:** 61 random pieces (most with two hands and a violin, marks, ties, graces in both styles) sound the same from the score and from the MIDI file.
- **Seen in Verovio:** a plain dynamic written in the left hand while the right holds a note prints between the staves at the right moment.
- **Listening check:** a note softer than `mf` may be quieter by the square of its loudness number; `ppp` measured 16 decibels below `mf`, and the rule gives 17.
- **Q12** (new, not blocking): a dynamic before a tied note is an error. **Q13** (new, blocking the last fixture): P40 asks for a word the approved message no longer has.

**F66 closed:** Marshall approved Q12 and Q13; `let f` has its new message and P40 its new word.

## F67 · 2026-12-24 · hairpins

`cresc { }` and `dim { }`, for both hands or one. `Staff.hairpins` in the Core IR (invariant 17) says what is written; `Part::loudness_at` says how loud a staff is at any place, and replaces `level_at`. The oracle works the same out from where the wedges and words are printed.

- **Found by random pieces and fixed:** braces that closed between grace notes and their note gave an internal error (E0000); now E0220.
- **Seen in Verovio:** one hairpin between the staves; two different ones above the right hand and below the left.
- **Q14** (new, not blocking): a dynamic inside the braces, after the last `}`, and two hairpins at once.

**Evidence (F66 and F67):** CI `verify` PASS 4488/4488 at cf76d71; selftest 13/13; the 61 browser tests pass.

## F68 · 2026-12-24 · slurs, and the dynamic after a last hairpin (Q14)

`( )` over notes, barlines and blocks. The parentheses are tokens of their own; the resolver joins them across lines. `Staff.slurs` (invariant 18) names the two events of each. The oracle reads the slurs from the page and works out the lift, the softer second note and the dots under a slur by itself. `dim { … } pp` may now end a line.

- **Found by looking at the page, not by the checks:** with a slur in each hand of a piano, both were number 1, and the engraver joined the left hand's start to the right hand's end. Each hand has its own number now. The oracle failed to see it, so it now follows slurs by their number; new fixture `051i-both-hands`, which that check fails with the old numbering.
- **Also seen there:** a `pp` at the very end was drawn after the last barline. It and the hairpin's end now have a MusicXML `<offset>` of a sixteenth, which moves the drawing and not the sound.
- **`C5/4( D E F)`,** the way LilyPond writes a slur, is an error and not a slur from D. Slurs that start or end on grace notes are errors too: a slur from a grace note is in the list of later things.
- **A tenuto on the first of several tied notes** counts for the end of the slur: no lift.
- **More than the fixtures:** 467 random pieces with slurs, marks, ties, graces, dynamics and hairpins sound the same from the score and from the MIDI file.

**Evidence:** full local `./verify` (rendering and browser tests included) PASS 4659/4659 at 9b30467; selftest 13/13. CI did not run: the account reached its GitHub Actions limit. Marshall, 2026-12-24: skip the CI run and run the full verify locally. Commits say `[skip ci]` until that changes. The local run needs port 4173 free.

**Later the same day:** Marshall made the repository public, so CI runs again. Run again for 9b30467, it gave PASS 4659/4659 and selftest 13/13. No more `[skip ci]`.

## F69 · 2026-12-24 · tempo marks, and a new tempo inside the piece

`tempo 4=112 "Allegretto"`, `tempo "Andante"` and `C5/2 tempo 60 D`. `Piece.tempo` is an exact number; `tempo_mark` and `tempo_changes` are new (invariant 19). The MIDI file has one tempo event for each change, the timeline of `zy-wasm` lists the tempos with their seconds, and Spotlight follows them (new browser test). A new file, `expected.tempo`, says when each note starts in seconds; the oracle works the seconds out from the page and from the MIDI file separately (layer `5-tempo`).

- **Decided here, because the contract does not say:** `tempo 112 "Allegretto"` is an error (write `tempo 4=112 "Allegretto"`); a tempo written before the first note is the piece's tempo, and an error if the header has one too; a new tempo may stand before a note a tie holds; every tempo is 4 to 999 quarters a minute, as before; grace notes played before the beat keep the old tempo.
- **Found with random pieces:** a tempo in the middle of a note the top staff holds. Moving there with `<backup>` made the engraver draw the mark above the wrong instrument and music21 misplace grace notes. It is now written before the held note with an `<offset>`.
- **More than the fixtures:** 413 random pieces with tempo changes have the same notes and seconds from the score and from the MIDI file.
- **For F70:** `000-harness-broken-tempo` uses `rit` and `a-tempo`, which are still errors, so other layers catch it too. Once `rit` works, confirm that `5-tempo` alone catches it. Until then the proof is by hand: 052d with the seconds of a constant tempo is caught by `5-tempo` alone.
- **The listening check** in `tools/verify.py` takes its moments from all the tempos of the score (Q15, approved by Marshall).

**Evidence (F69):** CI verify PASS 5189/5189 at 4fd8593; selftest 14/14.

## F70 · 2026-12-24 · `rit { }`, `accel { }` and `a-tempo`

Three new kinds of `TempoChange`. The Core IR stores where a `rit` ends, not where it arrives; `Piece::stretches` works that out, with the curve (Friberg and Sundberg, q = 3), for the MIDI file, the grace notes, the ornaments and Spotlight. The curve uses only the four basic operations, so WebAssembly gives the same bytes. The oracle reads *rit.* from the page and works the curve out by itself.

- **Where a `rit` ends is not printed,** so the score has a `<sound tempo>` there, which shows nothing. Other programs read the arrived tempo from it.
- **Decided here, because the contract does not say:** `a-tempo` at the start of the piece is an error (E0219), and may stand before a note a tie holds, as `tempo` may; a `tempo` or `a-tempo` inside the braces is an error; `tempo 60 rit { … }` starts from the new tempo; `rit.`, `rall` and `ritardando` are errors that say `rit`; a `tempo` right after a `rit` that is not slower starts suddenly, and the `rit` still goes to two thirds. The tempo it arrives at is rounded to a hundredth and stays within 4 to 999, however many follow each other.
- **Seen on the page:** *a tempo* was bold, because the engraver makes every mark with a tempo bold. The weight is now written.
- **`000-harness-broken-tempo`** is now caught by `5-tempo` alone, as F69 asked to confirm.
- **More than the fixtures:** 541 random pieces with `rit`, `accel` and `a-tempo` have the same notes from the score and the MIDI file, and the same seconds at every thirty-second note, to 9 millionths of a second. Between them the MIDI file, whose tempo is steady there, is at most 11 thousandths away.

**Evidence (F70):** CI verify PASS 5260/5260 at db67607; selftest 14/14.

## F71 · 2026-12-25 · `!fermata`

On a note, chord or rest. `Mark::Fermata` and `Rest.marks` are new in the Core IR (D13). The MIDI writer works out the holds: a slower stretch of the tempo track from the last note that starts under the fermata to its end. The oracle finds them from the printed fermatas by itself.

- **Quick notes keep their speed.** The contract says so for a trill. A grace note, mordent, turn or the lift of a slur would have been stretched with the held note, up to 30 times, so they take fewer ticks there too (fixture `054f`).
- **A limit of MIDI:** a tempo cannot be slower than about 3.6 quarters a minute. When the last note under a fermata is very short, there is no room for the whole wait: a 64th at 60 waits 0.99 seconds, not 2 (fixture `054g`).
- **Decided here, because the contract does not say:** on a tied note the last written note is doubled, as staccato halves only that one; the longest of several fermatas that end together counts; `R!fermata` works too; an appoggiatura under a fermata comes first and its note then waits.
- **Found with random pieces:** a hold factor exactly between two ten-thousandths was rounded up by the compiler and to even by the oracle. Both now round it up.
- **More than the fixtures:** 550 random pieces with fermatas have the same notes from the score and the MIDI file, and the same seconds at every thirty-second note, to 9 millionths of a second.

**Evidence (F71):** CI verify PASS 5356/5356 at d02ceed; selftest 14/14.

## F72 · 2026-12-25 · All syntax for 0.9, and browser tests P47 to P53

The 0.9 section with its six items, word for word from the contract, above 0.8. `expression.spec.mjs` has P47 to P53; P7 asks for the six topics; `tools/verify.py` requires P1 to P5 and P7 to P53.

- **Only the playground's text changed:** P48 to P50, P52 and P53 passed at once, on what F65 to F71 built. P7 and P47 failed until the section was there.
- **P51** checks the time in the MIDI file and in the rendered sound: the last note is heard starting at 4.368 seconds. The rendered sound is one second longer than the score, as in P4, so that the last note can die away.
- **P52** holds the player's clock at 4.2 and 4.5 seconds, as the earlier Spotlight tests do.
- **The version** shown on the page is still 0.8; it changes at Gate B.
- **An older Spotlight test** expected a light to go out when a short note stops sounding; D16 keeps it lit until the next note. The test now reads the sound without the signs that shorten a note (Q16, approved by Marshall).

**Evidence (F72):** CI verify PASS 5363/5363 at 8c4afcc; selftest 14/14.

## 2026-12-25 · the evaluation's findings, fixed

`EVALUATION.md` has 1 blocker, 2 major, 5 minor findings and 3 notes. Marshall approved Q17 to Q20 and asked for all the fixes.

- **E01:** the mark reader looked at a place inside a character. A test now puts characters outside ASCII at every place of a piece that uses everything in 0.9.
- **E02 (Q17):** a dynamic and the `sfz` of the same note are one `<dynamics>`, side by side (055d). It prints *fsfz*: any space between them pushes the `sfz` under the next note.
- **E03, E04:** one error for a forgotten brace, `cresc.`, a second tenuto on a tie, a hairpin inside grace braces, `tempo Andante`, `tempo: 60`, `(pC5/1)`, and a slur whose other end is in a block with the wrong number of bars. Also `rit { }` inside a chord's brackets, which gave five.
- **E05 (Q19):** the lift of a slur is at most 1/8 of a second in real time, over tempo changes and holds (055a, 055b), in the compiler and in the oracle, each by its own way. With the old compiler, the new oracle reports the old lifts.
- **E06:** `C5/4'.` is E0216, and so is `C'5/4`, which the evaluation did not list.
- **E07 (Q18):** `tempo` and `a-tempo` may stand between the `}` of a `rit` or `accel` and the barline (055c).
- **E08:** the spec has `Fermata`, a rest's `marks`, and E0205 for a tempo out of range.
- **E11:** `sfz C5/1`, `C5/1 fermata`, `pppp` and `C5/1^3-` say what to write.
- **Found while looking at the page:** in the playground every hairpin was a filled wedge, because the colour rule of the page filled it. The score file was right. Fixed, with a browser test.
- **More than the fixtures:** 463 random pieces have the same notes, loudness and seconds from the score and the MIDI file. No approved fixture, snapshot or existing test changed.

**Evidence (evaluation fixes):** CI verify PASS 5414/5414 at 1e341e0; selftest 14/14. `VERIFY.md` is written for Gate B.

## Gate B · 2026-12-25 · Marshall approved 0.9

Marshall approved 0.9 in the conversation ("approve 0.9, set the version to 0.9.0"), after `VERIFY.md` was given to them and a local playground was started for the check. The limits in `VERIFY.md` section 4 stay. Version set to 0.9.0 (Cargo.toml, playground heading; the playground builds to `/v0.9/`). No tag: `v0.9.0` publishes the playground and is made only when Marshall asks.

**0.9.0 passes:** CI's plain `./verify` at `9f9c687`, PASS 5414/5414, selftest 14/14.

## Published · 2026-12-25

Marshall asked for the tag and the publish ("yes, tag v0.9.0 and publish it"). `v0.9.0` is on `9f9c687`, and the deploy succeeded. Checked live: playground.zhiyin-lang.org opens `/v0.9/`; 16 browser tests (expression, the evaluation's, Spotlight with tempo changes, playback and share links) pass against the live page; `/v0.8/`, `/v0.7/`, `/v0.6/` and `/v0.3/` still open.
