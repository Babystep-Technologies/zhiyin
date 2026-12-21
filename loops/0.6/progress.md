# Version 0.6 progress

(2026-12-20) Contract drafted for Gate A; nothing built.

## F47 · 2026-12-20 · the interval speller and named chords

New `crates/zhiyin/src/chordname.rs` (qualities, alterations, bass, spelling by interval, unit tests); syntax reads `[C4 maj7 b9 bass E]` (`NamedSyntax`, `#11` lexed inside a chord only, E0113, E0114); the resolver spells a named chord out as pitches that always carry their accidental, so the key and earlier signs in the bar never change them (E0115 for a bass that is not in the chord). Fixtures 033a to 033m and the five errors; every new snapshot read: bass E gives keys 52 55 59 60, `[F4 maj]` in G major gives 65 69 72 with one natural sign.
Surprises, decided without stopping because each follows the contract's expected result: (1) the contract says `start` in section 6 is inside the bar, but the oracle counts from the beginning of the piece, so the fixtures' multi-bar starts are absolute (the contract sentence is wrong; see QUESTIONS Q6); (2) the progression 033k would give the leap hint H0301 at `[A m7]`, and the contract expects no diagnostic, so a chord name gives no leap hint; (3) the root as bass (`bass C`) changes nothing, which the contract does not say.
Evidence: verify PASS 1472/1472.
