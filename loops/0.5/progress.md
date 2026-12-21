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

## 2026-12-20 F41: ties with chords

- Ties work between chords, per pitch or for the whole chord (`[C4 E4]/2~`, `q~`), and between a note and a chord in either direction (D8, as you decided). Core IR: `tie_next` on `Note` and on chord notes; invariant 10 (the next event has the same pitch; nothing left open). A tied note that is followed by another note is still one event with pieces, as in 0.4.
- MusicXML writes `<tie>` and `<tied>` per pitch (stop on the pitch that continues, start on the one that goes on); MIDI follows the tie links, so a tied pitch is one MIDI note. The oracle joins a tied piece to the row of the same pitch that ends where it starts.
- E0503 now has two more wordings ("`C4` is tied, but the next chord has no `C4`", and the same for a note); E0313 says "write the chord it joins" for a chord, and a tie on a whole chord with nothing to join is one message, not three. A stray `~` after a chord or inside one is E0109 as for notes.
- The F38 stopgaps (E0208 for ties in chords, E0313 for a note tied into a chord) are gone.
- New test file `message_style_0_5_ties.rs` (E0503, E0313, E0109 with chords, one diagnostic each). I added F40's and F41's cases as new files rather than editing `message_style_0_5.rs`, because editing an existing test file needs approval.
- Evidence: verify PASS 1183/1183, selftest 6/6 at 0a0c5d2.

## 2026-12-20 F42: housekeeping

- Every "arrives in" message now takes its version from one table in `syntax.rs` (hidden rests and tuplets 1.1, grace notes 0.7, ornaments 0.8, marks and slurs 0.9, tempo changes 0.9). The README example is `melody: C4/4 D E F`; the E0305 help already listed the piano (F37); `009b` and `011-E0208` were re-pointed in F37 and F38 because those features made the old versions wrong.
- Fixtures 031b to 031e. 031a is left out, as the contract says (011-E0208 is that test). 031d gives two diagnostics, one per parenthesis, not one: see QUESTIONS Q2 (does not block).
- Changed approved expectation: `011-E0203-tempo` help "0.9".
- Evidence: verify PASS 1207/1207, selftest 6/6 at acf5190.

## 2026-12-20 F46: playground, notation part

- What's new has a 0.5 entry (piano, chord, chord-q, chord-tie, with the contract's examples) and the 0.1 \`part\` text lists the piano. Browser tests P22 to P26 are in \`playground/tests/chords.spec.mjs\`; P7 requires the 0.5 topics; \`tools/verify.py\` requires P1 to P5 and P7 to P26.
- For P22, Verovio's markers: the brace is one \`g.grpSym\`; staves are \`g.staff\` per staff per bar (two bars of a grand staff give four \`g.staff\` in one \`g.system\`); a chord is \`g.chord\`. The contract's "two staves" is therefore checked as two bars with two staves each.
- The sound's browser tests are added with F44 and F45 (Revision 1). The playground heading stays 0.4 until Gate B.
- Evidence: verify PASS 1212/1212, selftest 6/6 at 6d55bd9.

## 2026-12-20 F43: sound spike

- RustySynth 1.3.8 builds to a 176 KB WebAssembly module and renders the same sound as the native build (identical loudness values); a 2.5 s piano piece takes 46 ms in Node and 66 MiB of memory. Loudness in 100 ms windows shows silence in rests and sound at notes, and different instruments differ. GeneralUser GS 2.0.3 (32 MB, free to use in software, own copy, sample-origin caveat) is the candidate; \`zy play\` can render to WAV and use the system player, so no audio crate. Details: \`SPIKE.md\`. Questions for Marshall: Q3.
- No product change. Verify unchanged (PASS 1212/1212 at 275a578). F44 and F45 wait for Q3 and Revision 1.

## F44 · 2026-12-20 · the synthesizer and `zy play`

New crate `zy-synth` (RustySynth 1.3.8, WAV writer, hand-written SHA-256, wasm exports), `zy play` (`--soundfont`, `--out`, system player, curl fetch with SHA check), `tools/fetch_soundfont.py`, fixtures 032a-d, layer 5b (listening check on all 82 fixtures with notes; floors 0.003 / 0.002 held without change), layer 7b-play, layer 10 sound equality, two selftest cases. CI caches the SoundFont.
Surprising: wasm and native samples differ by 1 step in about 5 of 264,600 samples, so D20 "byte for byte" became "within 1 step" (Q4, answer A). A clean-cache `zy play` download worked and matched the cached run.
Evidence: verify PASS 1327/1327, selftest 9/9.

## F45 · 2026-12-20 · SoundFont playback in the playground

`playground/src/sound.mjs` loads the zy-synth WebAssembly and the SoundFont once; `Player` renders the piece and plays one audio buffer (the oscillator tone is gone). The Play button has `data-state` idle / loading / playing; only the first Play shows loading (with the 32 MB size). P4 changed as Revision 1 says; P27 to P29 added; P7 requires the `sound` topic; footer and `NOTICE` carry the licence note; build copies the SoundFont to `dist/sounds/`; deploy builds zy-synth and publishes `sounds/` once for all versions.
Surprising: my first version showed `loading` on later Plays while rendering; P28 caught it, so loading now means the download only.
Not checked: the deploy workflow change has not run on GitHub; the version label stays 0.4 until Marshall approves 0.5.0.
Evidence: verify PASS 1330/1330, selftest 9/9.

## F41 fix (evaluator E01) · 2026-12-20 · a tie into `q`

The evaluator found that `[C4 E4]/2~ q`, `[C4~ E4]/2 q` and `q~ q` all gave E0313: the `q` branch threw away the open ties before matching them. Removed that line; fixtures 030d, 030e, 030f (tie into q, one pitch into q, q~ q) written first and watched fail. Snapshots read: a whole-note C4 and E4; E4 held across two chords; `q~ q` one half note.
Evidence: verify PASS 1351/1351 at 102fc58, selftest 9/9.

## Gate B · 2026-12-20 · Marshall approved 0.5

Marshall approved 0.5 in the conversation ("I approve 0.5 now"). Version set to 0.5.0 (Cargo.toml, playground heading; the playground builds to /v0.5/). verify PASS 1351/1351, selftest 9/9. No tag made; the hosted playground is only updated by a `v*` tag, which Marshall asks for.

## After Gate B · 2026-12-20 · Q5 answers

`zy play` says "nothing to play" for a file with no music (E03) and refuses `--out` equal to the input file (E06); two tests in `crates/zy-cli/tests/play.rs`. E11 left for later. E02, E04, E05, E07 not changed.
