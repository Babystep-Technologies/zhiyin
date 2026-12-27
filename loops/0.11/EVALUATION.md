# Version 0.11 evaluation

2026-12-27, at commit b2f7311. `./verify`: PASS 8352/8352, run here with rendering and browser tests (161 seconds). `./verify --selftest`: PASS 17/17.

## Summary

The language side of 0.11 holds: I found no wrong beam, barline, note, dynamic or message, and both pieces agree with the contract in score and sound. The faults are in the player (F91). Three break a sentence of D9 in ordinary use: a tied note is cut short when its first half is selected (E01), the line runs late after small notes (E02), and Escape does not clear a part selected in the source (E03). I would not call F91 done until these are fixed or accepted by Marshall. Findings: 0 blockers, 3 major, 4 minor, 4 notes.

| Finding | Severity | What it is | New in 0.11? |
| --- | --- | --- | --- |
| E01 | major | Selecting the first half of a tied note cuts its sound | Yes |
| E02 | major | After two or more small notes, or a long one, the line reaches the main note much too late | Yes |
| E03 | major | Escape does not clear a part selected in the source | Yes |
| E04 | minor | While the text has an error, Resume, a place and the slider all play from the beginning | Yes |
| E05 | minor | Page Down does not put Follow aside after a click on Play | Yes |
| E06 | minor | The next tune, chosen while the sounds load, is shown while the old one plays | Older |
| E07 | minor | Two explanations in `spec/errors.md` are not true of all their messages | Yes |
| E08 | note | With Highlight off, a rectangle in the score does nothing | Yes |
| E09 | note | A click on a word in the source turns Follow off | Yes |
| E10 | note | The slider at its very end leaves nothing to play | Yes |
| E11 | note | What the tests do not see | Yes |

## How the checks were run

- My own models of the beam rules (D1, Q9), the final barline, and the dynamics and hairpins (R26, R27), written in Python from the text of the contract and spec. They work from the piece I generated, not from the compiler's code or `tools/oracle.py`.
- My own reader for the text of the two pieces, compared with the MusicXML and with the MIDI file read by mido.
- The playground in headless Chromium, on the preview at port 4174. Most player checks hold the player's clock and record what is sent to be played. Those marked "heard" use real playback.
- Every finding below was reproduced. Scripts are in `/tmp/eval011`.

## Findings

### E01 · major · F91 · Selecting the first half of a tied note cuts its sound
**Input:** `tempo 60` ⏎ `melody: C4/2 D~ | D/2 E`. Select `D~` in the source and press Play part.
**Expected:** the D sounds for a whole note, from second 2 to about 6. D9, rule 3: "A tied note sounds whole."
**Observed:** the player is told to stop at second 4. The D is in the file until 5.875, but the sound fades out two seconds early. Heard with a flute too: `C5/2~ C5/2` with only `C5/2~` selected is silent after 2 seconds; with both words selected it lasts 4.
**More cases:** a tied chord does the same (`[C4 E4]/2~ [C4 E4]/2`, first chord selected). In 300 random selections from 60 pieces, the notes were always the right ones, but 38 parts ended before their last note did. Selecting the second half is right.
**Cause:** `#choose` in `transport.mjs` takes the end of the selected words. The start is corrected for ties (`early`); the end is not.
**Kind:** code bug.
**Suggested test:** the input above; `to` must be 6.

### E02 · major · F91 · After small notes the line reaches the main note much too late
**Input:** `tempo 60` ⏎ `melody: C5/4 acciaccatura { D5 E5 } C5/2.`. Press Play.
**Expected:** at second 1 the line is at the dotted half note, which starts there. D9, rule 1: "A line over the score shows the place"; P66: "On the note that sounds, between two notes in between".
**Observed:** the note stands at x = 711. At second 1.01 the line is at 692, at 1.5 at 698, at 2 at 705. It arrives near second 2.4, almost a beat and a half late.
**More cases:**

| Before the main note | Note at x | Line at second 1.01 | Line at second 2.25 |
| --- | --- | --- | --- |
| two small notes | 711 | 692 | 708 |
| four small notes | 730 | 700 | 725 |
| an appoggiatura, before `C5/2` | 707 | 693 | 718 |
| one small note | 707 | 707 | 729 |

`ornaments modern` is the same. With another staff the line can also go backwards: `time 5/8`, `part a flute`, `part b cello`, `a: C5/8 acciaccatura { C5 F5 } [C5 E5]/2`, `b: C3/4~ C3/8 [C3 E3]/8.. E3/32` gives x = 716 at second 1, then 698 at second 1.5, where the cello's note stands at 715. In 60 random pieces the line went back twice in 3,138 places. The dashed line uses the same positions, so it should stand beside a clicked note of this kind too; I did not measure that.
**Cause:** Verovio's time list starts the main note late, after its small notes. `printedNotes` in `spotlight.mjs` corrects this; `#measure` in `transport.mjs` uses the raw times.
**Kind:** code bug.
**Suggested test:** the first input; at second 1 the line is within 2 pixels of the main note.

### E03 · major · F91 · Escape does not clear a part selected in the source
**Input:** `melody: C4/4 D E F`. Select `D E` in the source, press Escape. The same with the focus on Play.
**Expected:** the whole piece plays next. D9, rule 3: "Selected words, or a rectangle in the score, are the part … 'Clear part' or Escape takes it away."
**Observed:** nothing changes; the button still says "Play part". Escape works only for a rectangle in the score, which is all P69 tests. "Clear part" works for both.
**Kind:** code bug. It is a small one, but the contract says it in so many words.
**Suggested test:** the input above.

### E04 · minor · F91 · While the text has an error, everything plays from the beginning
**Input:** `tempo 60` ⏎ `melody: C4/4 D E F | G A B C5 | D/1`, then type ` X` at the end.
**Steps and observed:**
1. Stopped, move the slider to bar 2. The player says "Bar 2 of 3", and the button's label is "Play from bar 2". Play starts at bar 1.
2. While it plays, move the slider to bar 2. The music jumps to bar 1.
3. Pause in bar 2, then type the ` X`. The button still says "Resume" and the slider still stands in bar 2. Pressing it starts at bar 1. "Play part" stays on the button in the same way.

**Expected:** what the player shows is what it does. Rule 2: the slider "moves the music at once when it is playing". Rule 4: "An edit forgets the place, the part and the pause."
**Why it matters:** a half-written word is an error, so this is the normal state while typing with music on.
**Kind:** code bug for step 2; the contract does not say what the player offers while the text has an error.
**Suggested test:** the three steps.

### E05 · minor · F91 · Page Down does not put Follow aside after a click on Play
**Steps:** open the Mozart, click Play, press Page Down twice.
**Expected:** Follow is put aside. Rule 5: "Scrolling by hand or typing puts it aside until the switch or the next Play."
**Observed:** the page scrolls (from 723 to 2443 pixels) and the switch stays on. At the next line of music the page goes back, to 1051. After the click the focus is on the Play button, and `follow.mjs` counts scrolling keys only when nothing has the focus. P71 takes the focus away first (`document.activeElement.blur()`), so it passes.
**Kind:** code bug.
**Suggested test:** P71 without the `blur()`.

### E06 · minor · playground · The next tune is shown while the old one plays
**Steps:** a first visit with a slow connection (I delayed the sounds by 2.5 seconds). Press Play, then the arrow for the next tune while the button says "Loading sounds".
**Expected:** as when a tune is changed during playing: the old one stops.
**Observed:** The Entertainer is on screen and the first tune plays, with no line and no marks. The slider moves over the wrong piece.
**Cause:** `replaceText` stops the player only if `playing` is true, and it is false while loading. 0.10 has the same line.
**Kind:** code bug, older than 0.11.

### E07 · minor · F88 · Two explanations are not true of all their messages
**Expected:** D6, "every code the compiler can give, with an example, its message and its help"; the page itself says that a code can have several messages.
**Observed:**

| Code | The page says | But it is also given for |
| --- | --- | --- |
| E0102 | "`H`, the German name of B, is written as a note." | `melody: J4/4`: "`J` is not a note letter"; `melody: R4/1`: "`R4/1` is not a rest" |
| E0303 | "The bar numbers of a block do not match the bars in it." | two parts with 2 bars and 1 bar and no block at all: "the lines of this block differ: a has 2 bars, b has 1"; and `block 2..1`: "ends before it starts" |

Two smaller ones: E0301 is also given for the first note of a `let`, and E0402 for a note that starts at the barline and does not cross it (`melody: C4/1 D/4`). The E0303 message speaks of "this block" to someone who wrote none; that wording is older.
**Kind:** wording of the page, so Marshall's to decide. The test cannot catch it, because it does not check the explanations.

### E08 · note · F91 · With Highlight off, a rectangle in the score does nothing
D9, rule 3 makes a rectangle a part, without an exception. With Highlight off no rectangle is drawn and no part is chosen. A click in the score and a selection in the source both still work then. Contract gap.

### E09 · note · F91 · A click on a word in the source turns Follow off
While the Bach plays, a click on `D5/16` in the source chooses the next place and puts Follow aside. Rule 5 names only scrolling and typing. A click on a note in the score leaves Follow on. The code does this on purpose, since dragging the source box's scroll bar looks the same to it.

### E10 · note · F91 · The slider at its very end
End, pressed on the slider while music plays, stops it, and the place stays at the end of the last bar, where nothing is left to hear.

### E11 · note · harness · What the tests do not see
- The player tests have a tie selected by its second half (not the first, E01), no line over small notes (E02), Escape only after a rectangle (E03), and no text with an error (E04).
- The explanations in `spec/errors.md` are not checked, and cannot be (E07).
- No selftest case breaks the final barline or the hand of a dynamic. Both checks exist in the oracle.

## Checked and held

- **F83, beams:** 2,760 random pieces, 10,504 bars and staves, 75,887 notes and rests, in 19 common and many rare time signatures (from `/1` to `/64`), one staff, two parts and piano, with rests, dots, ties inside and across bars, chords and small notes. Every beam, second to fourth line and hook agreed with my model. The struck notes of the same pieces are in the MIDI file at the right times. All fourteen fixtures are as in section 6.
- **F84, final barline:** in the same pieces, on every part, and nowhere else.
- **D3:** of the 280 older score snapshots, all changed only by added `<beam>` and `<barline>` lines, but for the one `<direction>` of 049i that Q10 names. No older sound snapshot changed.
- **F90, dynamics:** 2,860 random piano pieces, 35,876 notes, with dynamics and hairpins in one hand, both, the same and different, and some `:rh` and `:lh`. Loudness and the place of every sign agreed with R26 and R27.
- **F85 and Revision 3:** the new numbers, E0206, E0320 and E0321 are as approved. `zy`, `zy check`, `zy build --out`, `zy play` and `zy render` print the advice on a second line, for errors and for hints. Exit codes are as `spec/cli.md` says. The words "until 1.1" remain in one internal check, as `progress.md` says.
- **F86, F87:** both fixture texts equal the contract. Bach: 467 written notes, 458 struck. Mozart: 1,279 written, 1,278 struck. Every pitch, length and beam in the score, and every plain note in the MIDI file, is as the text has it; the other MIDI notes all lie inside an ornament. Both scores look like an edition to me.
- **F88:** a code removed, a code invented, a help line removed, a wrong position and a changed compiler message all make the test fail. All codes in the compiler's sources are on the page.
- **F91, player:** pause and resume; a place from a note, a word, a rest, a barline or a label; parts from one hand, both hands, across blocks, `q`, trills and small notes; both hands on one key; places through `rit`, fermata and a new tempo; the slider by click, drag and keys; an edit that compiles; a natural end. 11 quick clicks, 10 at once, 7 on "back to the start" and 8 on the slider never gave two sounds together. A place chosen while the sounds load is used by the next Play. Over all 997 places of the Mozart the line stands on a sounding note, and the marked word is always in view.
- **Highlight and Spotlight:** 300 clicks on random notes each marked one word and the clicked note.
- **Phone width (360), dark mode, resizing while playing and paused:** everything in reach, nothing cut off, the place kept. Every control has a name for a screen reader and can be reached with Tab.
- **Long pieces:** the Mozart four times over (292 bars) is drawn in 1.9 seconds, sounds after 5.6 seconds (with the first download), and plays at 60 frames a second.
- **WebAssembly:** the same output as `zy build` for 66 new inputs, byte for byte.
- **Private data:** no personal address in the changes or commit messages, only the tool's own no-reply address.

## Not checked

- Whether the two texts match the printed editions. I compared the outputs with the contract's text only.
- How anything sounds. Loudness and times were measured, not listened to.
- Browsers other than Chromium, real phones, a real screen reader, dragging the page's own scroll bar while Follow is on.

## For Marshall at Gate B

1. **The two scores against their editions, and both performances by ear.** Section 7 asks for this and nobody else can do it.
2. **E04:** while the text has an error, should Play, Resume and the slider work on the last good score, or should the player forget the place and offer only Play from the beginning?
3. **E07:** new wording for E0102 and E0303, with the pass over the messages.
4. **E08:** should a rectangle choose a part when Highlight is off?
5. **E09:** should a click in the source put Follow aside?

## Verdict

**Not done yet, but close.** F83 to F90 hold. F91 needs E01, E02 and E03 fixed, or accepted by Marshall. I recommend fixing E04 and E05 with them, as they are in the same two files.
