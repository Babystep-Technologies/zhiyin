# Version 1.0 contract: two complete pieces, and a promise

**Status: DRAFT for Gate A (2026-12-27).** Nothing here is approved or built. The open choices are in `QUESTIONS.md`, Q1 to Q9; this draft follows the recommendation of each.

**Process:** the same loop as 0.1 to 0.10: a contract approved by Marshall (Gate A), one feature per session checked by `./verify`, an independent evaluation, then `VERIFY.md` and Gate B. Scope: "1.0" of the implementation plan and its slice S5. **Gate A approves F83 to F92 in full, the change to every approved score snapshot (D3), and the changes to tests and tools listed in section 6.**

## 1. Goal

Two pieces, complete, look like a printed edition and sound played: the Minuet in G and Bach's Invention No. 1. The language is written down in full, anyone can test a compiler against it, and a file that starts `zhiyin 1.0` keeps its meaning in every later 1.x. People can install `zy` with one line.

**What a trial showed (December 27).** Both pieces already compile with 0.10, with no new syntax. Their scores do not look like an edition for one reason: **zhiyin draws no beams**, so every eighth and sixteenth has a flag of its own. The plan says zhiyin decides beaming; no version ever listed it. The last barline is also a plain one. With the rules of D1 and D2 tried by a script on both pieces, Verovio drew them as an edition does.

## 2. In scope

- **Beams** (D1) and the **final barline** (D2).
- **The version line** `zhiyin 1.0` (D4) and what it promises (D5).
- **The two pieces**, note for note against an edition (D6).
- **The language written down**: the reference (D7), every error with an example (D8), the conformance suite (D9).
- **Playground** for 1.0 (D10) and **release** (D11).

## 3. Out of scope (later versions)

Everything in the plan's 1.1 to 1.8, in particular two voices, tuplets and pedal (1.1), repeat signs (1.2, Q2), the formatter and click-to-source (1.5). Also: clef changes (Q5); a `composer` line; choosing beams by hand; beams across a barline or between staves; stem directions, which Verovio chooses; the tutorial, the website and the public announcement (Q6); Homebrew, crates.io and Apple's signature (Q8); the lossless syntax tree and lasting note IDs (Q9).

## 4. Decisions (proposed)

| # | Decision | Proposal |
| --- | --- | --- |
| D1 | Beams (Q4) | The rules below. The score alone changes; the sound, the Core IR and the text do not |
| D2 | The final barline | The last bar of every piece ends with a thin and a thick line, on every part |
| D3 | Approved scores change | D2 changes all 280 score snapshots, and D1 those with short notes that join (at most 42). A script compares each old and new snapshot: they may differ only by added `<beam>` and `<barline>` elements. Its result goes in the commit |
| D4 | The version line (Q3) | `zhiyin 1.0`, the first line of a file (comments and empty lines may come before). It is optional: a file without it follows the rules of the program that reads it, so `melody: C4/4 D E F` stays a whole piece. A number newer than the program is an error, E0122. It prints nothing, sounds nothing and is not in the Core IR. `zhiyin` stays free as a name for a part or a `let` |
| D5 | The promise | A file that starts `zhiyin 1.0` and compiles keeps the same notes, lengths and marks in every 1.x. How they are drawn and how loud, long or fast they are played may improve. A change that breaks old files waits for `zhiyin 2.0`. Error texts may improve; error codes keep their meaning |
| D6 | The two pieces (Q1, Q2, Q5) | Section 6 has their text. **It was typed from memory and has not been checked.** Before Gate A is complete, Marshall names the edition and the notes, ornaments and signs are corrected to it. No fingers, slurs or dynamics that are an editor's and not the composer's |
| D7 | The reference | `spec/language.md`: the grammar, every rule and both readings, for 1.0 only, with no history. `spec/grammar-and-core-ir.md` stays as the design record. A test compiles every example in it |
| D8 | The errors | `spec/errors.md`: every code the compiler can give, with an example, its message and its help. A test fails if a code is missing or an example gives anything else. Marshall reads this list once, as the plan's "pass over error messages"; each wording they change is a revision of this contract |
| D9 | The conformance suite | The fixtures are the suite. `spec/conformance.md` explains the folders, and `tools/conformance.py <program>` tests any program that has zhiyin's `build <input> --out <dir>`: its diagnostics, and its notes read independently from its score and its sound |
| D10 | Playground | The heading says 1.0; What's new gains a 1.0 section. Old versions stay at their addresses, and old share links open as before |
| D11 | Release (Q6, Q8) | `README.md` says how to install: one line for macOS and Linux, one for Windows, both from the GitHub Release. The tag `v1.0.0` publishes the playground, as always; the release of the programs is started by hand. Both only when Marshall asks |
| D12 | Errors | New: **E0122**, a wrong version line. Wider: **E0203** when it is written twice, **E0201** when it comes after the music |

**The beam rules (D1).** They choose what most editions do and always let the reader see the beat.

1. Notes shorter than a quarter, next to each other on one staff and in one bar, are joined when they lie in the same beat. A rest, a quarter or a longer note ends the beam. A note alone keeps its flag. Each written piece of a tied note counts as a note; a chord counts as one.
2. The beat is a quarter in `/1`, `/2` and `/4`. In `/8` and `/16` with a multiple of 3 above, it is three of them. In the other `/8` it is two eighths, and in the other `/16` two sixteenths; with an odd number above, the last beat has three (5/8 is 2 + 3).
3. Plain eighths join across beats. In 2/4, 4/4 and every `/2`, neighbouring beats of nothing shorter or dotted join within each half note. In 3/4 they join across the whole bar, but only whole beats, so that `C/4. D/8 E F` does not look like 6/8.
4. Sixteenths have a second line, 32nds a third, 64ths a fourth. Where a neighbour in the beam has no such line, it is a short hook, by the rule already used for grace notes.
5. Grace notes between two notes do not break their beam, and keep their own.

## 5. Features

| ID | Feature | Fixtures and tests | Depends on |
| --- | --- | --- | --- |
| F83 | Beams (D1); the oracle works out the beams of every fixture by itself; one selftest case | `065a` to `065n`, selftest `000-harness-broken-beams` | none |
| F84 | The final barline (D2); the oracle checks it on every fixture | every fixture | F83 |
| F85 | The version line (D4) | `066a` to `066c`, all `066-E…` | none |
| F86 | The Minuet in G, complete | `067a` | F84 |
| F87 | Invention No. 1, complete | `068a` | F84 |
| F88 | Every error with an example (D8) | a test over `spec/errors.md` | F85 |
| F89 | The language reference (D5, D7) | a test over `spec/language.md` | F88 |
| F90 | The conformance suite (D9) | `tools/conformance.py` passes `zy` and catches the selftest fixtures | F89 |
| F91 | Playground for 1.0 (D10); `tools/verify.py` requires the new tests | P61 to P64 | F87 |
| F92 | Release (D11): README, versions, and a dry run that is green on all five platforms | the dry run | F90, F91 |

## 6. Expected results (to be approved)

### 065 beams (F83)

A new file, `expected.beams`, has one line for each bar and staff. Square brackets hold the notes under one beam. Every fixture is `melody:` on the default part.

| Fixture | Time | Bar | Beams |
| --- | --- | --- | --- |
| 065a 4/4 eighths | 4/4 | `C4/8 D E F G F E D` | `[C D E F] [G F E D]` |
| 065b after a rest | 4/4 | `r/8 D4 E F G/4 A` | `r [D E F] G A` |
| 065c off the beat | 4/4 | `C4/4. D/8 E F G/4` | `C D [E F] G` |
| 065d none to join | 4/4 | `C4/8 D/4 E/8 F/2` | `C D E F` |
| 065e mixed lengths, hooks | 4/4 | `C4/16 D E F G/8 F E/8. D/16 C D/8 E/16` | `[C D E F] [G F] [E D] [C D E]` |
| 065f 3/4 | 3/4 | `C4/8 D E F G A` | `[C D E F G A]` |
| 065g 3/4, not 6/8 | 3/4 | `C4/4. D/8 E F` | `C D [E F]` |
| 065h 6/8 | 6/8 | `C4/8 D E F/4 G/8` | `[C D E] F G` |
| 065i a siciliano | 6/8 | `G4/8. F/16 E/8 D/8. C/16 D/8` | `[G F E] [D C D]` |
| 065j 5/8 | 5/8 | `C4/8 D E F G` | `[C D] [E F G]` |
| 065k 2/2 | 2/2 | `C4/8 D E F G F E D` | `[C D E F] [G F E D]` |
| 065l a chord, a tie, a grace note | 4/4 | `[C4 E4]/8 D~ D acciaccatura { F4 } E C/2` | `[[C E] D D E] C`; the tie is drawn inside the beam |
| 065m sixteenths and 32nds | 4/4 | `C4/8 D/16 E/32 F G/4 C/2` | `[C D E F] G C`; line 1 on all four, line 2 on D E F, line 3 on E F |
| 065n two staves | 4/4 | `pno.rh: C5/8 D E F G/2`, `pno.lh: C3/4 D/8 E F/2` | rh `[C D E F] G`; lh `C [D E] F` |

Selftest: `000-harness-broken-beams` is 065a with a beam across the middle of the bar. `./verify --selftest` must catch it (17 checks).

### 066 the version line (F85)

| Fixture | Input | Result |
| --- | --- | --- |
| 066a | `zhiyin 1.0` ⏎ `melody: C4/4 D E F` | the same score, sounds and Core IR as without the line |
| 066b | `// my tune` ⏎ ⏎ `zhiyin 1.0` ⏎ `title "Tune"` ⏎ `melody: C4/1` | no diagnostics |
| 066c a part of that name | `part zhiyin violin` ⏎ `zhiyin: C5/1` | no diagnostics |

| Fixture | Input | Diagnostics |
| --- | --- | --- |
| 066-E0122-newer | `zhiyin 1.7` ⏎ `melody: C4/1` | E0122 1:8 "this piece is for zhiyin 1.7, and this is zhiyin 1.0", help "use a newer zhiyin; or write `zhiyin 1.0`, if the piece uses nothing newer" |
| 066-E0122-older | `zhiyin 0.9` ⏎ `melody: C4/1` | E0122 1:8 "the first version a file can name is 1.0", help "write `zhiyin 1.0`" |
| 066-E0122-number | `zhiyin one` ⏎ `melody: C4/1` | E0122 1:8 "`zhiyin` needs a version number", help "write `zhiyin 1.0`" |
| 066-E0122-first | `title "Tune"` ⏎ `zhiyin 1.0` ⏎ `melody: C4/1` | E0122 2:1 "`zhiyin 1.0` goes on the first line", help "move it above `title`" |
| 066-E0203 | `zhiyin 1.0` ⏎ `zhiyin 1.0` ⏎ `melody: C4/1` | E0203 2:1 "`zhiyin` is already set" |
| 066-E0201 | `melody: C4/1` ⏎ `zhiyin 1.0` | E0201 2:1, as for every header line |

### 067 and 068, the two pieces (F86, F87)

**Unchecked: typed from memory.** `expected.notes` will be the corrected text, note by note, written from the edition and not from the compiler's output. Least sure: the left hand of the Minuet's bars 25 to 29; in the Invention, the right hand of bars 11 and 12, and which notes have ornaments.

**067a**, Minuet in G (Petzold, long given to Bach), 32 bars, each half once (Q2):

```
title "Minuet in G"
time 3/4
tempo 112
key G major
final-rit on
part pno piano
block 1..8 {
  pno.rh: D5/4 G4/8 A B C5 | D5/4 G4 G4 | E5/4 C5/8 D E F | G5/4 G4 G4 | C5/4 D/8 C B4 A | B4/4 C5/8 B4 A G | F4/4 G/8 A B G | A4/2.
  pno.lh: [G3 B3 D4]/2 A3/4 | B3/2. | C4/2. | B3/2. | A3/2. | G3/2. | D4/4 B3 G3 | D4/4 D3/8 C4 B3 A3
}
block 9..16 {
  pno.rh: D5/4 G4/8 A B C5 | D5/4 G4 G4 | E5/4 C5/8 D E F | G5/4 G4 G4 | C5/4 D/8 C B4 A | B4/4 C5/8 B4 A G | A4/4 B/8 A G F | G4/2.
  pno.lh: B3/2 A3/4 | G3/4 B3 G3 | C4/2. | B3/4 C4/8 B3 A3 G3 | A3/2 F3/4 | G3/2 B3/4 | C4/4 D4 D3 | G3/2 G2/4
}
block 17..24 {
  pno.rh: B5/4 G/8 A B G | A5/4 D/8 E F D | G5/4 E/8 F G D | C#5/4 B4/8 C#5 A4/4 | A4/8 B C#5 D E F | G5/4 F E | F5/4 A4 C#5 | D5/2.
  pno.lh: G3/2. | F3/2. | E3/4 G E | A3/2 A2/4 | A3/2. | B3/4 D4 C#4 | D4/4 F3 A3 | D4/4 D3 C4
}
block 25..32 {
  pno.rh: D5/4 G4/8 F G/4 | E5/4 G4/8 F G/4 | D5/4 C B4 | A4/8 G F G A/4 | D4/8 E F G A B | C5/4 B4 A | B4/8 D5 G4/4 F | G4/2.
  pno.lh: B3/4 D4 B3 | C4/4 E C | B3/4 A G | D4/2 r/4 | D3/2 F/4 | E3/4 G F | G3/4 B2 D3 | G3/4 D G2
}
```

**068a**, Bach, Two-Part Invention No. 1, BWV 772, 22 bars, in the version without triplets:

```
title "Invention No. 1"
tempo 72
final-rit on
part pno piano
block 1..6 {
  pno.rh: r/16 C4 D E F D E C G4/8 C5 B4!mordent C5 | D5/16 G4 A B C5 A4 B G D5/8 G F!mordent G | E5/16 A G F E G F A G F E D C E D F | E5/16 D C B4 A C5 B4 D5 C B4 A G F# A G B | A4/8 D C5/8.!mordent D/16 B4 A G F# E G F# A | G4/16 B A C5 B4 D5 C E D B4/32 C5 D/16 G B4/8!mordent A/16 G
  pno.lh: r/2 r/16 C3 D E F D E C | G3/8 G2 r/4 r/16 G3 A B C4 A3 B G | C4/8 B3 C4 D E G3 A B | C4/8 E3 F# G A B C4/4~ | C4/16 D3 E F# G E F# D G3/8 B2 C3 D | E3/8 F# G E B2/8. C3/16 D/8 D2
}
block 7..14 {
  pno.rh: G4/8 r r/4 r/16 G4 A B C5 A4 B G | F#4/8 r r/4 r/16 A4 B C5 D B4 C5 A4 | B4/8 r r/4 r/16 D5 C B4 A C5 B4 D5 | C5/8 r r/4 r/16 E5 D C B4 D5 C# E | D5/8 C# D E F A4 B C#5 | D5/8 F#4 G# A B C5 D/4~ | D5/16 E4 F# G# A F# G# E E5 D C E D C B4 D5 | C5/16 A5 G# B A E F D G#4 F5 E D C/8 B4/16 A
  pno.lh: r/16 G2 A B C3 A2 B G D3/8 G F# G | A3/16 D E F# G E F# D A3/8 D4 C D | G3/16 G4 F E D F E G F4/8 E F D | E4/16 A G F E G F A G4/8 F G E | F4/16 Bb A G F A G Bb A G F E D F E G | F4/16 E D C B3 D4 C E D C B3 A G# B A C4 | B3/8 E D4/8. E/16 C B3 A G F# A G# B | A3/16 C4 B3 D4 C E D F E/8 A3 E4 E3
}
block 15..22 {
  pno.rh: A4/16 A5 G F E G F A G/2~ | G5/16 E F G A F G E F/2~ | F5/16 G F E D F E G F/2~ | F5/16 D E F G E F D E/2~ | E5/16 C D E F D E C D E F G A F G E | F5/16 G A B C6 A5 B G C6/8 G5 E D/16 C | C5/16 Bb4 A G F A G Bb A B= C5 E4 D C5 F4 B | [E4 G4 C5]/1!fermata
  pno.lh: A3/8 A2 r/4 r/16 E4 D C B3 D4 C# E | D4/2~ D/16 A3 B C4 D B3 C4 A3 | B3/2~ B/16 D4 C B3 A C4 B3 D4 | C4/2~ C/16 G3 A Bb C4 A3 Bb G | A3/8 Bb A G F D4 C Bb3 | A3/8 F4 E D E/16 D3 E F G E F D | E3/8 C D E F/16 D E F G/8 G2 | [C2 C3]/1!fermata
}
```

Both also have `expected.beams`. Marshall compares the two scores with the edition at Gate B, and listens to both.

### Changed expectations (approved by this contract)

| What | Before | After |
| --- | --- | --- |
| Every score snapshot | flags, a plain last barline | D1 to D3 |
| `tools/oracle.py` | does not read beams or barlines | works out both by itself and compares; reads `expected.beams` |
| `tools/verify.py` | browser tests to P60; 16 selftest checks | to P64; 17 checks |
| `spec/grammar-and-core-ir.md`, `spec/cli.md` | up to 0.10 | D1 to D5; the installing lines |

Every sound, Core IR and diagnostics snapshot stays as it is.

### Playground browser tests (F91)

| # | Steps | Expected |
| --- | --- | --- |
| P61 | Open All syntax | A 1.0 section above 0.10 with items `beams` and `version`; each example compiles with no errors |
| P62 | Type the 068a text | No errors; two staves, beams, a final barline; Play sounds |
| P63 | Highlight: select a note under a beam in the source, then click another in the score | The right note lights each time |
| P64 | Play 065a with Spotlight on | Each note under a beam lights in its turn |

What's new for 1.0, summary "Scores now have beams and a final barline, and a piece can say which zhiyin it is written for.": `beams` ("Beams": "Eighths and shorter notes are joined, beat by beat. There is nothing to write.", example `melody: C5/8 D E F G/16 F E D C/4`); `version` ("Version line": "Put it first, and the piece keeps its notes in every later 1.x.", example `zhiyin 1.0` ⏎ `melody: C4/4 D E F`).

## 7. Done means

F83 to F92 pass `./verify` with evidence; the evaluator's findings are fixed or accepted by Marshall; `VERIFY.md` is written; Marshall finds both scores right against the edition and both performances musical, and completes `VERIFY.md` at Gate B; the version is set to 1.0.0 in the same commit as their approval; the tag `v1.0.0` and the release of the programs are made when Marshall asks.
