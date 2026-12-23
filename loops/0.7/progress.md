# Version 0.7 progress

(2026-12-21) Contract drafted for Gate A; nothing built. A Verovio 6.4.1 spike drew short (slashed) and long (unslashed) grace notes from MusicXML `<grace>`; beams were not tried.

(2026-12-23) Contract revised before Gate A, following the implementation plan of 2026-12-22 in zhiyin-studio: the eight dynamic words are reserved (D12, F57: E0118, E0323, and E0208 messages for a dynamic, `!p`, a fingering and `^`); the playground feature is now F58 (P35 to P40). Two fixtures from real music in the music21 corpus: Clara Schumann's Polonaise Op. 1 No. 2, bar 1 (038l), and Mozart's K. 458, first violin, bar 3 (039g). The corpus has no Mozart or Chopin piano piece with grace notes. Mozart's appoggiatura is a written sixteenth, so a long grace may now keep its written length (D2, Q8), and a group of short graces prints without a slash (D8, Q7). Surprise: music21 reports every grace as slashed, including the 55 unslashed graces in K. 458 first movement (the raw MusicXML says otherwise), so the oracle must read the `slash` attribute from the XML itself, not through music21.

(2026-12-23) Marshall answered Q1 and Q3 to Q8 (QUESTIONS.md). The keywords are now `acciaccatura { }` and `appoggiatura { }`; every error column after the keyword was recomputed. An acciaccatura sounds 1/16 of a second rather than a fixed fraction of the bar (fixtures 038m and 038n at tempos 60 and 180); at tempo 120 the numbers are unchanged. No tutorial lessons before V1. Q2 (the default timing) asked again.

## Gate A · 2026-12-23 · Marshall approved the 0.7 contract

"approved the updated v0.7 version contract". Q2 as drafted (baroque default). Implementation starts with F53.
