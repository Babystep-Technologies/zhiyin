# Progress, version 0.11

(2026-12-27) Contract drafted for Gate A; nothing built. Trial with 0.10: the Minuet (32 bars) and the Invention (22 bars), typed from memory, compile with no errors and no new syntax. zhiyin has never written beams except for grace notes, nor a final barline. Adding both to the MusicXML with a script made Verovio 6.4.1 draw the two pieces as an edition does. The beam rules of D1 were also tried on 18 bars in nine time signatures.

(2026-12-27) Renumbered from 1.0 to 0.11 at Marshall's request; 1.1 to 1.8 of the plan are now 0.12 to 0.19. The version line, the promise and the public release moved to 1.0. New F85: the compiler's messages name the new numbers.

(2026-12-27) Marshall approved the recommendations of Q1 to Q7 and asked for one free, complete piece each by Bach, Chopin, Mozart and Beethoven. Found and typed: Invention No. 1, K. 545 first movement, Ecossaise WoO 23, Prelude Op. 28 No. 5. Each compiles with 0.10. The first, second and fourth were compared by script with an independent encoding (2,194 notes), and doubtful places settled on scans. Surprising: Mutopia's K. 545 has bars 31 and 32 of the left hand an octave too high and a C for C sharp, and small notes before trills that the 1878 print does not have; its Prelude has one wrong note. Für Elise was not taken: sixteenth triplets (0.12). The reference and the conformance suite moved to 1.0.

(2026-12-27) Marshall chose Für Elise and Chopin's Nocturne in E flat instead of the Ecossaise and the Prelude. Both need 0.12's notation, so the draft keeps Bach and Mozart and asks Q8. The checked texts of the Ecossaise and the Prelude are in commit 4801431.

(2026-12-27) At Marshall's request the Mozart text (067a) has the dynamics printed in the 1878 edition: p, f and four crescendos and a decrescendo. All 1,404 notes and rests of the score are the same as before; it compiles with 0.10 without errors or hints. Some blocks now divide elsewhere (17 to 25, 26 to 32, 33 to 41, 42 to 48, 65 to 73), because a hairpin must close on its own line.

(2026-12-27) Gate A: Marshall approved the contract, with both texts and Q8 ("approve both texts and 0.12 plan, start on the beams").

(2026-12-27) F83 done: beams, in `crates/zy-musicxml/src/beams.rs`, and rule R33 in the spec. Evidence: verify PASS 7717/7717 at 9f5dfe6, selftest 17/17. The oracle works out the beams its own way; both agreed on 4,050 random pieces in 27 time signatures. 31 approved scores changed, only by beams. Surprising: the contract names no beat for `/32` and `/64` times, and two more details are open (Q9). The first page of the Mozart is grouped as in the 1878 print. Next: F84, the final barline.

(2026-12-27) F90 done, added at Marshall's request while F83 was built: a dynamic or hairpin on a piano is for the hand that writes it. Evidence: verify PASS 7777/7777 at 297a509, selftest 17/17; in 1,500 random piano pieces neither hand changed the other and the loudness read from the page equals the sound. Only the resolver changed: the score writer already knew the three placements. Q9 and Q10 answered.

(2026-12-27) F84 done: the final barline, on every part. Evidence: verify PASS 8301/8301 at 9ccbba7, selftest 17/17; the new check fails on the output of the compiler before it. 298 score snapshots changed by that one element. Marshall asked for new playground features (pause, a line that follows the music, play from a place, play a part, scrolling along); sketches come first. Next: F85.

(2026-12-27) F91 done, added at Marshall's request (Revision 2): the player along the bottom of the playground. Evidence: verify PASS 8312/8312 at dcd5b2c, selftest 17/17; the 118 older browser tests pass unchanged. In 1,232 random selections from 533 texts, the file played has exactly the chosen notes; over the Mozart and ten tunes the line never goes back. Surprising: when both hands strike one key together, pairing note-on with note-off lost one of them, so an unselected key would have sounded; each event is now matched by its own time. `tools/verify.py` requires P65 to P72 from F89 on. Next: F85.

(2026-12-27) F91 fixed: Marshall found that a selected part, and playing from a chosen note, did not work. Both, and Resume, were silent: their fade was not connected to the speakers. The tests had checked only which notes were sent; `player-sound.spec.mjs` now listens to the output. Evidence: verify PASS 8313/8313 at 701ac3f.

(2026-12-27) Marshall tried the player of F91 after the fix: "it works now". F85 done: the messages name 0.12 for tuplets and hidden rests, and no version for fingering on other instruments. Evidence: verify PASS 8313/8313 at 0922b6a, selftest 17/17; the seven snapshots changed by those words only. Left as it is, because D4 changes no other message: the internal check for one voice per staff still says "until 1.1" (`crates/zy-ir/src/lib.rs`); it can only appear through a bug in the compiler, and 0.12 removes it. Next: F86, the Bach.

(2026-12-27) F86 begun, waiting for Q11. The fixture 066a and its snapshots are ready but not committed, so that `main` stays green. Its expected notes were worked out from the approved text by a script that knows nothing of the compiler, and all 458 written notes agree with the Humdrum encoding. The compiler needs no change; the oracle cannot read the E4 that both hands strike in bar 13.

(2026-12-27) F86 done: Bach's Invention No. 1, fixture 066a, with Q11's change to the oracle. Evidence: verify PASS 8330/8330 at 25e4261, selftest 17/17. The compiler did not change. In the same run, at Marshall's request, Follow in the playground is on by default: writing a text used to put it aside before anything played (`follow-default.spec.mjs`). Next: F87, the Mozart.

(2026-12-27) F87 done: Mozart's Sonata K. 545, first movement, fixture 067a. Evidence: verify PASS 8346/8346 at 515b2a8, selftest 17/17. The compiler did not change. The expected notes, trills, dynamics and loudness were worked out from the approved text without the compiler; 1,277 of 1,278 written notes agree with the Humdrum encoding, and the other is the G sharp of bar 23 that the contract names. Surprising: checking this one piece takes minutes; Q12 proposes a faster way. Next: F88, every error with an example.

(2026-12-27) F88 done: `spec/errors.md`, 81 codes with an example each, and E0000 and E0001, which no text can cause; `crates/zhiyin/tests/errors_doc.rs` compiles every example and fails on a missing code, a wrong message or a wrong code (each tried). `spec/LICENSE` says CC BY 4.0. Evidence: verify PASS 8348/8348 at c4129b2, selftest 17/17. Also Q12's faster checks, and a taller source box in the playground at Marshall's request. Open: Q13, Marshall's pass over the messages. Next: F89, the playground for 0.11.

(2026-12-27) Q13 done (Revision 3): `zy` prints each message's advice, and three messages are clearer. F89 done: the playground's heading and All syntax say 0.11, and browser tests P61 to P64; `./verify` now requires P1 to P72. Evidence: verify PASS 8352/8352 at a95ad2b, selftest 17/17; with Q12's change the full run takes 174 seconds. The address stays `/v0.10/` until the version is set at Gate B. **Every feature of 0.11 passes.** Next: the independent evaluation.

(2026-12-27) The independent evaluation: no blocker, 3 major and 4 minor findings and 4 notes, all of the major ones in the player (`EVALUATION.md`). Fixed at ccefa38: E01, E02, E03, E05 and E06. Marshall approved all of Q14 and Q15 (Revision 4), done at c7d39db: one `sfz` between the staves when both hands have it (069a to 069c), E04, E07, E08, E09 and two selftest cases. E10 stays as it is. Evidence: verify PASS 8418/8418 at c7d39db, selftest 19/19. Surprising: with the lid closed on battery the Mac sleeps in the middle of a run, and browser tests time out. Next: `VERIFY.md` and Gate B.

(2026-12-27) Gate B, found by Marshall: `pp` and `ppp` on the piano sounded like another instrument. `rustysynth` leaves out the SoundFont's modulators, so the softest layer kept the overtones of `fff`. `crates/zy-synth/src/voicing.rs` writes them out as plain settings (Q16). Evidence: verify PASS 8418/8418, and `crates/zy-synth/tests/dynamics.rs`, which failed before. Surprising: a first measure, the middle of the partials, showed almost no difference; only the bands above 1.6 kHz did. Waiting for Marshall's ear.

## Gate B · 2026-12-27 · Marshall approved 0.11

"yes it sounds like one piano now, approve 0.11". The version is 0.11.0 and the playground builds to `/v0.11/`. The tag `v0.11.0`, which publishes it, waits for Marshall.

## Published · 2026-12-27 · v0.11.0

"yes, tag v0.11.0 and publish it". The tag is on a6e6b64 (CI green, 8418/8418). https://playground.zhiyin-lang.org opens `/v0.11/`; the older versions stay at their own addresses.
