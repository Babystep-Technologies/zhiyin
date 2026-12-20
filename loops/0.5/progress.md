# Progress, version 0.5

## 2026-12-20 Draft of the contract

- Marshall asked for a draft of 0.5 in sync with the implementation plan. He decided: 0.5 is built before the tutorial editor T1 (the plan's order changes); `let` leaves 0.5 for 0.6; the sound features come last, after a spike.
- Drafted `CONTRACT.md` (decisions D1 to D13, features F37 to F46, expected results for fixtures 026 to 031 and browser tests P22 to P26) and `features.json` (status `draft`). F44 and F45 are outlined and become exact in a Revision 1 after the spike F43.
- Waiting for Marshall at Gate A.

## 2026-12-20 Draft revised after Marshall's answers

- A note may be tied to a chord that has its pitch, and the other way round (D8, D9: `tie_next` on notes and chord notes; E0505 removed; fixtures 029f to 029j). The octave rule is named "the running octave" (D6). A SoundFont file is the sound (D12).
- Still waiting for Marshall at Gate A.

## 2026-12-20 F37: piano with two staves

- `part pno piano` now makes one part with two staves, `pno.rh` (treble) and `pno.lh` (bass). The resolver builds one slot per staff and groups them into a part; E0314 (bare `pno:`), E0315 (unknown staff); E0302 is gone; the E0305 help lists the piano. MusicXML writes `<staves>2`, two numbered clefs, `<staff>` on each note and `<backup>` between the staves; MIDI already had one track per part.
- Oracle: reads a two-staff part as `pno.rh` and `pno.lh`, joins them to one MIDI track, and for the rest check removes the other hand's notes first (D3).
- Changed approved expectations (D11, D13): `009b-piano-later` is now `009b-piano-two-hands-later` and compiles; `011-E0305` help. Done in F37, not F42, because F37 makes the old 009b wrong.
- Evidence: verify PASS 1003/1003, selftest 6/6 at 3606c07. Snapshots read: grand staff XML has `<staves>2</staves>`, clef numbers 1 and 2, one `<backup>` per bar; MIDI has one track `pno`.
- For P22: Verovio draws the brace as `class="grpSym"` (one per system). Oddity: the first full verify run of the session failed 972/973 once and passed on rerun (not reproduced).
- Spec: R1, R12, codes E0314 and E0315, the 0.5 row (`let` removed).
