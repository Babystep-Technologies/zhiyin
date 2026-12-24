# Version 0.7 progress

(2026-12-21) Contract drafted for Gate A; nothing built. A Verovio 6.4.1 spike drew short (slashed) and long (unslashed) grace notes from MusicXML `<grace>`; beams were not tried.

(2026-12-23) Contract revised before Gate A, following the implementation plan of 2026-12-22 in zhiyin-studio: the eight dynamic words are reserved (D12, F57: E0118, E0323, and E0208 messages for a dynamic, `!p`, a fingering and `^`); the playground feature is now F58 (P35 to P40). Two fixtures from real music in the music21 corpus: Clara Schumann's Polonaise Op. 1 No. 2, bar 1 (038l), and Mozart's K. 458, first violin, bar 3 (039g). The corpus has no Mozart or Chopin piano piece with grace notes. Mozart's appoggiatura is a written sixteenth, so a long grace may now keep its written length (D2, Q8), and a group of short graces prints without a slash (D8, Q7). Surprise: music21 reports every grace as slashed, including the 55 unslashed graces in K. 458 first movement (the raw MusicXML says otherwise), so the oracle must read the `slash` attribute from the XML itself, not through music21.

(2026-12-23) Marshall answered Q1 and Q3 to Q8 (QUESTIONS.md). The keywords are now `acciaccatura { }` and `appoggiatura { }`; every error column after the keyword was recomputed. An acciaccatura sounds 1/16 of a second rather than a fixed fraction of the bar (fixtures 038m and 038n at tempos 60 and 180); at tempo 120 the numbers are unchanged. No tutorial lessons before V1. Q2 (the default timing) asked again.

## Gate A · 2026-12-23 · Marshall approved the 0.7 contract

"approved the updated v0.7 version contract". Q2 as drafted (baroque default). Implementation starts with F53.

## F53 · 2026-12-23 · acciaccaturas

`acciaccatura { … }` in a bar (syntax `GraceSyntax`, parsed in `staff_line`; E0212 for no braces, an unclosed `{`, `grace` and near-miss spellings by edit distance; E0213, E0214; E0320 and E0321 checked per line after parsing, so each mistake is one error and the resolver never runs). The resolver carries the octave through grace pitches, gives one grace an eighth and a group sixteenths, applies the bar's accidentals, and emits `EventKind::Grace` events at the main note's time with orders -k..-1. Core IR: the `Grace` variant (length 0) and invariant 12 in `validate`. MusicXML: `<grace slash="yes"/>` alone, a beamed group with `<grace/>`; the accidental rule moved into one function shared by notes and grace notes; a chord name moves before the first grace note. MIDI: on the beat, `tempo` ticks each (1/16 of a second), capped at half of the main note's first piece. `tools/oracle.py` works out the same timing independently from the score's `<sound tempo>` and music21's grace notes. Spec: R19, E0212 to E0214, E0320, E0321, invariant 12.
Snapshots read: 038a D4 at tick 960 for 120 ticks and C4 at 1080 for 840; 038d four graces of 30 ticks; 038m 60 ticks at tempo 60, 038n 180 at tempo 180; 038h the tied E4 5640 ticks; 038b two beamed sixteenths, no slash; 038e the grace's sharp printed, the later F with none.
Evidence: verify PASS 2081/2081 at 3eb665b, selftest 11/11.
Surprises: (1) 038d and 038e have written rests, and the harness requires `expected.rests` wherever a score has rests (since 0.3); the contract lists only notes, so the two files were added with the rests as written in the inputs. (2) The contract gives no help line for E0212-unclosed, E0213-empty and E0321, so those messages have none.

## F54: appoggiaturas (2026-12-23)

- `appoggiatura { D5 }` is one long grace note, printed without a slash and played on the beat for the length it is printed with: half of its note, two thirds when the note has one dot, or the length written for it. E0214 (not shorter than its note), E0215 (more than one pitch), E0322 (before a 64th). Spec: R20 and the codes.
- The oracle reads each grace note's slash and printed length from the MusicXML itself, because music21 reports every grace note as slashed. A lone grace note without a slash is timed as an appoggiatura, so a wrong slash also fails layer 5.
- Evidence: verify PASS 2158/2158 at 96bffa7; selftest 11/11. The fixture checks ran 4 at a time from a throwaway driver around `tools/verify.py` (same checks, same report); the browser tests ran alone at the end.
- `expected.rests` was added for 039a, 039b, 039d and 039f (the harness needs it wherever a score has rests); the rests are those written in the inputs.
- Choice not spelled out in the contract: when the barline cuts the main note in two (H0401), the default length is taken from the first piece (D6), and a written length is compared with the note as written.
- To settle before `v0.7.0`: the live playground (0.6.1 to 0.6.3) comes from the branch `playground-brand`, which is not in this branch. Merge it first, or 0.7 loses the brand.

## F55: `ornaments baroque` and `ornaments modern` (2026-12-23)

- A header line, the Core IR field `ornaments` (`OrnamentStyle`, left out of the JSON when `baroque`, so no older snapshot changed) and E0119. With `modern`, acciaccaturas end where their note starts and the event before them is shorter; after a rest they use its silence; with nothing before them they stay on the beat. Appoggiaturas do not change. Spec: R21, E0119.
- The oracle reads the setting from the input's header line and works out the timing itself. Its "no sound inside a rest" check now ends a rest where grace notes borrowed from it begin (040c needs this); every other sound in a rest still fails.
- Evidence: verify PASS 2229/2229 at dd46ada; selftest 11/11 (fixture checks run 6 at a time, as in F54). Also 33 throwaway probes (ties, chords, rests, several graces in a row; tempos 97, 120 and 173): the MIDI equalled the oracle's timing in all of them.
- Choices not spelled out in the contract: (1) "half of that event's length" is half of what the event still sounds after its own grace notes, so it can never be used up; (2) a note tied from single notes counts as one event, at its full length; (3) `ornaments` with no value, or with a word after the value, is also E0119; (4) `ornaments` cannot name a chord (E0118), like the other header words.
- `expected.rests` was added for 040c and 040g, with the rests as written in the inputs.

## F56: the 0.6 leftovers (2026-12-23)

- E0505 for a `bass` below C0; E0116 "already marked"; E0113 for `[C4 bass E]`, `7b9` and `Maj7` with what to write; E0504 inside a name says which words give the two notes; E0206 for `dom/2` with no `let`; E0104 for a mark with no space before it. `zy-ir`: invariant 11 checks the quality, the text and the alterations of a name, with a test. Spec: R9, `ChordName`, invariant 11, the codes.
- Evidence: verify PASS 2290/2290 at 8db4eef; selftest 11/11. Fixture checks ran in 5 worker processes from a throwaway driver, and the browser tests on port 4273, because Marshall had a playground open on 4173 (same checks and tests).
- Rebased onto the merge of `playground-brand` (0.6.1 to 0.6.7), which came into main during this session; so the note under F54 about the brand is settled. One conflict, in the spec's R9: both texts kept, with `zhiyin` in lowercase.
- Small extensions in the same spirit as D11: `M7`, `M9`, `M`, `Major7`, `maj7#11`, `m7b9` and `b9#11` are also answered with what to write; two notes of a name on one line or space (`[C4 sus2 b9 bass G]`) get the same kind of E0504. The mark rule also covers `C4/1!sym`, which is two mistakes and so two errors (E0104, and E0116 because a note has no name).
- Left as it was: `[C4 E4]q` is still "`Cq` is not a note" (E12 mentions it, D11 does not).

## F57: reserved dynamic words (2026-12-23)

- `ppp pp p mp mf f ff fff` name neither a chord (E0118) nor a part (E0323). In a bar, a dynamic, `!p`, a fingering and `^` are E0208 with the version each arrives in. `F5/4` is still the note F. Spec: R22, E0323.
- Evidence: verify PASS 2340/2340 at 0d12f0e; selftest 11/11 (run as for F56). No existing snapshot changed.
- Q9: the contract missed that the 0.5 fixture `031c-E0208-mark` also used `!p`. Marshall approved changing its input to `!accent`; its expected message is the same.
- Choices not in the contract: a lone `f` in a bar adds the help "for the note F, write `F`" (`f4/4` is still E0101); `p/4` is the dynamics message too; the name suggested by E0323 follows the instrument (`vn`, `vc`, `pno`, else `fl`); after `let f = ...`, uses of `f` give no second error.
- The spec here and zhiyin-studio's `docs/grammar-and-core-ir.md` are the same file again; each had text the other lacked.

## F58: What's new for 0.7 (2026-12-23)

- The playground's "What's new" has a 0.7 section: `acciaccatura`, `appoggiatura` and `ornaments`, each with an example. Browser tests P35 to P40 are new, and P7 also requires the three topics.
- Evidence: `verify PASS 2346/2346` at `020cc1e`; selftest 11/11. The browser tests ran on port 4273 through a temporary config, because 4173 was in use; the fixtures ran in parallel through a throwaway wrapper around `tools/verify.py`. CI runs the plain `./verify`.
- The playground's MIDI reader gives seconds, so the tests turn them into ticks (1920 a second at the default tempo, 120).
- The version shown in the heading stays 0.6 until Gate B.
- All features of 0.7 are built. Next: the independent evaluation, then Gate B.

## After the evaluation: E01 to E08 and E10 (2026-12-23)

- `EVALUATION.md` found 2 major and 6 minor problems. Fixed: a broken note after a grace gives one error, not a second E0320 (E01); a `let` may again be named `grace`, `acciaccatura` or `appoggiatura` (E02); groups of mixed lengths have complete beams and hooks (E04); `Acciaccatura` with a capital is "did you mean" (E05); fingering inside a chord is one E0208 (E06); the spec's grammar has grace notes, and its `EventKind` has `Chord` and `Grace` (E08).
- Marshall's decisions (`QUESTIONS.md` Q10 to Q12, contract section 8): `ornaments` stays blocked as a chord name, now with one error (E03); at most 8 notes in an acciaccatura, else E0215 (E07); a second `ornaments` line is E0203 (E10).
- 11 new fixtures, `043*`. No existing fixture or snapshot changed.
- Evidence: a full run gave 2424/2427; the three failures were browser tests P17, P28 and P32 timing out while the machine was heavily loaded (load average 23). All 44 browser tests then passed on their own at the same code; selftest 11/11. The browser tests ran on port 4273 and the fixtures in parallel, as in F58. CI's plain `./verify` is the full check.
- With 8 notes, the tightest case (`ornaments modern`, between two 64ths that both have 8) still gives each grace note 2 ticks. (Corrected by the second evaluation: a rarer case still rounds to zero; see Q13.)
- Not changed: E09 (the oracle does not check beams), which would be a change to `tools/`; E11 is a note about process.

## After the second evaluation (2026-12-23)

- CI's plain `./verify` at `4ead435`: PASS 2427/2427, selftest 11/11.
- Fixed: a real E0320 is reported again when the unreadable word is a mark, a `~`, a bare dynamic or a rest (F2); fingering on a chord name's bass gives one error (F3); `Grace` and `acciaccatura2` are one E0212 (F4). Three new fixtures (`043-E0320-dynamic`, `043-E0208-bass`, `043-E0212-grace`), not in the contract; Marshall sees them at Gate B.
- Open: F1 is Q13, for Marshall. F5: `run` in 1.1 is what the plan already says; Marshall has not confirmed it for longer runs.

## F1 of the second evaluation: no time to borrow (2026-12-24)

- Marshall chose option C of Q13: with `ornaments modern`, a group that would round to nothing is played on the beat, from the main note. `crates/zy-midi`, `tools/oracle.py` and R21 say so; fixture `043e-no-time-before`. No existing fixture or snapshot changed.
- Evidence: CI's plain `./verify` at `b59113a` (before this change) PASS 2448/2448, selftest 11/11. For this change, locally: `cargo test`, the new fixture through every layer but the render, the 44 browser tests on port 4273 and the selftest 11/11. A sweep of 700 tight combinations (short notes before and after, 1, 5 or 8 grace notes, five tempos) had no stuck, overlapping or zero-length note. CI runs the full check on the commit.
- `VERIFY.md` is written. Next: Gate B.

## Gate B · 2026-12-24 · Marshall approved 0.7

Marshall approved 0.7 in the conversation ("keep 0.7 as it, and approve"), after `VERIFY.md` was given to them. The spelling of the two grace-note words stays (Q14). CI's plain `./verify` on the approved code, `f75eca9`: PASS 2456/2456, selftest 11/11. Version set to 0.7.0 (Cargo.toml, playground heading; the playground builds to `/v0.7/`); after that change `cargo test` and the 44 browser tests pass. No tag: `v0.7.0` publishes the playground and is made only when Marshall asks.

## Published · 2026-12-24

Marshall: "yes, tag v0.7.0 and publish once it's green". `v0.7.0` is on `ef318ad`, which is the approved 0.7.0 plus 0.6.8 (the Share button hidden, merged by another session); tagging the commit before it would have shown the button again. CI's plain `./verify` on `ef318ad`: PASS 2456/2456, selftest 11/11. Checked live: playground.zhiyin-lang.org opens `/v0.7/`, draws and plays a grace note, and `/v0.6/` still opens.
