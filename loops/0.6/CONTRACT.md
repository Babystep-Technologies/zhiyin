# Version 0.6 contract: named chords and `let`

**Status:** draft of 2026-12-21, waiting for Marshall at Gate A. Nothing below is built. Questions that need his answer are in `QUESTIONS.md` (Q1 to Q4); the contract assumes the answer written first in each.

**Process:** the same loop as 0.1 to 0.5: a contract approved by Marshall (Gate A), one feature per session checked by `./verify`, an independent evaluation, then `VERIFY.md` and Gate B. Scope: iteration 11 of the implementation plan (version 0.6; white paper sections 3a and 3b). **Gate A approves F47 to F52 in full, the Core IR change (D10), and the changes to approved tests and tools listed in section 6.**

## 1. Goal

A person names chords the way a lead sheet does. `[C4 maj7]/2` is C, E, G, B struck together; `[C4 maj7 bass E]` puts E at the bottom; `[G3 7 b9]` alters a chord. `let dom = [D4 F A C5]` gives a chord a name, and `dom/2.` plays it; a name written inside a key means what it meant where it was written (white paper 3a). The name can be printed above the staff when the writer asks (`chord-symbols on`, `!sym`, `!nosym`) and never otherwise. Sound is unchanged: a named chord sounds exactly like the same notes written out.

The score is unchanged for everything written before 0.6: every existing snapshot and fixture stays as it is, except the ones section 6 lists.

## 2. In scope

- **Named chords** (D1 to D6): `[C4 maj7]`, nineteen short qualities, alterations (`b5 #5 b9 #9 #11 b13 no3 no5`), a bass note (`bass E`), absolute roots, spelling by intervals (the interval speller), the running octave and length carrying as for notes.
- **`let`** (D7 to D9): `let dom = [D4 F A C5]` at the top of the file or at the start of a key scope; a name is used in a bar with a length (`dom/2.`); names belong to the key they were written in.
- **Printing names** (D10 to D12): `chord-symbols on|off`, `!sym`, `!nosym`; one optional field on the Core IR chord; MusicXML `<harmony>`.
- **New errors** (D3, D5, D8, D11): `E0113`, `E0114`, `E0115`, `E0116`, `E0117`, `E0118`, `E0316`, `E0319`.
- **Message fixes from the 0.5 evaluation** (D13, only if Q3 is yes): E02, E04, E05, E07.
- The playground's "What's new" gains the 0.6 syntax, with browser tests P30 to P34.
- **Tutorial lesson 10** (D14, only if Q4 is yes).

## 3. Out of scope (later versions)

Roman numerals and Nashville numbers and the `harmony key` (1.3); open voicings and `.up(M2)` transposition (1.2); `<degree>` elements in MusicXML (the alterations are in the printed text only); chord names mixed with notes (`[C4 maj7 D5]` is an error); notes of different lengths in a bracket (1.1); `let` for anything but one chord (phrases arrive in 1.2); `let` inside a block; names from other files (1.3); names printed for `q` repeats; `chord-symbols` inside blocks or key scopes (the header only).

## 4. Decisions needed at Gate A

| # | Decision | Proposal |
| --- | --- | --- |
| D1 | The named chord | Inside brackets: a root with its octave, a quality, any number of alterations, then optionally `bass` and a note. `[C4 maj7]`, `[G3 7 b9]`, `[C4 maj7 bass E]`. The root's octave carries as a note's does (R13); a named chord starts its line with an octave, as every pitch does (E0301) |
| D2 | Qualities | Nineteen, each with these intervals above the root: `maj` M3 P5; `m` m3 P5; `dim` m3 d5; `aug` M3 A5; `sus2` M2 P5; `sus4` P4 P5; `6` maj + M6; `m6` m + M6; `7` maj + m7; `maj7` maj + M7; `m7` m + m7; `m7b5` m3 d5 m7; `dim7` m3 d5 d7; `9` 7 + M9; `maj9` maj7 + M9; `m9` m7 + M9; `11` 9 + P11; `13` 9 + M13 (no 11); `add9` maj + M9. The digits are numbers, the rest are lowercase words, so the lexer already reads them |
| D3 | Quality errors | A long form (`major7`, `minor7`, `major`, `minor`, `min`, `dominant7`, `diminished`, `augmented`) is **E0113** with the short form as the help; any other word is E0113 with the list of qualities. A named chord that also lists a note (`[C4 maj7 D5]`) is **E0114** |
| D4 | Alterations | After the quality: `b5` `#5` replace the fifth; `b9` `#9` `#11` `b13` replace that degree if the chord has it and add it if not; `no3` `no5` remove that degree. Applied left to right. Any other word is E0113 ("is not a chord alteration"). `#11` and `#9` are read as one word only inside a named chord |
| D5 | The bass note | `bass E` after the quality and alterations: the chord note E, and every chord note above it in the stack, move down one octave, so the root keeps the octave written (`[C4 maj7 bass E]` is E3 G3 B3 C4). A bass that is not a chord note is **E0115** |
| D6 | Spelling | By intervals, letter by letter: C augmented is C E G-sharp (never A-flat), E-flat minor is E-flat G-flat B-flat. A chord name is absolute: the key signature never changes a named chord's notes, and the root is spelled as written (`[F4 maj]` in G major is F, A, C). This is white paper 3b, decisions 3 and 4 |
| D7 | `let` | `let NAME = [chord]` where the bracket is a listed chord or a named chord, with no length. At the top of the file (after the header lines) or at the start of a key scope, before its blocks. The name starts with a lowercase letter; it cannot be a part, a staff, a keyword, `q`, `r` or `bass`. A name is defined once (**E0316**). Anywhere else a `let` is **E0118**, as is a value that is not one bracketed chord or a bracket with a length |
| D8 | Using a name | In a bar, `dom/2.` plays the chord with that length; the length carries as for chords; `dom/2~` ties the whole chord; `q` repeats it. The running octave after a name is the octave of the last pitch written in its definition (for a named chord, the root). A lowercase word that is not defined stays **E0206**, as in 0.5 |
| D9 | Scope | A name written inside `key G major { }` is resolved there: plain letters in its brackets take that key's signature when it is defined (white paper 3a, rules 3 and 4), and the name is visible only in that key scope. A name written at the top, outside every key, resolves with no signature (plain letters are naturals) and is visible everywhere. Using a name outside its key scope is **E0319** |
| D10 | The Core IR (needs approval) | A chord gains one optional field, `name: Option<ChordName>`, left out of the JSON when absent, so no existing snapshot changes. `ChordName { root: {letter, alter}, text: String, bass: Option<{letter, alter}>, print: bool }`; `text` is the quality and alterations as written (`7b9`). New invariant 11: a name with a bass says the chord's lowest note has that letter and alteration. `compile(source)` keeps its signature. A chord written as notes, a `q`, and a note never have a name |
| D11 | Printing | `chord-symbols on` (a header line; `off` is the default and may be written) prints every named chord's name; `!sym` after a chord prints that one; `!nosym` hides that one; the mark is written after the chord and its length, separated by a space. A `q` repeat prints nothing. `chord-symbols` with another value is **E0117**; a `!sym` or `!nosym` that does not follow a named chord is **E0116**. Every other `!` mark stays E0208 |
| D12 | MusicXML | A printed name is one `<harmony>` before the chord's first note: `<root>` (step and alter), `<kind text="…">` with the MusicXML kind of D2 and the written `text` (`maj7`, `7b9`, `m7`), and `<bass>` when there is a bass. No `<degree>`. The kinds: maj major, m minor, dim diminished, aug augmented, sus2 suspended-second, sus4 suspended-fourth, 6 major-sixth, m6 minor-sixth, 7 dominant, maj7 major-seventh, m7 minor-seventh, m7b5 half-diminished, dim7 diminished-seventh, 9 dominant-ninth, maj9 major-ninth, m9 minor-ninth, 11 dominant-11th, 13 dominant-13th, add9 major. Verovio draws it as the root letter, the text and `/bass`; a spike on 2026-12-21 drew `Cmaj7/E` and `Am7` from this shape. The MIDI file is identical with or without printing |
| D13 | Message fixes (Q3) | E02: a bad chord length (`[C4 E4]/3`) is E0103 at the length, as for a note, with no E0206 or E0110. E07: `pno.rh.x:` is E0315, not E0105. E04: a SoundFont that is empty or not a SoundFont says which file and what to do; `zy play` also checks the cached copy's SHA-256 when it uses it. E05: `--soundfont` or `ZHIYIN_SOUNDFONT` naming a directory or an empty path says so, not "not found" |
| D14 | Tutorial lesson 10 (Q4) | The plan makes lesson 10 ("Chords by name") a feature of this version, but the tutorial site (T1, T2) does not exist yet. Proposal: build 0.6 without it, and add the lesson to T2 or the first version after T1. If you want it here, T1 and T2 come first |

## 5. Features

| ID | Feature | Fixtures and tests | Depends on |
| --- | --- | --- | --- |
| F47 | The interval speller and named chords (D1 to D6): the speller as a tested module, the lexer and syntax for `[C4 maj7 …]`, qualities, alterations, bass, running octave and length, E0113, E0114, E0115 | `033a` to `033m`, `033-E0113-long`, `033-E0113-unknown`, `033-E0113-alteration`, `033-E0114`, `033-E0115` | none |
| F48 | `let` (D7 to D9): the statement, key scoping, use in a bar, `q`, ties, E0316, E0319, E0118 | `034a` to `034f`, `034-E0316`, `034-E0319`, `034-E0118-value`, `034-E0118-place`, `034-E0118-length` | F47 |
| F49 | Printing names (D10 to D12): the Core IR field and invariant 11, `chord-symbols`, `!sym`, `!nosym`, MusicXML `<harmony>`, the oracle reading `<harmony>`, `names N` in the render check, one selftest case, E0116, E0117 | `035a` to `035e`, `035-E0116-listed`, `035-E0116-note`, `035-E0117`, selftest `000-harness-broken-names` | F47, F48 |
| F50 | Message fixes (D13, if Q3 is yes) | `036-E0103-chord-length`, `036-E0315-dotted`, `zy-cli` tests for E04 and E05 | none |
| F51 | Playground: What's new for 0.6 and browser tests P30 to P34; `tools/verify.py` requires P1 to P5 and P7 to P34 | P7 (changed), P30 to P34 | F47 to F49 |
| F52 | Tutorial lesson 10 (D14, only if Q4 is yes) | decided with Q4 | F51 and T2 |

## 6. Expected results (to be approved)

Notes lines are `staff bar start length pitch`; `start` is inside the bar, in fractions of a whole note. Every fixture is `melody:` on the default part unless it says otherwise. Time is 4/4.

### 033 named chords (F47)

**033a** `melody: [C4 maj7]/2 [A3 m7]/2`: bar 1, start 0, length 1/2: C4 E4 G4 B4; start 1/2, length 1/2: A3 C4 E4 G4.

**033b** `melody: [D4 m9]/1`: D4 F4 A4 C5 E5.

**033c** the triads, one per bar, each `/1`:
`melody: [C4 maj]/1 | [C4 m]/1 | [C4 dim]/1 | [C4 aug]/1 | [C4 sus2]/1 | [C4 sus4]/1 | [C4 6]/1 | [C4 m6]/1`

| Bar | Notes |
| --- | --- |
| 1 | C4 E4 G4 |
| 2 | C4 Eb4 G4 |
| 3 | C4 Eb4 Gb4 |
| 4 | C4 E4 G#4 |
| 5 | C4 D4 G4 |
| 6 | C4 F4 G4 |
| 7 | C4 E4 G4 A4 |
| 8 | C4 Eb4 G4 A4 |

**033d** the sevenths: `melody: [C4 7]/1 | [C4 maj7]/1 | [C4 m7]/1 | [C4 m7b5]/1 | [C4 dim7]/1`

| Bar | Notes |
| --- | --- |
| 1 | C4 E4 G4 Bb4 |
| 2 | C4 E4 G4 B4 |
| 3 | C4 Eb4 G4 Bb4 |
| 4 | C4 Eb4 Gb4 Bb4 |
| 5 | C4 Eb4 Gb4 Bbb4 |

**033e** the ninths and beyond: `melody: [C4 9]/1 | [C4 maj9]/1 | [C4 m9]/1 | [C4 11]/1 | [C4 13]/1 | [C4 add9]/1`

| Bar | Notes |
| --- | --- |
| 1 | C4 E4 G4 Bb4 D5 |
| 2 | C4 E4 G4 B4 D5 |
| 3 | C4 Eb4 G4 Bb4 D5 |
| 4 | C4 E4 G4 Bb4 D5 F5 |
| 5 | C4 E4 G4 Bb4 D5 A5 |
| 6 | C4 E4 G4 D5 |

**033f** spelling by intervals: `melody: [Eb4 m]/1 | [C#4 maj]/1 | [F#4 m7]/1 | [Bb3 7]/1 | [G4 maj7]/1`

| Bar | Notes |
| --- | --- |
| 1 | Eb4 Gb4 Bb4 |
| 2 | C#4 E#4 G#4 |
| 3 | F#4 A4 C#5 E5 |
| 4 | Bb3 D4 F4 Ab4 |
| 5 | G4 B4 D5 F#5 |

**033g** absolute roots: `key G major {` ⏎ `  block 1 {` ⏎ `    melody: [F4 maj]/1` ⏎ `  }` ⏎ `}`: F4 A4 C5 (the key does not make the root F-sharp).

**033h** alterations: `melody: [G3 7 b9]/4 [C4 7 #11]/4 [C4 maj7 no5]/4 [C4 7 b5]/4 | [C4 7 #5]/1`

| Bar | Start | Length | Notes |
| --- | --- | --- | --- |
| 1 | 0 | 1/4 | G3 B3 D4 F4 Ab4 |
| 1 | 1/4 | 1/4 | C4 E4 G4 Bb4 F#5 |
| 1 | 1/2 | 1/4 | C4 E4 B4 |
| 1 | 3/4 | 1/4 | C4 E4 Gb4 Bb4 |
| 2 | 0 | 1 | C4 E4 G#4 Bb4 |

**033i** the bass note: `melody: [C4 maj7 bass E]/2 [C4 maj bass G]/2`: start 0: E3 G3 B3 C4; start 1/2: G3 C4 E4.

**033j** the running octave: `melody: [C4 maj]/2 [G m]/2`: start 0: C4 E4 G4; start 1/2: G4 Bb4 D5 (the G takes the octave of the root before it).

**033k** the running length and octave through a progression: `melody: [D4 m7]/4 [G 7] [C maj7] [A m7]`, which is `[D4 m7]/4 [G4 7]/4 [C4 maj7]/4 [A4 m7]/4`; bar 1, starts 0, 1/4, 1/2, 3/4, each length 1/4: D4 F4 A4 C5; G4 B4 D5 F5; C4 E4 G4 B4; A4 C5 E5 G5.

**033l** `q` repeats a named chord: `melody: [C4 maj7]/4 q q q`: C4 E4 G4 B4 at 0, 1/4, 1/2, 3/4, each 1/4.

**033m** tie: `melody: [C4 maj7]/2~ [C4 maj7]/2`: one chord, start 0, length 1 (the tied chord is one sound): C4 E4 G4 B4.

**Errors** (each gives exactly the one diagnostic shown):

| Fixture | Input | Diagnostic |
| --- | --- | --- |
| 033-E0113-long | `melody: [C4 major7]/1` | E0113 1:13 "`major7` is not a chord quality", help "write `maj7`" |
| 033-E0113-unknown | `melody: [C4 wobble]/1` | E0113 1:13 "`wobble` is not a chord quality", help "the qualities are maj, m, dim, aug, sus2, sus4, 6, m6, 7, maj7, m7, m7b5, dim7, 9, maj9, m9, 11, 13 and add9" |
| 033-E0113-alteration | `melody: [C4 7 b8]/1` | E0113 1:15 "`b8` is not a chord alteration", help "the alterations are b5, #5, b9, #9, #11, b13, no3 and no5" |
| 033-E0114 | `melody: [C4 maj7 D5]/1` | E0114 1:18 "a named chord cannot also list notes", help "write every note, such as `[C4 E4 G4 B4 D5]`, or name them all, such as `[C4 maj9]`" |
| 033-E0115 | `melody: [C4 maj bass D]/1` | E0115 1:22 "`D` is not a note of this chord", help "the bass is one of the chord's notes: C, E or G" |

### 034 `let` (F48)

**034a** `let tri = [C4 E4 G4]` ⏎ `melody: tri/2 tri/2`: C4 E4 G4 at start 0 and at start 1/2, each 1/2.

**034b** in a key: `key G major {` ⏎ `  let dom = [D4 F A C5]` ⏎ `  block 1 {` ⏎ `    melody: dom/1` ⏎ `  }` ⏎ `}`: D4 F#4 A4 C5.

**034c** at the top, used inside a key: `let nat = [D4 F A C5]` ⏎ `key G major {` ⏎ `  block 1 {` ⏎ `    melody: nat/1` ⏎ `  }` ⏎ `}`: D4 F4 A4 C5 (no signature where it was written).

**034d** length carries, `q` repeats: `let tri = [C4 E4 G4]` ⏎ `melody: tri/4 q tri q`: C4 E4 G4 at 0, 1/4, 1/2, 3/4, each 1/4.

**034e** a name holds a named chord: `let ii = [D4 m7]` ⏎ `melody: ii/2 ii/2`: D4 F4 A4 C5 at 0 and 1/2, each 1/2.

**034f** the running octave after a name: `let hi = [C5 E5]` ⏎ `melody: hi/2 G/2`: start 0, length 1/2: C5 E5; start 1/2, length 1/2: G5.

**Errors** (each gives exactly the one diagnostic shown):

| Fixture | Input (line numbers count from 1) | Diagnostic |
| --- | --- | --- |
| 034-E0316 | `let tri = [C4 E4 G4]` ⏎ `let tri = [D4 F4 A4]` ⏎ `melody: tri/1` | E0316 2:5 "`tri` is already defined", help "choose another name; line 1 defines `tri`" |
| 034-E0319 | `key G major {` ⏎ `  let dom = [D4 F A C5]` ⏎ `  block 1 {` ⏎ `    melody: dom/1` ⏎ `  }` ⏎ `}` ⏎ `key C major {` ⏎ `  block 2 {` ⏎ `    melody: dom/1` ⏎ `  }` ⏎ `}` | E0319 9:13 "`dom` is defined in `key G major`, not here", help "define it inside `key C major`, or outside any key with every accidental written" |
| 034-E0118-value | `let x = C4` ⏎ `melody: C4/1` | E0118 1:9 "a `let` names one chord, written in brackets", help "write `let x = [C4 E4 G4]`" |
| 034-E0118-place | `block 1 {` ⏎ `  let x = [C4 E4]` ⏎ `  melody: C4/1` ⏎ `}` | E0118 2:3 "a `let` goes at the top of the file or at the start of a key scope", help "move it above `block 1`" |
| 034-E0118-length | `let tri = [C4 E4 G4]/2` ⏎ `melody: tri/1` | E0118 1:21 "a `let` names the notes, not a length", help "write the length where you use it, such as `tri/2`" |

### 035 printing names (F49)

Fixtures with `expected.names` list `staff bar start text` for every `<harmony>` in the MusicXML, read by the oracle independently (text is the root letter, `#` or `b` for its alteration, the written text, and `/` and the bass); `none` means no `<harmony>` at all. A fixture with `expected.render` `names N` also has N printed names in Verovio's SVG.

**035a** off by default: `melody: [C4 maj7]/1`: notes C4 E4 G4 B4; names `none`; render `names 0`.

**035b** on: `chord-symbols on` ⏎ `melody: [C4 maj7]/2 [A3 m7]/2 | [C4 maj7 bass E]/2 [G3 7 b9]/2`: names `melody 1 0 Cmaj7`, `melody 1 1/2 Am7`, `melody 2 0 Cmaj7/E`, `melody 2 1/2 G7b9`; render `names 4`. Notes: bar 1: C4 E4 G4 B4 at 0, A3 C4 E4 G4 at 1/2; bar 2: E3 G3 B3 C4 at 0, G3 B3 D4 F4 Ab4 at 1/2; each length 1/2.

**035c** `!nosym` hides one: `chord-symbols on` ⏎ `melody: [C4 maj7]/2 !nosym [A3 m7]/2`: names `melody 1 1/2 Am7`; render `names 1`.

**035d** `!sym` shows one: `melody: [C4 maj7]/2 !sym [A3 m7]/2`: names `melody 1 0 Cmaj7`; render `names 1`.

**035e** a name through `let`, and `q` prints nothing: `chord-symbols on` ⏎ `let ii = [D4 m7]` ⏎ `melody: ii/4 q ii q`: names `melody 1 0 Dm7`, `melody 1 1/2 Dm7`; render `names 2`. (`let` after a header line, before the staff line, is allowed.)

**Errors:**

| Fixture | Input | Diagnostic |
| --- | --- | --- |
| 035-E0116-listed | `melody: [C4 E4 G4]/1 !sym` | E0116 1:22 "`!sym` marks a named chord, and nothing before it is one", help "write the chord with a name, such as `[C4 maj]/1 !sym`, or remove the mark" |
| 035-E0116-note | `melody: C4/1 !nosym` | E0116 1:14 "`!nosym` marks a named chord, and nothing before it is one", help "write the chord with a name, such as `[C4 maj]/1 !nosym`, or remove the mark" |
| 035-E0117 | `chord-symbols maybe` ⏎ `melody: C4/1` | E0117 1:15 "`chord-symbols` is `on` or `off`", help "write `chord-symbols on`" |

**Selftest `000-harness-broken-names`** (a `.selftest` fixture): `chord-symbols on` ⏎ `melody: [C4 maj7]/1` with `expected.names` saying `melody 1 0 Cmaj` (wrong); `./verify --selftest` must catch it in the oracle.

### 036 message fixes (F50, only if Q3 is yes)

| Fixture | Input | Diagnostic |
| --- | --- | --- |
| 036-E0103-chord-length | `melody: [C4 E4]/3` | E0103 1:16 "`/3` is not a note length", help "lengths are 1, 2, 4, 8, 16, 32 or 64; tuplets arrive in 1.1" |
| 036-E0315-dotted | `part pno piano` ⏎ `pno.rh.x: C4/1` ⏎ `pno.lh: C3/1` | E0315 2:1 "`pno.rh.x` is not a staff of the piano", help "use `pno.rh` or `pno.lh`" |

E04 and E05 are tested in `crates/zy-cli/tests/play.rs`: a SoundFont file that is empty gives exit 2 and a message that names the file and says it is not a SoundFont; a directory given to `--soundfont` gives exit 2 and says it is a folder, not a file.

### Changed expectations (approved by this contract)

| What | Before | After |
| --- | --- | --- |
| `011-E0207` and every fixture with a `let`, `chord-symbols` or `!sym` line | none exists (they were errors E0207 or E0208) | the lines are valid; no existing fixture changes |
| Browser test **P7** | requires the 0.5 topics | also requires `named-chord`, `let`, `chord-symbols` |
| `tools/oracle.py` | no knowledge of `<harmony>` | reads `expected.names` and checks it against `<harmony>` independently |
| `tools/verify.py` | `expected.render` has `pages`, `notes`, `ties`; required browser tests P1 to P5, P7 to P29 | also `names N`; P1 to P5 and P7 to P34; the `.selftest` fixture above |
| `spec/grammar-and-core-ir.md` | chords sketched | the 0.6 grammar, D1 to D12, invariant 11 and the new codes |

### Playground browser tests

| # | Steps | Expected |
| --- | --- | --- |
| P30 | Open "What's new" | A 0.6 section above 0.5 with items `named-chord`, `let`, `chord-symbols`; each example compiles with no errors; "Try it" puts it in the editor |
| P31 | Type `melody: [C4 maj7]/2 [A3 m7]/2` | 8 `g.note` and 2 `g.chord`; no `g.harm` |
| P32 | Type `chord-symbols on` ⏎ `melody: [C4 maj7]/2 [A3 m7]/2 \| [C4 maj7 bass E]/2 [G3 7 b9]/2` | 4 `g.harm` whose texts are Cmaj7, Am7, Cmaj7/E, G7b9 (as Verovio draws them) |
| P33 | Type the 034b text and read the MIDI | No diagnostics; the MIDI keys are 62, 66, 69, 72 (the F is F-sharp) |
| P34 | Type `melody: [C4 major7]/1` | One error E0113 at 1:13 with help containing `maj7`; the last good score stays |

### "What's new" for 0.6 (F51)

A section `0.6`, summary "Named chords, and names for your own chords." with three items: `named-chord` ("Chords by name": text "Write a root, then a quality, inside brackets: [C4 maj7] is C E G B. Add alterations ([G3 7 b9]) or a bass note ([C4 maj7 bass E]). A chord name is absolute: the key never changes it.", example `melody: [D4 m7]/2 [G3 7]/2 [C4 maj7]/1`), `let` ("Name a chord": text "let dom = [D4 F A C5] gives a chord a name; write dom/2. to use it. A name written inside a key belongs to that key.", example `let tri = [C4 E4 G4]\nmelody: tri/2 tri/2`), `chord-symbols` ("Print the names": text "chord-symbols on prints every named chord's name above the staff; !sym and !nosym choose one. Sound is the same.", example `chord-symbols on\nmelody: [C4 maj7]/2 [A3 m7]/2`).

## 7. Done means

F47 to F51 (and F50, F52 if Q3 and Q4 say yes) pass `./verify` with evidence; the evaluator's findings are fixed or accepted by Marshall; `VERIFY.md` is written; Marshall completes it at Gate B; the version is set to 0.6.0 in the same commit as his approval, the playground builds to `/v0.6/`, and the tag `v0.6.0` is made only when Marshall asks.
