# Version 0.9 progress

(2026-12-24) Contract drafted for Gate A; nothing built.

- **Verovio 6.4.1 spike** (throwaway): dynamics, `sfz`, hairpins, slurs, staccato, tenuto, portato, accents, fermatas on notes and rests, a tempo word with a metronome mark, *rit.* and *a tempo* all draw in the right place, and the test file passes the MusicXML 4.0 schema. Without a side in the file, Verovio puts dots, lines and accents by the note head and slurs on the usual side. A dashed line after *rit.* draws as one stray dash, so D14 leaves it out.
- **Loudness, measured** with our SoundFont on C4 (decibels, from 50 to 150 ms after the note starts): 30 is -51.6, 40 -46.6, 52 -42.6, 66 -38.7, 80 -35.4, 96 -32.9, 112 -30.9, 127 -29.0. The usual 16 and 33 are -63.3 and -49.9. A note at 30 is below the listening check's fixed floor (0.003), hence the change to `tools/verify.py`.
- **Real music:** Clara Schumann Op. 1 No. 1 (051g) and Robert Schumann, *Dichterliebe* No. 2 (051h) come from the music21 corpus.
- Spotlight's timeline and the ornaments' speed both assume one tempo for the whole piece; hence D16 and the `zy-wasm` tests.

## Gate A · 2026-12-24 · Marshall approved the 0.9 contract

"approve". Q10 (a dynamic for one hand only) is open and must be answered before F66. Implementation starts with F65.
