# Version 0.6 progress

(2026-12-20) Contract drafted for Gate A; nothing built.

## F47 · 2026-12-20 · the interval speller and named chords

New `crates/zhiyin/src/chordname.rs` (qualities, alterations, bass, spelling by interval, unit tests); syntax reads `[C4 maj7 b9 bass E]` (`NamedSyntax`, `#11` lexed inside a chord only, E0113, E0114); the resolver spells a named chord out as pitches that always carry their accidental, so the key and earlier signs in the bar never change them (E0115 for a bass that is not in the chord). Fixtures 033a to 033m and the five errors; every new snapshot read: bass E gives keys 52 55 59 60, `[F4 maj]` in G major gives 65 69 72 with one natural sign.
Surprises, decided without stopping because each follows the contract's expected result: (1) the contract says `start` in section 6 is inside the bar, but the oracle counts from the beginning of the piece, so the fixtures' multi-bar starts are absolute (the contract sentence is wrong; see QUESTIONS Q6); (2) the progression 033k would give the leap hint H0301 at `[A m7]`, and the contract expects no diagnostic, so a chord name gives no leap hint; (3) the root as bass (`bass C`) changes nothing, which the contract does not say.
Evidence: verify PASS 1472/1472.

## F48 · 2026-12-20 · `let`

`let NAME = [chord]` at the top or at the start of a key scope (`syntax.rs`: `let_line`, `parse_chord` split out of the staff line parser, `Tok::Use`, `Tok::Equals`, scopes and blocks remember their scope; the lexer knows the names a file defines, so `tri/2.` and `tri~` are one token). The resolver spells every `let` where it is written (`define_lets`): plain letters take the scope's signature, the chord is stored with explicit alterations and octaves, so a use is lexical. `carry` turns a use into a chord; the running octave is the last pitch written in the definition. E0118 (place, value, length, tie, reserved or part name), E0316, E0319; an undefined lowercase word stays E0206. Fixtures 034a to 034f and the five errors; snapshots read: `dom` in G major is keys 62 66 69 72, the top-level `nat` in G major is 62 65 69 72, `hi/2 G/2` gives G5.
Decided without stopping: a top-level `let` resolves with no signature even when a header `key` line exists (the contract says outside every key); a name may be reused in different key scopes but not twice in one scope nor between a scope and the top. New test file `message_style_0_6.rs`.
Evidence: verify PASS 1544/1544, selftest 9/9.

## F49 · 2026-12-20 · printing names

Core IR: optional `name` on a chord (`ChordName{root, quality, text, bass, print}`, `PitchClass`), left out of the JSON unless it prints; invariant 11 (a bass names the lowest note), two unit tests. The syntax pass reads `chord-symbols on|off` (E0117) and `!sym`/`!nosym` after a named chord or a use (E0116); the resolver carries a `Label` on the spelled chord and builds the name (`q` has none). The MusicXML writer writes `<harmony>` (root, `<kind text="maj7">`, bass; no `<degree>`) before the chord's first note. Tools (approved at Gate A): `oracle.py` reads `<harmony>` itself (`expected.names`, `none`) and skips music21's `Harmony` objects when it reads notes; `verify.py` counts `harm` groups for `names N`. Selftest `000-harness-broken-names` (selftest 10/10). Fixtures 035a to 035e and the three errors; snapshots read: `<harmony>` appears only where printed, `Cmaj7/E` has a `<bass>`, `035a` has none.
Decided without stopping: names and note starts use the same absolute `start` as every note fixture (see Q6), so 035b's bar 2 names are at 1 and 3/2. `Item::Chord` is boxed for clippy.
Evidence: verify PASS 1842/1842, selftest 10/10.

## F50 · 2026-12-20 · message fixes

E02: a bad length after a chord's `]` is E0103 at the length (`[C4 E4]/3` gives 1:16) instead of E0206 plus E0110; the chord is then read with no length so nothing else follows. E07: `pno.rh.x:` is read as a staff, so the resolver says E0315, not E0105. E04 and E05: `zy play --soundfont` with an empty or non-SoundFont file says "is not a SoundFont", with a folder says "is a folder, not a file" (both exit 2; two tests in `crates/zy-cli/tests/play.rs`). Fixtures 036-E0103-chord-length and 036-E0315-dotted; snapshots read and equal to the contract.
Noticed, not changed: `[C4 E4]/2x` still says "`C/2x` is not a note" (E0104), with a `C` the person did not write. Not in the contract; worth a message fix later.
Evidence: verify PASS 1856/1856.

## F51 · 2026-12-20 · playground

"What's new" has a 0.6 section (named-chord, let, chord-symbols) above 0.5; P7 also requires those topics; new `playground/tests/named.spec.mjs` with P30 to P34; `tools/verify.py` requires P1 to P5 and P7 to P34. The page header still says 0.5: the version is set only at Gate B.
Surprise: the contract's named-chord example was two bars in one (E0402). Marshall chose to add a barline (Q7); the contract text is corrected in this commit.
Evidence: verify PASS 1861/1861.

## Fixes after the 0.6 evaluation · 2026-12-20

`loops/0.6/EVALUATION.md` found 1 blocker, 4 majors, 5 minors, 2 notes. Marshall's decisions (Gate B questions): `bass` is the lowest note, as a slash chord means (E01); a chord name's signs do not last to the barline, so `[C4 m]/2 E4/2` plays E natural (E05); an octave, length or tie after `bass` is an error (E02, E0115). Fixed: E01, E02, E03 (the kept SoundFont is checked by SHA-256 and named), E04 (empty path says so; a header-only file is named), E05, E07 (`let` may not take a part's name even if the part comes later, nor `melody`), E08 first half (`!sym` after a `let` name that is not a named chord is E0116). Fixtures 037a to 037c, 037-E0115-bass-octave, 037-E0118-part-later, 037-E0116-let-listed, and three `zy-cli` tests. Verify PASS 1906/1906.
Left for Marshall or the next version: E06 (a bass below C0 writes octave -1), E08 second half (`!sym !sym` message), E09 (cascade `[C4 bass E]`; `7b9` and `Maj7` give E0206), E10 (the IR name's `quality` field is not in D10), E11 (a tied chord prints its name twice), E12 (older messages).

## Gate B · 2026-12-21 · Marshall approved 0.6

Marshall approved 0.6 in the conversation ("I have verified 0.6 ship it"). VERIFY.md section 6, as recommended: the leftover minors (E06, E08 second half, E09, E12) move to 0.7; E10 keeps `quality` in the IR, to be added to the spec; E11 keeps the name printed on both halves of a tied chord. Version set to 0.6.0 (Cargo.toml, playground heading; the playground builds to /v0.6/). verify PASS 1906/1906, selftest 10/10. Tagged `v0.6.0` at Marshall's request ("ship it").
