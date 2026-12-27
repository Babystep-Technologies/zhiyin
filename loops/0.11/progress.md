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
