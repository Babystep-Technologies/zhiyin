# Version 0.5 evaluation

2026-12-20, at commit b1b3d6d. ./verify: PASS 1330/1330. ./verify --selftest: PASS 9/9.

## Summary

The version is not quite done. Notation and sound mostly hold: piano staves, chords, the running octave, ties between notes and chords, `zy play` and the playground sound all agree between MusicXML (music21), MIDI (mido) and the WebAssembly build on everything I tried. I found one real bug: a tie into `q` is rejected (E01, major). I also found six minor findings and four notes. No blockers. Nothing panicked on any input, including 100,000 `[` characters, a 5,000-pitch chord and 3,000 bars of chords.

## Findings

### E01 · major · F40 / F41 · A tie into `q` is always E0313; a `q` that follows a tied chord cannot be written
**Input** (each is a whole file):
```
melody: [C4 E4]/2~ q
```
```
melody: [C4~ E4]/2 q
```
```
melody: [C4 E4]/4 q~ q q
```
**Expected:** D8 says the tie goes to the same pitch of "the next event on the staff", and that event may be "a chord or a single note". D7 says `q` repeats the last chord and "can be tied (`q~`)". Spec R15 says `~` after a chord "or after `q`" ties every pitch. So `[C4 E4]/2~ q` is one whole-note C4 and one E4. `[C4~ E4]/2 q` is a C4 held across both chords. `q~ q` is a tied pair. A tied chord followed by a `q`, and `q~` followed by a `q`, are the natural way to use `q~`.
**Observed:** all three give E0313 and nothing else:
```
E0313: Error 1:18 the tie after `[C4 E4]/2` has no note to join
E0313: Error 1:12 the tie after `C4` has no note to join
E0313: Error 1:20 the tie after `q` has no note to join
```
The tie after the chord does have a chord to join, so the message is false. `crates/zhiyin/src/resolve.rs` around line 447 shows the cause. The `Item::Repeat` branch calls `no_note_to_join(source, std::mem::take(&mut pending))` first, which throws away the open ties. Only after that does it call `match_ties`. A `q` can therefore never receive a tie, and `q~` is usable only when the next event is a written chord or note. No fixture ties into `q` (030a to 030c and 029a to 029j have none), so verify can't see it.
**Kind:** code bug
**Suggested fixture:** `melody: [C4 E4]/2~ q` expects rows C4 (1, 0, 1) and E4 (1, 0, 1). `melody: [C4 E4]/4 q~ q q` expects C4 and E4 held for 1/2 from 1/4, then a quarter at 3/4. Both have no diagnostics. Also `melody: [C4~ E4]/2 q` expects C4 (1, 0, 1), E4 (1, 0, 1/2), E4 (1, 1/2, 1/2).

### E02 · minor · F39 · A bad chord length reports E0206 plus a false E0110
**Input:**
```
melody: [C4 E4]/3 D
```
(`/0`, `/128`, `]/` and `]q` give the same.)
**Expected:** a note with a bad length, `C4/3`, gets one diagnostic, E0103 "`/3` is not a note length". The chord is closed, so I expect the same E0103 and nothing else. The brief for diagnostics says errors don't cascade.
**Observed:**
```
E0206: Error 1:15 `]/3` is not a note
E0110: Error 1:9 the chord opened here is not closed
```
Both messages are misleading: the chord is closed, and `]/3` is not a note. `melody: [C4 E4]]/1` says "`]/1` is not a note" at 1:16. `melody: (C4 [E4 G4])` gives an E0208 plus the same E0206 and E0110 pair for `])`.
**Kind:** code bug (message and cascade)
**Suggested fixture:** `melody: [C4 E4]/3` expects one E0103 at 1:15, with the same wording as `C4/3`.

### E03 · minor · F44 · `zy play` with an empty source exits 1 with no message
**Input:** an empty `empty.zy`, then `zy play empty.zy --out e.wav`.
**Expected:** D17 says exit 1 means "the piece has errors", printed as `zy build` prints them. `zy build empty.zy --out o` exits 0 with `[]` diagnostics, so there are no errors. Either play succeeds (a silent file) or it says why it did not.
**Observed:** exit 1, nothing printed, no WAV. This is the only silent failure I found.
**Kind:** code bug
**Suggested fixture:** `expected.play` for an empty input: `status 1` with a message, or `status 0` with a WAV. Marshall to choose.

### E04 · minor · F44 · A bad or corrupt SoundFont message does not say how to fix it or name the file
**Input:** `echo junk > f.sf2; zy play m.zy --soundfont f.sf2 --out x.wav`. An empty file gives the same. A junk file at `~/.cache/zhiyin/GeneralUser-GS.sf2` with no `--soundfont` gives it too.
**Expected:** D17: exit 2 "with a message that says how to fix it". 032d's message does this for a missing file.
**Observed:**
```
the sound file is not a SoundFont: the RIFF chunk was not found
the sound file is not a SoundFont: failed to fill whole buffer
```
Neither names the file or says what to do. For a bad cached copy the fix is to delete it so the next run fetches it again, and the message doesn't say that. The cache is checked by SHA-256 only when downloaded, not when used. A truncated or damaged cache file stays broken until the user finds it.
**Kind:** code bug (message) and a small spec gap (cache integrity)
**Suggested fixture:** `args --soundfont <a non-SoundFont file in the fixture>` expects `status 2`, with a message that names the file and says how to get a good one.

### E05 · minor · F44 · `--soundfont` pointing at a directory, or an empty `ZHIYIN_SOUNDFONT`, says "not found"
**Input:** `zy play m.zy --soundfont . --out x.wav`; `ZHIYIN_SOUNDFONT= zy play m.zy --out x.wav`.
**Observed:** "the sound file `.` was not found", and "the sound file `` was not found". The directory exists. An empty variable is better treated as unset, since it is a common shell leftover (`export ZHIYIN_SOUNDFONT=`).
**Expected:** D17 gives the order `--soundfont`, environment variable, cache. An empty variable should fall through to the cache. A directory should say "is a folder, not a SoundFont file".
**Kind:** code bug
**Suggested fixture:** an `expected.play` with an empty env var set (not possible with `args` alone, so a Rust CLI test).

### E06 · minor · F44 · `zy play --out` can overwrite the source file
**Input:** `cp m.zy v.zy; zy play v.zy --out v.zy`.
**Expected:** `spec/cli.md` rule 2 says outputs "never overwrite the source". It is written for `build`, so this is a gap in how `play --out` applies it.
**Observed:** "wrote v.zy", exit 0. The source is now a WAV file and the music is lost.
**Kind:** spec or contract gap (rule 2 does not name `play --out`)
**Suggested fixture:** `--out` equal to the input path expects `status 2` and an unchanged source.

### E07 · minor · F37 · A bad staff name with extra dots gets a generic error, not E0315
**Input:**
```
part pno piano
pno.rh.x: C5/1
```
and `pno.: C5/1`.
**Expected:** D2 and R12: a staff that does not exist is E0315 ("`pno.ll` is not a staff of the piano"). Also `~~` after `q` gives E0105 ("`q~~` is not a note, a name or a number"), where `C4~~` gives E0109 ("a note can be tied only once").
**Observed:** `E0105: Error 2:1 `pno.rh.x` is not a note, a name or a number`, and the same for `pno.:`. This is the 0.1 wording for an unknown token, which does not mention staves. Only a single-dot name gets E0315.
**Kind:** code bug (wording, rare case)
**Suggested fixture:** `part pno piano` then `pno.rh.x: C5/1` expects E0315 at 2:1, as 026c does for `pno.ll`.

### E08 · note · harness · Listening check 5b cannot tell instruments or pitches apart, and measures only the left channel
`check_sound_wav` in `tools/verify.py` uses loudness only: RMS of the left channel, at least 0.003 in a note's 50 to 150 ms window, below 0.002 in a rest. That is what D19 asks for. These changes would still pass layer 5b:
- every part sounding as piano (only P29 in the browser and the length of 032a/032b would notice, and 032a/032b do not notice an instrument change);
- every pitch shifted by an octave;
- a right-channel-only or inverted-phase mix.

The MIDI is checked against the score by the oracle, so a wrong note in the MIDI is caught. A wrong pitch or instrument only in the synth would not be caught, except by the P29 browser test and the equality check in layer 10 (three fixtures). I confirmed by FFT that the real sounds are right: the chord peaks at 261, 329 and 392 Hz, the tied C4 holds across both chords, and the left-hand C2 is present. The suggestion: a pitch check for one fixture (the dominant frequency in a window), and a second instrument fixture whose WAV differs from the piano's.
**Kind:** harness gap

### E09 · note · F44 · The temporary WAV name is predictable
With no player found, `zy play` leaves `$TMPDIR/zy-play-<pid>.wav`. A guessable name in a shared temp directory is the usual symlink-race shape. On macOS `$TMPDIR` is per user, so it is low risk here. On Linux, with `/tmp` shared, it could matter. A random name or an exclusive create would remove the question.
**Kind:** code (hardening)

### E10 · note · protection · The spec, `NOTICE`, `README` and the CLI page are not protected
`tools/protect.py` `PROTECTED` has no `spec/*`. Contract D13 and the "approved spec edits" are not enforced by the hook or CI; the same holds for `NOTICE` and `QUESTIONS.md`. This is existing policy, not new in 0.5. The spec carries rules that tests are written against (R12 to R15), so it may be worth adding.
**Kind:** harness gap

### E11 · note · F44 · `zy --version` and `zy help play` exit 2 with the usage text
`spec/cli.md` lists `zy --version` and `zy help [command]` as "0.x". They do not work and the usage text is shown. The CLI page does not say when they arrive, so I report it only as a question for Marshall.
**Kind:** spec or contract gap

## Checked and held

- **F37, piano.** Two hands, one hand only (H0302), both rests (`R`), two bars, a left-hand-only line, CRLF line ends, a piece mixing violin and piano. E0314, E0315, E0310 (a duplicate staff line), E0303 (bars differ between hands), E0308 (`vn.rh`) and E0311 (blocks mixed with lines) all fire. MusicXML and MIDI agree. One part and one track; the grand staff is one `g.grpSym` in Verovio.
- **F38, chords.** Carried octave and length, any order, one-note chords, tabs inside, a chord of 11 pitches, octave 0 (C0 G0 = 12, 19) and 9 (C9 G9 = 120, 127), B9 as E0501, 6/8 dotted chords, a 64/64 bar, 1/64 chords, a carried octave after a chord (`[G3 B D4]/2. E/4`, E4), and a chord inside `block 1..2`. Every compiling input has the same notes, starts and lengths in music21 and mido, and the same bytes in `zy build` and the WebAssembly build (9 inputs).
- **F39, chord errors.** E0110, E0111, E0112 and E0504 at the contract's positions. `[C4 D4 D#4]` and `[B#3 C4]` give E0504 with the right wording. `[C#4 C4]` gives "written twice", correctly, because the sharp holds to the barline.
- **F40, `q`.** After a chord, with its own length, in a new bar (the sign reprints), the first on a line (E0317), after a note (E0317), per line in a piano (E0317 for the left hand), across blocks (E0317), and a part or staff named `q`. `Q` is E0102. E0317 and E0301 together for `q` at the start with no length. (E01 is the exception.)
- **F41, ties.** Whole chord, one pitch, across a barline, note to chord, chord to note, chains (`C4/2~ [C4 E4]/4 [E4~ G4]/4`), and Bb flat carried through a tie. The sign after a tie is printed on the plain note of the following bar as natural, as for notes. E0503, E0313 and E0109 (`[C4~~ E4]`, `[~C4 E4]`, `[C4 ~ E4]`) fire. MIDI and music21 agree after joining ties (13 inputs).
- **F42.** The `E0208` messages and versions match 031b to 031e. `031d` has two diagnostics (Q2, open). `E0305` lists the piano.
- **F43.** Spike report and Q3 present. No product change.
- **F44, `zy play`.** `--out` writes a 16-bit stereo 44,100 Hz WAV. Two runs are identical. A missing SoundFont gives exit 2 with a "not found" message. An error piece gives exit 1 and no file. Missing arguments and unknown flags give the usage text and exit 2. An unwritable `--out` gives exit 2. `ZHIYIN_SOUNDFONT` is used, and `--soundfont` wins over it. A clean `HOME` with no `curl` gives exit 2 and explains. With no player on the PATH it keeps the file and names it. Tempo 4 gives 61 s of audio and renders in under two seconds. A 999 tempo works. Rests only (`R`) gives a quiet 3 s file. The WebAssembly synth and the native one are within 1 step on a piano with chord ties and on a three-instrument piece (`tools/synth_check.mjs`).
- **F45, playground sound (Chromium, my own port 4190).** `renderSound` of a piano piece with a tied chord and a resting left hand is loud and has the right length. Failing the SoundFont request leaves the Play button idle with "The sound could not be loaded; press Play to try again", and the retry works. Three quick clicks on Play end in a sane state. Phone width 375 gives no horizontal scroll. Editing during playback leaves the Play button usable.
- **F46.** A new error after a good score keeps the score (chords still drawn), and the Problems panel shows the code, line, column, message and help. A share link round-trips a chord with Unicode, a tab and a `#` comment. A broken `#s=@@@broken` link gives "This link could not be opened" and an empty editor. The 0.5 topics and `sound` exist and the footer carries the licence note; `NOTICE` has it too.
- **Harness.** `./verify` and `--selftest` run green. I read `tools/protect.py` and `tools/verify.py` (5b, 7b-play, the layer-10 sound check). I found no way to pass a wrong note. The gaps are in E08 and E10. Nothing in the repository was changed by me except this file.

## For Marshall at Gate B

- **Listen.** Play the piano example from "What's new", the chord and `q` examples, and the `sound` example (violin and cello). Check that the piano is a piano, the violin is a violin, a tied chord holds, and the first Play's "loading" state and 32 MB message read well. Also try `zy play` on the Mac with a real player. I did not play anything aloud; I only analysed the WAV files.
- **Look.** Look at the grand staff (brace, two clefs, notes on the right staff), chords with accidentals beside them (`[F#4 A4]/2 [F=4 C5]/2`), ties on chords (`[C4~ E4]/2 [C4 F4]/2`) and on a note joined to a chord, and a phone-width layout (`phone.png` was written to the scratch folder, not checked by eye).
- **Decide.** E01 (fix before 0.5.0, I think). E03: should an empty file play silence, or error? E06: should `--out` refuse the input path? E11: when do `--version` and `help` arrive? The playground heading still says 0.4 (known and planned).
- **Not tested.** The deploy workflow on GitHub (as progress.md says), and a real network download of the SoundFont from the author's repository (I used the existing cache; a clean `HOME` with no `curl` fails as designed).
