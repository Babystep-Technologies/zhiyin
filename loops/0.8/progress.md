# Version 0.8 progress

(2026-12-24) Contract drafted for Gate A; nothing built. Marshall asked for a Verovio test and the draft, and confirmed that ornaments keep the `!`.

- **Verovio 6.4.1 spike** (throwaway): the four signs, single fingers, chord fingering, finger changes, trill fingers and a finger on a grace note all draw in the right place from MusicXML, and the last test file passes the 4.0 schema. Two findings shape D10: a finger change must be one text (`4-5`), because two `<fingering>` elements stack like a chord, and the left hand needs `placement="below"` written.
- **Real music:** Mozart K. 545 (045k), C.P.E. Bach H. 186 (045l) and Clara Schumann Op. 1 No. 2 (046f) come from the music21 corpus. The Bach Invention (044l) is from memory (Q8).
- The expected notes were worked out by a script from the rules in D4 to D7. Every fixture input, with its marks removed, compiles on 0.7.2 with no errors or hints, and every error column was checked against its input.
- Surprise: Spotlight (0.7.1, another session) times grace notes by counting the MIDI file's notes, which ornaments would break. Hence D12 and F63.

## Gate A · 2026-12-24 · Marshall approved the 0.8 contract

"the Bach bar is right, approved, start implementing". All recommendations as drafted. Implementation starts with F59.
