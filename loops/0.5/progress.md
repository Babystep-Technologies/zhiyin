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

## 2026-12-20 F38: chords

- `[G3 B D4]/2.` parses (the lexer makes `[` and `]` their own tokens; the length and a `~` touch the `]`), resolves to a new `Chord` event (pitches stored low to high, one written length, per-pitch `tie_next` flag not yet used) and is checked by invariant 9. MusicXML writes the first pitch as a note and the others with `<chord/>`; MIDI writes one note per pitch. The oracle reads a chord as one row per pitch.
- The running octave is the last pitch written, inside a chord too; the leap hint looks only at the chord's first pitch (D6).
- `011-E0208` now tests grace notes (chords no longer arrive later), so grace notes say 0.7 in the code already; the rest of the version table is F42.
- Temporary until later features: a `~` in a chord says E0208 "ties with chords are not built yet" (F41), and an unclosed, empty or length-carrying chord gets a generic not-a-note error (F39). A note tied into a chord gives E0313 until F41.
- Evidence: verify PASS 1051/1051, selftest 6/6 at 4c9fd2f. Read: 027a IR (one chord event, three notes), 027f MusicXML (sharp on the first F, natural on the second F, `<chord/>` on the upper pitches), 027g MIDI (62, 66, 69).

## 2026-12-20 F39: chord errors

- Syntax errors E0110 (unclosed; the chord is read as closed at the end of the line, so one message), E0111 (a length inside the brackets; the pitch is read without it), E0112 (empty). Resolver error E0504 (same pitch, same sound spelled two ways, same line or space) at the later pitch, with the three messages from the contract. New test file `message_style_0_5.rs` checks the 0.5 codes so far (E0314, E0315, E0110, E0111, E0112, E0504); F40 and F41 add theirs.
- The temporary "not a note" errors for malformed chords from F38 are gone.
- Evidence: verify PASS 1087/1087, selftest 6/6 at 9d67378.

## 2026-12-20 F40: q

- `q` and `q/4` repeat the last chord of the line, as sounding pitches (not as written, so a changed sign in between does not leak in); signs are reprinted by the usual rules (030c: sharp in bar 1 once, again in bar 2). E0317 when no chord came before on the line; like E0301 it stops the bar checks so the contract's one-diagnostic fixtures hold. Spec R14 and E0317 added (small spec edit under D13).
- `q~` (tied repeat) waits for F41.
- Evidence: verify PASS 1117/1117, selftest 6/6 at d000576.
