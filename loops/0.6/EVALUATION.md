# Version 0.6 evaluation

2026-12-20, at commit 5a7f538. ./verify: PASS 1861/1861. ./verify --selftest: PASS 10/10.

## Summary

The version is not done. Named chords, `let` and printing names hold on the contract's own examples. They agree between MusicXML (music21), MIDI (mido), the WebAssembly build and the playground. But a valid input gives an internal error (E01, blocker): `bass` on any note above the seventh, such as `[C4 9 bass D]`. Two items the contract lists under D13 are not done (E03 and E04: the cached SoundFont is never checked, and an empty `--soundfont` path still says "not found"). One silent wrong result (E02: `bass E5` is read as `bass E`) and one spec gap that changes ordinary notes (E05: `[C4 m]/2 E4/2` plays E-flat) are major. Findings: 1 blocker, 4 major, 5 minor, 2 notes. Nothing panicked. 1,500 random token strings, and about 2,700 quality, alteration and bass combinations, gave no panic. The only E0000 results are those of E01.

## Findings

### E01 · blocker · F47 · `bass` on a chord note above the seventh is "internal error: invalid Core IR"
**Input** (each is a whole file):
```
melody: [C4 9 bass D]/1
```
```
melody: [C4 7 b9 bass Db]/1
```
```
melody: [C4 13 bass A]/1
```
Also `[C4 add9 bass D]`, `[C4 11 bass F]`, `[C4 m9 bass D]`, `[C4 7 b13 bass Ab]`, `[C4 7 #9 bass D#]`. Of 2,747 root, quality, alteration and bass combinations I sampled, 75 end this way (all with a bass on a ninth, eleventh or thirteenth). The playground shows it too (`melody: [C4 7 b9 bass Db]/1` gives a stale score and the E0000 item).
**Expected:** D5: the bass is any chord note; it and the notes above it move down one octave. `[C4 9 bass D]` is a valid chord, because D is a chord note. D5's move puts D5 down to D4, which is still above the root C4, so it is not the lowest note. So either the bass goes below the root or the input is a normal diagnostic. Whichever Marshall chooses, a valid-looking input must not reach "this is a bug in Zhiyin". Invariant 11 says a named bass is the lowest note.
**Observed:**
```
E0000: Error 1:1 internal error: invalid Core IR: staff melody: chord 1 is named with a bass that is not its lowest note
```
The stack move in D5 puts D4 above the root C4, so the invariant check fails after the speller.
**Kind:** code bug, with a spec gap in D5 (what "bass" means for a ninth, eleventh or thirteenth: the lowest note of the chord, below the root, or a diagnostic).
**Suggested fixture:** `melody: [C4 9 bass D]/1`. Expected: either notes D3 C4 E4 G4 Bb4 (the bass goes below the root) or a named diagnostic. Never E0000. Add the same for `add9`, `13` and `7 b9`.

### E02 · major · F47 · The bass note's octave, length and tie are silently ignored
**Input:**
```
melody: [C4 maj7 bass E5]/1
```
```
melody: [C4 maj7 bass E4]/1
```
```
melody: [C4 maj7 bass E/2]/1
```
```
melody: [C4 maj7 bass E~]/1
```
**Expected:** D1 says the bass is `bass` and a note, a pitch name with no octave (the fixtures write `bass E`). A written octave, length or tie on it is an error: `E/2` is E0111 as for any pitch inside a chord (R13, "a pitch in a chord has no length of its own"), and an octave the chord ignores should say so.
**Observed:** all four compile with no diagnostic, to E3 G3 B3 C4 (MIDI 52 55 59 60). `bass E5` is read as `bass E`. A writer who wrote E5 gets a chord whose bass is E3.
**Kind:** code bug
**Suggested fixture:** `melody: [C4 maj7 bass E5]/1` expects a diagnostic at the `E5` (suggested: E0115, "write `bass E`, the octave comes from the chord"), and the same for `bass E/2` (E0111) and `bass E~`.

### E03 · major · F50 · `zy play` does not check the cached SoundFont (D13, E04)
**Input:**
```
XDG_CACHE_HOME=<dir> zy play a.zy --out o.wav
```
with `<dir>/zhiyin/GeneralUser-GS.sf2` an empty file, then a file that is `RIFF....sfbkgarbage`.
**Expected:** D13: "E04: a SoundFont that is empty or not a SoundFont says which file and what to do; `zy play` also checks the cached copy's SHA-256 when it uses it."
**Observed:**
```
the sound file is not a SoundFont: failed to fill whole buffer
the sound file is not a SoundFont: the LIST chunk was not found
```
Neither names the file, and neither says what to do. `crates/zy-cli/src/play.rs` around line 179: `if let Ok(bytes) = std::fs::read(&path) { return Ok(bytes); }` returns the cache untouched. The SHA-256 constant is used only after a download. The user's only hint is a raw parser message; the cached file is a corrupt copy that is never replaced.
**Kind:** code bug (contract D13 is not met), and a test gap: `crates/zy-cli/tests/play.rs` has tests for an empty file and a folder given with `--soundfont` only, none for the cache.
**Suggested fixture:** a `zy-cli` test that points `XDG_CACHE_HOME` at a folder holding an empty `GeneralUser-GS.sf2`, runs `zy play`, and expects exit 2 and a message that names the cached file and says to delete it.

### E04 · major · F50 · An empty `--soundfont` path (or `ZHIYIN_SOUNDFONT=`) still says "not found"
**Input:**
```
zy play a.zy --soundfont '' --out o.wav
ZHIYIN_SOUNDFONT= zy play a.zy --out o.wav
```
**Expected:** D13 E05: "`--soundfont` or `ZHIYIN_SOUNDFONT` naming a directory or an empty path says so, not 'not found'".
**Observed:** the directory case is fixed (`` `dir.sf2` is a folder, not a file; ... ``). The empty path gives
```
the sound file `` was not found; name a SoundFont with --soundfont, or leave it out and `zy play` fetches GeneralUser-GS.sf2 for you
```
Also, a file that has only a RIFF header, such as `RIFF\0\0\0\0sfbk` (12 bytes), passes the header check and fails later with "the sound file is not a SoundFont: failed to fill whole buffer", with no file name.
**Kind:** code bug
**Suggested fixture:** a `zy-cli` test with `--soundfont ""` expecting exit 2 and a message that contains "empty" and not "was not found". A second, with a 12-byte `RIFF....sfbk` file, expects the file's name in the message.

### E05 · major · F47 · A named chord's accidentals carry in the bar and change the plain notes after it
**Input:**
```
melody: [C4 m]/2 E4/2
```
and
```
melody: [C4 aug]/2 G4/2
```
and
```
melody: F#4/4 [F4 maj]/4 F4/4 F4/4
```
**Expected:** unspecified. The contract (D6) says a chord name is absolute, and A2 says a *written* accidental holds until the barline. The writer of `[C4 m]/2 E4/2` wrote no accidental. A reader expects `E4` to be E natural (key signature: none).
**Observed:** `E4` after `[C4 m]` sounds E-flat (MIDI 63) and is engraved with no sign, because the Eb in the chord set the bar's memory; after `[C4 aug]`, `G4` is G-sharp (68). In the third input `[F4 maj]` after `F#4` prints a natural, and the plain `F4` after it is then natural. MusicXML (music21) and MIDI agree with each other, so the two readings are consistent. The behaviour is just never written down, and it is the opposite of what the plain reading of "written" suggests.
**Kind:** spec or contract gap. Needs a decision: either generated chord tones do not touch the bar's accidental memory (but the engraving must still print signs against the key and the earlier written accidental), or the rule is stated in R16 with a fixture.
**Suggested fixture:** `melody: [C4 m]/2 E4/2` with the expected result chosen by Marshall; today's result is C4 Eb4 G4 at 0 and Eb4 at 1/2.

### E06 · minor · F47 · A low root with `bass` writes octave -1 into the MusicXML
**Input:**
```
melody: [C0 maj bass E]/1
```
**Expected:** R9 says "only the top can be exceeded" and octaves run 0 to 9. MusicXML `<octave>` is 0 to 9.
**Observed:** compiles with no diagnostic. MIDI keys 4 7 12 (valid). MusicXML has `<pitch><step>E</step><octave>-1</octave></pitch>` and `G` in octave -1, which breaks the MusicXML octave range, so some readers will refuse the file. `[C0 maj7 bass B]` does the same. (`validate` has no lower octave check.)
**Kind:** code bug or spec gap (R9 and the Core IR do not cover a pitch made below C0 by `bass`).
**Suggested fixture:** `melody: [C0 maj bass E]/1`: a diagnostic (a new code for "the bass note falls below C0"), or the IR invariant extended to octave >= 0.

### E07 · minor · F48 · `let` may take the name of a part that is declared later
**Input:**
```
let pno = [C4 E4]
part pno piano
pno.rh: C4/1
pno.lh: C3/1
```
**Expected:** D7: the name "cannot be a part, a staff, a keyword...". With the order swapped the check works (E0118 `pno` is already the name of a part).
**Observed:** no diagnostic. Likewise `let melody = [C4 E4]` is accepted, although `melody` is the default part's name and every unscoped piece has it. A later `pno.rh` or `melody:` still means the part, so the sound is right; only the rule is not applied in this order.
**Kind:** code bug
**Suggested fixture:** the input above expects E0118 at 1:5.

### E08 · minor · F49 · `!sym` after a `let` name that holds a listed chord is ignored, and a repeated mark has a false message
**Input:**
```
let x = [C4 E4 G4]
melody: x/1 !sym
```
and
```
melody: [C4 maj7]/1 !sym !sym
```
**Expected:** D11: a `!sym` or `!nosym` that does not follow a named chord is E0116. R18 mentions "a use of a `let` name" as a legal place only when the chord is named. The listed `x` is not a named chord. The second input follows a named chord, so the message "nothing before it is one" is false for it.
**Observed:** the first compiles with no diagnostic and no `<harmony>` (the mark is dropped). The second gives
```
E0116: Error 1:26 `!sym` marks a named chord, and nothing before it is one
```
**Kind:** code bug (first), misleading message (second).
**Suggested fixture:** the first input expects E0116 at 2:13; the second expects a message that says "already marked" (or the contract allows the repeat).

### E09 · minor · F47 · Cascades and wrong-looking codes around a chord name
**Input:**
```
melody: [C4 bass E]/1
```
```
melody: [C4 7b9]/1
```
```
melody: [C4 Maj7]/1
```
```
melody: [C4 m #9 bass G]/1
```
**Expected:** one diagnostic each (the brief's "no cascade"; D3: any other word in the name is E0113).
**Observed:**
```
E0113: Error 1:13 `bass` is not a chord quality
E0114: Error 1:18 a named chord cannot also list notes
```
(the second is a cascade of the first). `7b9`, `Maj7` and `M7` give E0206 "is not a note", with no hint about `7 b9` or `maj7`: the two most likely typos in a lead sheet get the generic message. `[C4 m #9 bass G]` gives `E0504 1:10 `D#4` sounds the same as the `Eb4` in this chord`, which names notes the writer never wrote (m and #9 share a pitch; the message should say it comes from the name).
**Kind:** code bug (cascade), message quality.
**Suggested fixture:** `melody: [C4 7b9]/1` expects one E0113 with the help "write `7 b9`"; `melody: [C4 bass E]/1` expects one diagnostic.

### E10 · minor · F49 · The Core IR `name` has an unchecked, undocumented `quality` field
**Input:** `zy build x.ir.json` where `x.ir.json` is the IR of `chord-symbols on` ⏎ `melody: [C4 maj7 bass E]/1` with `"quality"` changed to `"nonsense"`, or with `"root": {"alter": 9}`.
**Expected:** D10 lists `ChordName { root, text, bass, print }` only. `validate` should reject a name the printer cannot draw.
**Observed:** the IR carries an extra `quality` field (not in D10 or the spec; the spec says only invariant 11). A wrong quality is accepted and printed as `<kind text="maj7">dominant-13th</kind>` (the fallback); `alter: 9` gives `<root-alter>9</root-alter>`. A name whose bass differs from the lowest note is caught (E0001). The spec's Core IR section has no `ChordName` definition at all.
**Kind:** spec or contract gap (an IR field beyond D10 and no IR text in the spec), and a harness gap (nothing proves `quality` and `text` agree).
**Suggested fixture:** an `.ir.json` fixture with `"quality": "nonsense"` expecting E0001.

### E11 · note · F49 · A tied chord prints its name twice
**Input:**
```
chord-symbols on
melody: [C4 maj7]/2~ [C4 maj7]/2
```
**Observed:** two `<harmony>` elements (one on each half), though the sound is one chord of length 1 (033m). With `!nosym` on the second half there is one. Lead sheets print the name once. R18 says "every chord written with a name", so this follows the rule, but `q` prints nothing; the contract does not say which it wants for a tie.
**Kind:** spec or contract gap (decide: print on the second half of a tie or not).

### E12 · note · F47, F48 · Messages that predate 0.6 and now matter more
`melody: dom/2` with no `let dom` gives `E0105 `dom/2` is not a note, a name or a number` (D8 says an undefined lowercase word stays E0206, which is what `dom` alone gives; a name with a length is the very way `let` names are used, so the writer of a typo gets the weaker message). `melody: [C4 maj7]/1!sym` and `[C4 E4]q` give `E0104 `C/1!sym` is not a note` and `` `Cq` is not a note``, which show a word the user did not write. Neither is in the 0.6 contract; reporting them for the next version.

## Checked and held

- **F47 named chords.** All nineteen qualities, with intervals and spelling by hand (C dim7 is C Eb Gb Bbb; F# dim7; Cb maj and B# maj; Fb aug; roots with accidentals). All eleven alteration combinations, including the left-to-right order (`7 b9 #9` gives D#5; `maj7 b9 b9` is no duplicate), `no3 no5` leaving a bare root, and `m7b5 b5`. MusicXML (music21) and MIDI (mido) agree on all of them. Roots at the octave edges: `[C9 maj]` is 120 124 127; `[G9 maj]` gives E0501 twice (B9 and D10), each at the chord. Running octave after a bass (`[C4 maj bass G]/2 D/2` gives D4) and after a note into a name (`C5/2 [G m]/2` gives G5). Errors: E0113 (long forms, unknown, `b8`, `no9`, `b11`, `#13`, `5`, `q`, `r`), E0114 (before and after a bass), E0115 (not a chord note, `bass` with nothing, `bass 4`, `bass e`, `E#`, `Fb`), E0111 for a length on the root. CRLF, tabs and a missing final newline in a chord line gave the right notes.
- **F48 `let`.** Top level, in a key (F is F-sharp in G, natural at the top), uses with `/2.`, a carried length, `q`, `q~`, a tie `a/2~ a/2`, a name held in a piano part's two staves, a named chord in a `let`, a `let` after `chord-symbols on` and `tempo` (allowed), the same name in two different key scopes (allowed), the same `key G major` written twice (E0319 for the second, correct). E0316 (top then key; twice in one key), E0319 position, E0118 for a late `let`, no value, `[x]`, a nested name, a value with a tie, a trailing token, uppercase name, `let` inside a block, `q`, `r`, `bass`, `key`, a declared part. Plain letters in a key `let` take the signature, including a later `F` after a use. Names of any lowercase form (`maj7`, `dom-7`) work.
- **F49 printing.** Off by default; `on`, `off`, off after on; E0117 for `On`, a missing value and extra words; `!sym` and `!nosym` on named chords and on a `let` name holding a named chord; `q` prints nothing and `q !sym` is E0116; a rest between chord and mark is E0116. `<harmony>` for every quality: root and alter, `kind` word and `text`, `<bass>` with alter. All kind words match D12. Verovio draws `C11`, `C13`, `Cadd9`, `F♯maj7/A♯`, `B♭m7b5no3/F`, `E♭7#9#11b13` and `B♭m7/D♭`. MIDI is identical with and without printing. Piano staves print one name per staff.
- **F50 message fixes.** E0103 at the length for `[C4 E4]/3`, `/0`, `/128`, `/`, `/3.`, `/3~`, a named chord `/3` and a `!sym` after it, and two in one line (one error each, no cascade). E0315 for `pno.rh.x`, `pno.rh.x.y` and `pno.x`. A folder as `--soundfont` and as `ZHIYIN_SOUNDFONT`; a non-SoundFont file and an empty file with `--soundfont` name the file.
- **F51 playground.** In headless Chromium at 375 px width: "What's new" opens and nothing overflows (scroll width 375). Typing a chord with a `!sym`, a `let` and a bass renders the names as drawn. A share link with a `let`, a bass, quotes and a non-ASCII character round-trips exactly. A broken `#!!!notbase64` link opens an empty editor and no page error (I did not read the message it shows). The wasm build gives byte-identical MusicXML and MIDI to `zy build` for the inputs I built. No page errors.
- **Harness.** `tools/verify.py` requires P1 to P5 and P7 to P34. The oracle reads `<harmony>` from the XML itself, and a fixture whose score has names but no `expected.names` fails. The selftest `000-harness-broken-names` is caught. I found no new gap in the harness itself. I did not find a test for E01, E02 or the cached SoundFont in the fixtures, which is why `./verify` is green.
- **Robustness.** 1,500 random sequences of chord, `let`, key and mark tokens, with tabs and non-ASCII: no panic and no E0000. About 2,700 quality, alteration and bass combinations: E0000 only in E01's case.

## For Marshall at Gate B

- **E01 and E05 need a decision.** What should `bass` mean for a ninth or thirteenth: the lowest note, below the root (D3 for `[C4 9 bass D]`), or an error? And should the notes a chord name makes (Eb in `[C4 m]`) change what a plain `E4` means later in the bar? Please try `melody: [C4 m]/2 E4/2` in the playground and say which you expect to hear.
- **Printing:** whether a tied chord should print its name on both halves (E11), and whether the text `m7b5no3` (the alteration words run together as written) reads right on the page. Verovio's accidentals in the names (F♯, B♭) and the placement of the names above the staff are for the eye. Paste-ready: `chord-symbols on` ⏎ `melody: [F#4 m7 b5 bass A]/2 [Eb4 7 #9]/2 | [C4 maj7]/2~ [C4 maj7]/2`.
- **Sound:** a named chord should sound the same as its written notes: play `melody: [C4 maj7 bass E]/2 [E3 G3 B3 C4]/2`; the two halves should be identical. For `zy play` the cached-SoundFont check (E03) can only be judged with a bad cache file.
- The playground's share links still point to `/v0.5/` until the version is set to 0.6.0 at Gate B (contract section 7).
