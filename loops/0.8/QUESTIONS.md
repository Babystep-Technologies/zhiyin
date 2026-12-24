# Questions for Marshall, version 0.8

Each question has a recommendation, and the draft contract assumes it.

## Q1 · 2026-12-24 · Gate A · a space before the mark

`!tr` touches its note (`C5/4!tr`), so it is clear which note it belongs to, and `C5/4 !tr` is an error that shows the right way. But `!sym` (0.6) needs a space today, and touching is the error. **Recommendation:** ornaments touch; `!sym` and `!nosym` may be written either way, so "every `!` touches" is always right and old pieces still work. The alternative is to allow a space before ornaments too, which makes it easier to misread which note is meant.

## Q2 · 2026-12-24 · Gate A · how fast a trill is

**Recommendation:** about 12 notes a second at any tempo, evenly, filling the whole note (D6). One measured study gives pianists' average as 10.1 notes a second ([Performance of Piano Trills](https://www.academia.edu/116440221/Performance_of_Piano_Trills_Effects_of_Hands_Fingers_Notes_and_Emotions)); another gives a recorded Beethoven trill at 13.3 and an upper limit of about 12 to 14 ([Brown and Smaragdis](https://www.mit.edu/~paris/pubs/brown-smaragdis-jasa04.pdf)). These figures come from search summaries, not from reading the papers in full. The alternative is 10 a second, calmer. A trill that speeds up can come later.

## Q3 · 2026-12-24 · Gate A · which neighbour note

The white paper says the neighbour comes from the key. **Recommendation:** the key, and also any sign already written in that bar for the same letter and octave (D5), because that is how a player reads the page. In C.P.E. Bach's bar (fixture 045l) the two rules differ: the bar rule gives the prall on B a C natural, the key alone a C-sharp right after a C natural. What this cannot do is the raised seventh in a minor key; that needs a small sharp above the sign, left for a later version.

## Q4 · 2026-12-24 · Gate A · the trill's first note, and very short notes

**Recommendation:** `ornaments baroque` always starts on the upper note and `modern` always on the main note (D6). Two things to know:

- Teachers list exceptions, such as starting on the main note when the note before was already the upper one. That is the case in Mozart's bar (045k), where a G comes just before the trill on F. A choice for one note can come later.
- A trill on a very short note still plays at least 4 notes (3 in `modern`). On a sixteenth at ♩ = 120 each lasts 31 thousandths of a second, faster than a person plays; a pianist would play fewer. The alternative is to play such a note as `!prall` does.

## Q5 · 2026-12-24 · Gate A · where fingering works

**Recommendation:** the piano, and a piece with no `part` line, which already plays as a piano. For the violin, flute and cello it is an error that says it comes after 1.0.

## Q6 · 2026-12-24 · Gate A · fingers on repeated chords

**Recommendation:** `q` repeats a chord without its fingers or its ornament, and a chord named with `let` cannot have fingers: editions finger a chord once, not at every repeat. To finger such a chord, write it out in the bar.

## Q7 · 2026-12-24 · Gate A · the Core IR change and the protected tests and tools

Approval of D9 (the `ornament` and `finger` fields, invariants 13 and 14), and of the changes to seven approved fixtures, P7, `tools/oracle.py` and `tools/verify.py` in section 6 "Changed expectations". One difference from the white paper: the Core IR stores the neighbour notes beside the sign, instead of leaving the sound step to find them from the key. By Q3 the neighbour can depend on a sign earlier in the bar, and the Core IR holds only finished pitches. **Recommendation:** approve.

## Q8 · 2026-12-24 · Gate A · the Bach Invention

Fixture 044l is bar 1 of Bach's Invention No. 1, one of V1's two test pieces. The music21 corpus does not have it, so I wrote it from memory, with a mordent on the right hand's B. **Please check it against your edition**; some editions may print another sign there. If you have no edition at hand, **recommendation:** keep the fixture, since it is a fair test of the sound either way, but take Bach's name off it.

## Gate A · 2026-12-24 · Marshall

"the Bach bar is right, approved, start implementing". Q1 to Q7 are approved as recommended. Q8: Marshall checked bar 1 of the Invention, with the mordent on the right hand's B, so fixture 044l keeps Bach's name.

## Q9 · 2026-12-24 · F59 · an ornament after a chord written by name

The signs of a named chord do not last to the barline in zhiyin (0.6, R16): after `[C4 m]`, which holds an E-flat, a plain `E4` is E natural, and the score prints a natural sign to say so. In `melody: [C4 m]/2 D4/2!prall`, D5's rule ("the pitch a plain letter would have if written there") therefore gives the prall an E natural. But no E is printed there, so no natural sign is either, and a player looking at the E-flat just before would play E-flat. D5 also says a player reads it the same way; here the two halves disagree.

**Recommendation:** for an ornament, count the named chord's signs as in force, so the sound is what a player reads from the page. The alternative is to keep the rule for plain letters, which is what F59 does for now; no fixture covers it. It affects only ornaments next to an altered note of a named chord in the same bar.

**Answer (Marshall, 2026-12-24):** "yes to E♭". An ornament's neighbour follows every sign on the page, a named chord's too (fixture `044n-named-chord-signs`, R23).

## Q10 · 2026-12-24 · F63 · three approved snapshots hold a wrong source position

The Core IR records which stretch of the source each note came from. For a note with both a mark and a tie (`C5/2!tr~`, `C5/2^3~`), F59 and F61 record it too short, by the length of the mark: `C5/2!`. Three approved snapshots (`044f-tied`, `045h-trill-tied`, `046e-grace-and-tied`, the `ir` file of each) hold that wrong end position; I read them when I made them and did not notice. It is heard and printed correctly, but Spotlight marks half of the word and cannot tell where the tied note's second word starts, and an error message can quote `C5/1!` instead of `C5/1!tr`.

The fix is small and changes one number in each of the three files: `"end"` 13 to 19, 23 to 26, and 35 to 37. No note, score or MIDI file changes. **Recommendation:** approve the three changes, because the numbers were never right.

**Answer (Marshall, 2026-12-24):** "approve Q10 and Q11". The three snapshots are corrected in F63.

## Q11 · 2026-12-24 · F64 · a Spotlight test that ornaments will break

The approved test "in every tune and example, what lights up is what the sound file plays" (`playground/tests/spotlight.spec.mjs`, 0.7.1) compares the lit notes with the keys sounding in the MIDI file. The contract also says (D12) that an ornament's one printed note stays lit while it plays. While a trill on C plays its D, the file sounds D and the page lights C, so the test will fail as soon as F64 adds the ornament examples to All syntax. The contract does not list this test as changed.

**Recommendation:** for the comparison only, let the test read the sound of the example with its ornament signs (`!tr`, `!mordent`, `!prall`, `!turn`) taken out, so that it still checks every printed note, grace notes included, against the MIDI file. P46 covers what lights up during the ornament itself.

**Answer (Marshall, 2026-12-24):** "approve Q10 and Q11". The test changes in F64, as recommended.

The next three come from the evaluation (`EVALUATION.md`), where the inputs and causes are.

## Q12 · 2026-12-24 · evaluation, E03 · `!sym` on a tied chord

`[C4 maj7]/2!sym~ [C4 maj7]` is refused, and the message is false: "marks and slurs arrive in 0.9". Only `[C4 maj7]/2~!sym` works. The contract says that `!sym` may touch its chord like the other marks (D1) and that the `~` comes last (D2), but does not put the two together.

**Recommendation:** accept `[C4 maj7]/2!sym~`, so that `~` is last after every mark. `[C4 maj7]/2~!sym` keeps working, because people may have written it since 0.6 in the form with a space.

**Answer (Marshall, 2026-12-24):** "this should be errored, so B": `!sym~` stays an error, with a true message that shows `[C4 maj7]/2~ !sym`, the form with a space that Marshall asked about and that the documents show. The form without the space, `~!sym`, still works (D1). Fixture `035-E0109-sym-tie`.

## Q13 · 2026-12-24 · evaluation, E06 · a trill tied into a chord that holds its upper note

In `[C4 G4~]/2!tr [G4 A4]/2` the trill on G goes on through the second chord, striking A4 while that chord holds A4. It is one key on one instrument, so the held A stops after a moment, and nothing says so. When the trill's own chord holds the neighbour it is already an error (E0506).

**Recommendation:** make it E0506 too, at the ornament. No hand can hold a key and trill on it. The Core IR's invariant 13 would then also cover the notes of the chords a trill is tied into.

**Answer (Marshall, 2026-12-24):** "making it an error". It is about the trill only: a mordent, prall or turn is over at once. Fixture `045-E0506-tied-trill`; invariant 13 and R23 say it too.

## Q14 · 2026-12-24 · evaluation, E07 · a plain letter after a tie into `q` (since 0.5)

In `[Bb4 G4]/1~ | q/2 B4/2` the last B sounds B-flat. By rule A4 a sign carried by a tie does not count for later notes, so it should be B natural, and it is when the chord is written out instead of `q`. The bug is from 0.5; 0.8 made it visible, because an ornament there already uses B natural.

**Recommendation:** fix it now, in 0.8, with a new fixture. It changes the sound and the printed sign only in a piece that ties a chord with a sign into `q` and then writes the same letter in that bar.

**Answer (Marshall, 2026-12-24):** "fixing it". Fixture `030g-q-tied-sign`.
