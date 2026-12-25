# Version 0.10 progress

(2026-12-25) Contract drafted for Gate A, from the newest zhiyin-studio docs; nothing built.

- **Verovio 6.4.1 spike** (throwaway): `<clef-octave-change>-1` draws the treble clef with an 8 below, passes the MusicXML 4.0 schema, and music21 reads the pitch as the sounding one. `ff` and `p` at one barline print on top of each other; ending the hairpin and its `ff` three quarters of the last note earlier separates them, tried after a quarter and after an eighth.
- **Prototype of the five rules** in Python on the Minuet (16 bars), the Invention's first bar and "Greensleeves", rendered with our SoundFont. Duration contrast bends the tempo by -1.7 to +3.3 percent in the Minuet and up to 6 percent in "Greensleeves"; the final ritard adds 0.75 s to the Minuet's 25.71 s. Nobody has judged them by ear yet.
- **Contract texts** that use only existing syntax were tried on the 0.9.0 compiler and compile. The expected seconds of 061a, 061b and 062 come from a separate script, not from the prototype.
- **What the version would touch:** 244 approved sound snapshots if the rules changed `score.mid`; none with a second file (D4).
- **Same day, Marshall:** `perform plain` is out of the draft (Q2). The rules are always on; `zy piece.zy --written` gives the written sound.

## Gate A · 2026-12-25 · Marshall approved the 0.10 contract

"approve all recommendations, start with the guitar". Implementation starts with F73.

## F73 · 2026-12-25 · guitar

`part gt guitar`: "Guitar", General MIDI program 25, and a third clef in the Core IR (`treble_octave_down`), printed as a treble clef with an 8 below. Pitches are the ones heard, in the text, the Core IR, the MusicXML and the MIDI file.

- **Checks:** `056a` to `056c`, `056-E0325`, and the changed help of `011-E0305` and `031e-E0305-piano`. `crates/zhiyin/tests/guitar.rs` covers the `gt` suggestion of E0323.
- **New layer `5-clef`** in `tools/oracle.py`, on every fixture: a guitar, and nothing else, has the clef with the 8. music21 reads the same pitch with and without it, so no other check would see it missing. Tried on a guitar without the 8 and a violin with one; it catches both.
- `056a` also has an `expected.rests` for the two rests of its first bar, which the harness always asks for; section 6 does not list the file.
- The full local `./verify` cannot run its browser layer while a preview server holds port 4173. Every other check passed, and the 74 browser tests passed on another port.
