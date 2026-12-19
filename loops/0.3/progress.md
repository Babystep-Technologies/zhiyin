# Progress log, version 0.3

## 2026-12-19 Gate A: contract approved

- Marshall approved the 0.3 contract ("approve 0.3 contract, let's go!"), with decisions L1 to L11. The hidden rest `_` was dropped from 0.3 at his request (it returns with voices in 1.1), and the draft was renumbered before approval.
- `features.json` created from section 5: F24 to F29, all `"passes": false`.
- Next: F24, rests with a written length.

## 2026-12-19 F24: rests with a written length

- **Changed:** `r/4`, `r/8.` and a bare `r` are rests; a bare `r` takes the line's running length (so `C4/4 r D E` is four quarters). The Core IR gains `EventKind::Rest { length, written, style }` with `RestStyle::Normal | FullBar` and invariant 7 (a full-bar rest fills its bar), with unit tests. MusicXML writes `<rest/>` with type and dots; MIDI writes nothing for a rest, so later notes start later. Rests count toward the bar sum, so `017h-short` and `017h-long` give the same E0401 and E0402 as for notes. `_` gives E0208 "hidden rests arrive in 1.1".
- **Harness:** `tools/oracle.py` reads `expected.rests` and music21's rests, fails if a score with rests has no `expected.rests` or if a MIDI note sounds inside a rest. I checked it on copies of 017a: a rest at the wrong time, a missing file, a wrong style and a mismatched note each fail layer 5.
- **Evidence:** `./verify` PASS 645/645 and `--selftest` PASS 2/2 at 45fc606. Every new snapshot was read: in `017a` the notes sound at 0, 1920 and 2880 ticks (960 per quarter), in `017b` at 0, 1440 and 1920, in `017c` at 0 and 3360.
- **Sequencing surprise:** the contract puts the re-pointing of `011-E0208` (from "rests arrive in 0.3" to "ties arrive in 0.4") in F27, but that fixture fails the moment `r/2` is valid, which is F24. I made the change here; the contract already approves it (L9), and `features.json` still lists it under F27.
- **Left for later features:** a bare `R` still says "rests arrive in 0.3" until F26; the E0301 rule for a first rest with no length is in place (the approved message) but its fixture and the octave-only message come in F25; `E0309` and the E0403 help change in F27 and F26.
- **Next:** F25, carried rests and the first-event rules.

## 2026-12-19 F25: carried rests and the first-event rules

- **Changed:** rests take the running length and never change the running octave (`C5/4 r D E` gives D5 and E5, `017f`); a rest does not clear the bar's accidental state, so `F#4/2 r/2 | F/1` still gets its courtesy natural in bar 2 (`017g`). New **E0107**: a rest written with an octave (`r4/4`, or `r4` inside a bar) reports "a rest has no octave" with the fix written from the person's own text (`write `r/4``), and is read as a rest of its length, so no bar-sum error follows. New **E0301** forms: a first rest with no length, and a first note with no octave when a rest before it supplied the length.
- **Evidence:** `./verify` PASS 675/675 and `--selftest` PASS 2/2 at a8db793. Every new snapshot was read: `017f` sounds keys 72, 74, 76 at 0, 1920, 2880 ticks; `017g` has the sharp, then the natural in parentheses in bar 2.
- **Surprises:** (1) Three of the five fixtures passed before any F25 code, because F24 had already carried the running length, kept the accidental state across rests and produced the first-rest error. (2) My first octave-only E0301 was too broad and broke the approved 0.1 fixture `005c-first-note` (`melody: C/4 D E F`, whose wording says "an octave and a length" although the length is written). I narrowed the new message to the contract's case, a length supplied by a rest, so no approved expectation changed. The 0.1 wording is a candidate for the F29 message audit. (3) My first `r4` check read a part named `r4` as a rest with an octave; the lexer cannot tell a header line from a bar, so a bare `r4` is now judged by the parser inside a bar, and a unit test keeps `part r4 violin` working.
- **Next:** F26, the whole-bar rest `R`.
