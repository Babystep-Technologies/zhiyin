# Version 0.8 progress

(2026-12-24) Contract drafted for Gate A; nothing built. Marshall asked for a Verovio test and the draft, and confirmed that ornaments keep the `!`.

- **Verovio 6.4.1 spike** (throwaway): the four signs, single fingers, chord fingering, finger changes, trill fingers and a finger on a grace note all draw in the right place from MusicXML, and the last test file passes the 4.0 schema. Two findings shape D10: a finger change must be one text (`4-5`), because two `<fingering>` elements stack like a chord, and the left hand needs `placement="below"` written.
- **Real music:** Mozart K. 545 (045k), C.P.E. Bach H. 186 (045l) and Clara Schumann Op. 1 No. 2 (046f) come from the music21 corpus. The Bach Invention (044l) is from memory (Q8).
- The expected notes were worked out by a script from the rules in D4 to D7. Every fixture input, with its marks removed, compiles on 0.7.2 with no errors or hints, and every error column was checked against its input.
- Surprise: Spotlight (0.7.1, another session) times grace notes by counting the MIDI file's notes, which ornaments would break. Hence D12 and F63.

## Gate A · 2026-12-24 · Marshall approved the 0.8 contract

"the Bach bar is right, approved, start implementing". All recommendations as drafted. Implementation starts with F59.

## F59: `!mordent` and `!prall` (2026-12-24)

- The sign is one field on the note or chord (`Ornament`, with its neighbour notes worked out by the resolver; invariant 13). The score prints the sign; `zy-midi` expands it last, after grace notes, ties and `ornaments modern` have settled what the note really sounds.
- The lexer takes the `!` marks out of a word, reads the note as before, and puts the ornament back, so every older rule for notes, ties and lengths still applies. All four names are read; `!tr` and `!turn` on a note are E0208 until F60.
- `tools/oracle.py` works out ornaments from the MusicXML alone (key, printed signs, tempo) and checks `expected.marks` for every fixture.
- `!sym` and `!nosym` may touch their chord. `C4/1!accent` now says marks arrive in 0.9; it was E0104 "is not a note".
- Evidence: `cargo test` and clippy; 350 fixtures through every layer including the render, 2586 checks; 341 WebAssembly comparisons; 53 browser tests on port 4273; selftest 12/12. Also 700 random pieces (nine keys, six tempos, both styles, chords, grace notes, ties): the MIDI file equalled the oracle's reading in all of them. CI's plain `./verify` is the full check.
- Two fixtures are not in the contract: `044m-past-the-barline` (the hint H0401 must keep the ornament in what it tells the person to write) and `044-E0216-chord-name`. `message_style_0_8.rs` checks the new messages. Fixtures with written rests have `expected.rests`.
- Open: Q9, an ornament next to an altered note of a named chord.
- Until F63, Spotlight may mark grace notes at the wrong time in a piece that also has ornaments.

**F59 passes:** CI's plain `./verify` at `c4933ad`, PASS 2983/2983, selftest 12/12.

## F60: `!tr` and `!turn` (2026-12-24)

- The trill fills its note with equal notes, no more than 12 a second, ending on the main note; `ornaments` chooses the first one. The turn plays three notes at trill speed and holds the fourth. Only `expand` in `zy-midi` changed for this; the oracle counts the notes its own way.
- Q9 answered (Marshall: "yes to E♭"): an ornament's neighbour follows every sign on the page, a named chord's too. The resolver keeps that separately from the rule for plain letters, which has not changed. Fixture `044n-named-chord-signs`, not in the contract.
- Evidence: `cargo test` and clippy; 365 fixtures through every layer including the render, 2705 checks; 356 WebAssembly comparisons; 53 browser tests on port 4273; selftest 12/12; 440 random pieces with all four signs, named chords and `q`, in all of which the MIDI file equalled the oracle's reading. CI's plain `./verify` is the full check.
- In the Mozart (045k) the trill has only 4 notes: an eighth at 132 lasts 0.23 seconds.

**F60 passes:** CI's plain `./verify` at `d1a17bd`, PASS 3117/3117, selftest 12/12. Marshall listened: "trill speed sounds right".

## F61: fingering on single notes (2026-12-24)

- `^3`, `^4-5` and `^3:below` on notes and grace notes are one field, `Finger` (invariant 14). The score prints it as one `<fingering>` text, above the right hand and below the left; `zy-midi` does not read it.
- The lexer takes `^` out of a word the way it takes `!name`, so a finger and an ornament come in either order.
- Fingers in and on chords, named chords, `let` names and `q` stay E0208 until F62.
- One error for one mistake: a finger that is written wrongly is not looked at again. This also removed a second, misleading error from `C4/1!tr/2`.
- Evidence: `cargo test` and clippy; 379 fixtures through every layer including the render, 2811 checks; the WebAssembly comparison; 53 browser tests on port 4273; selftest 12/12; 240 random piano pieces, in all of which the MIDI file was byte for byte the one without fingers and every finger was printed once. CI's plain `./verify` is the full check.
- `fingering_messages.rs` is new and not in the contract: 15 mistakes with a finger, one error each.
- To judge at Gate B (D10): a number can touch its note's stem.

**F61 passes:** CI's plain `./verify` at `22a1a14`, PASS 3237/3237, selftest 12/12. Marshall looked: "fingering looks right".

## F62: fingering in chords (2026-12-24)

- Each written-out note of a chord may have a finger; `ChordNote` gains `finger`, and invariant 14 covers it. `q` repeats the chord without them.
- E0217 for a finger after the `]`, on a named chord, in or on a `let` name, on `q`, and on a chord note that a tie leads into. One error for each chord, at the first finger. The contract gives no text for `q`: "a chord repeated with `q` has no fingers", help "write the chord out again to finger it".
- Also fixed: a finger on a single note held by a tie from a chord (`[C4]/2~ C4^2`) was accepted; it is E0217 now.
- Evidence: `cargo test` and clippy; 385 fixtures through every layer including the render, 2858 checks; 376 WebAssembly comparisons; 53 browser tests on port 4273; selftest 12/12; 240 random piano pieces with fingered chords, in all of which the MIDI file was byte for byte the one without fingers and every finger was printed once. In a drawn page both hands stack the numbers with the top note's on top. CI's plain `./verify` is the full check.
- `chord_fingering.rs` is new and not in the contract: 17 mistakes, one error each.

**F62 passes:** CI's plain `./verify` at `c9c6ac2`, PASS 3290/3290, selftest 12/12.

## F63: Spotlight with ornaments (2026-12-24)

- The timeline takes grace-note times from the notes before ornaments are played (`written_notes` in `zy-midi`). Before, a grace note after a trill could light up during the trill. An ornament stays one word and one printed note for as long as its note.
- Its test found a wrong source position from F59: a note with both a mark and a tie was recorded without its last characters (`C5/2!` for `C5/2!tr~`). Fixed in the lexer. Error messages that quote such a note are right now too. Three approved `ir` snapshots each change one number (Q10, approved by Marshall).
- P46 and two more browser tests (grace notes after ornaments; a tied trill) are in `spotlight-ornaments.spec.mjs`.
- Evidence: `cargo test` and clippy; 385 fixtures through every layer including the render, 2858 checks; 376 WebAssembly comparisons; 56 browser tests on port 4273; selftest 12/12. CI's plain `./verify` is the full check.
- For F64: the Spotlight test over every example changes as Q11 says (approved by Marshall).

## F64: the playground for 0.8 (2026-12-24)

- All syntax has a 0.8 section with the contract's four items. The heading stays 0.7 until Gate B.
- P41 to P45 are in `ornaments.spec.mjs`; P7 also asks for the four topics; `tools/verify.py` requires P1 to P5 and P7 to P46. All of this is in the contract.
- The Spotlight test over every tune and example reads the sound without the ornament signs (Q11, approved by Marshall).
- Evidence: 61 browser tests on port 4273; `cargo test`; selftest 12/12. The compiler has not changed since F63. CI's plain `./verify` is the full check.
- All features of 0.8 are built. Next: the independent evaluation, then `VERIFY.md` and Gate B.

**F63 and F64 pass:** CI's plain `./verify`, PASS 3293/3293 at `111b342` and PASS 3298/3298 at `30049f0`, selftest 12/12 for both. All six features of 0.8 pass.

## Evaluation (2026-12-24)

- The evaluator (`EVALUATION.md`) found no wrong note, sign or finger: 0 blocking, 2 major, 5 minor, 3 notes. All were reproduced before anything changed.
- **Fixed:** E01 (the barline hint wrote a finger twice), E02 (a `~` between two marks is E0109; a second length says so), E04 (every help in its table), E05 (all but the inputs below), E08 (one phrase in the spec's E0118 row), and `!pralltrill` from E10. `evaluation_0_8.rs` checks 22 mistakes, one error each with its exact help, and that the barline hint compiles.
- **Still two errors (E05), for Marshall to accept:** `[C4 E4]!sym!tr/1`, `melody^3: C4/1` and `C4/1! tr`.
- **Not changed (E09):** the oracle does not look at `long="yes"` on a prall, which the compiler never writes; `!inverted` still says marks arrive in 0.9.
- **Waiting for Marshall:** E03, E06 and E07 (Q12 to Q14).
- Evidence for the fixes: `cargo test` and clippy; 385 fixtures through every layer including the render, 2858 checks; 376 WebAssembly comparisons; 61 browser tests; selftest 12/12; 45,000 broken lines with no crash; 60 random pieces with ornaments and 120 with fingers. No approved fixture or snapshot changed.

**Q13 and Q14 (2026-12-24), as Marshall answered:** a trill tied into a chord that holds its upper note is E0506 (E06), and a sign that a tie carries into `q` no longer lasts for later notes (E07, from 0.5). Two new fixtures, `tied_trill.rs` and an invariant test; no existing fixture or snapshot changed. In 2,357 random pieces `q` gave the same score and MIDI file as the chord written out. Q12 (`!sym~`) is still open.

**Q12 (2026-12-24), as Marshall answered (B):** `[C4 maj7]/2!sym~` stays an error, now E0109 "the `~` comes before `!sym`", with the chord in the form with a space as help; `[C4 maj7]!sym/2` is E0116 in the same way. Fixture `035-E0109-sym-tie` and `sym_order.rs` are new; no existing fixture or snapshot changed. `VERIFY.md` is written, and each of its samples and mistakes was compiled. The three inputs left from E05 are a box in it. Next: Gate B.

**Q12 fix passes:** CI's plain `./verify` at `efa2ed6`, PASS 3323/3323, selftest 12/12.

## Gate B · 2026-12-24 · Marshall approved 0.8

Marshall approved 0.8 in the conversation ("looks great! Approve!"), after `VERIFY.md` was given to them and after playing bars 1 to 12 of Mozart's K. 545 in the playground. E05 (three inputs), E09 and E10 stay as `VERIFY.md` section 4 lists them. There will be no `grace { }` as a short form (Marshall: "no leave it"). Version set to 0.8.0 (Cargo.toml, playground heading; the playground builds to `/v0.8/`). No tag: `v0.8.0` publishes the playground and is made only when Marshall asks.

## Published · 2026-12-24

Marshall asked for the tag and the publish ("yes please"). `v0.8.0` is on `5adbe2f`. CI's plain `./verify` there: PASS 3323/3323, selftest 12/12, on the second attempt; the first stopped while rustup was updating `stable` on the runner (`detected conflict: 'bin/cargo'`), before any code was built. Marshall decided that Rust stays on `stable`, not pinned. Checked live: playground.zhiyin-lang.org opens `/v0.8/`; the ornament, Spotlight-ornament and playback browser tests (9) pass against the live page; `/v0.7/` and `/v0.6/` still open.
