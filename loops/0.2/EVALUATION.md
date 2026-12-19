# Version 0.2 evaluation

2026-12-19, at commit de9daa0. ./verify: PASS 574/574. ./verify --selftest: PASS 2/2.

## Summary

Version 0.2 is done as the contract defines it: I found no blocker and no major finding. The key maths, the key scopes, the 11 approved error fixtures, the courtesy rules and the MIDI are correct on every input I tried, music21 and mido agree on all of them, and the playground has no Feedback control and no email address. I found 4 minor findings (E01 to E04, error messages that mislead or cascade, and a missing IR check) and 5 notes (E05 to E09, decisions the contract leaves open and gaps in the harness). None changes a pitch, a time or a printed sign the contract fixes.

## Findings

### E01 · minor · F19 · A key scope written on one line gives a second, unrelated error
**Input:**
```
key G major { block 1 { melody: F4/1 } }
```
**Expected:** one error that says what is wrong (E0211, "inside a key scope, write blocks"), as the contract says errors must not cascade into noise (0.1 rule, applied here to E0211).
**Observed:** two errors, `E0211 1:15 inside a key scope, write blocks` and `E0211 1:1 this key scope has no closing '}'`. The `}` characters are on the line, so the second message is false. Same shape for `key G major { x` followed by a well-formed scope: one error (fine); the cascade appears only when the whole scope is on the key line.
**Kind:** code bug (error recovery)
**Suggested fixture:** the input above; expect the one `inside a key scope, write blocks` error and nothing else.

### E02 · minor · F19 · E0210's message does not fit several malformed keys
**Input and observed (all exit 1, one E0210 at 1:1 unless noted):**
```
key G major major     -> "`key` needs a tonic and a mode" (a mode is there; there is one too many)
key g major           -> same message (the lowercase tonic is the mistake)
key G Major           -> same message (the capital M is the mistake)
key G= major          -> 1:5 "a key's tonic has at most one `#` or `b`" (the sign is a natural, not two accidentals)
key G ♯ major         -> same message as the first (Unicode accidentals are out of scope, so no panic, but the message says nothing useful)
```
**Expected:** a message that names the real mistake. The contract fixes only the five listed E0210 cases, so this is outside what the fixtures cover; the help line "such as `key G major`" is useful in each case, the first line is not.
**Kind:** spec or contract gap (the contract does not say what each of these should report); the "at most one `#` or `b`" text for `G=` is plainly wrong.
**Suggested fixture:** `key G major major` expecting a message such as "`key` takes one tonic and one mode"; `key G= major` expecting a message that a key's tonic has no natural sign.

### E03 · minor · F19 · A `{` on its own line after `key` gives two E0207 errors about the wrong thing
**Input:**
```
key G major
{
 block 1 {
 melody: F4/1
}
}
```
**Expected:** one error that says the scope's `{` belongs on the `key` line (or the contract's E0211 "this key scope has no closing `}`"). The header `key G major` is accepted as a header, so the later `{` and `}` are stray.
**Observed:** `E0207 2:1` and `E0207 6:1`, both "a line starts with a header item, `block` or a staff name", with help "such as `melody: C4/4 D E F`". The message gives no hint that the brace is the issue. No score is produced.
**Kind:** spec or contract gap (the contract does not cover a brace on its own line)
**Suggested fixture:** the input above, expecting one E0211 at 2:1 whose help says to put `{` at the end of the `key` line.

### E04 · minor · F18 · Core IR `validate` accepts nonsense key spans, and the score writer prints them
**Input:** take `ir.json` from `key G major` and `melody: F4/1 | F4/1`, and change the key span (hand-edited, built with `zy build x.ir.json --out dir`):
```
{"from_bar":1,"key":{"tonic":"G","tonic_alter":1,"mode":"major"}}      -> <fifths>8</fifths>
{"from_bar":1,"key":{"tonic":"G","tonic_alter":100,"mode":"major"}}    -> <fifths>701</fifths>
[{"from_bar":2,"key":D major},{"from_bar":1,"key":G major}]           -> two <fifths>1</fifths> (the order is not checked; the later entry wins)
```
**Expected:** CLAUDE.md puts the Core IR invariants in `validate`; E0502 says a signature has at most 7 sharps or flats, and a timeline must be ordered. All three exit 0 with a MusicXML file that breaks the schema (`fifths` 701) or misprints.
**Observed:** exit 0, no diagnostic. The source language cannot reach these values (the parser stops at E0502), so this is the IR-input path only.
**Kind:** spec or contract gap (the spec's Core IR section lists no KeySpan invariants: ordered, from_bar within the staff's bars, |fifths| at most 7); also code (`validate` has no key checks).
**Suggested fixture:** an `.ir.json` fixture with an 8-sharp key, expecting an IR error, once Marshall approves the invariants.

### E05 · note · F20 · Courtesy sign at a key change (C1 across a scope)
**Input:**
```
key G major
part v violin
block 1 {
 v: F=4/1
}
key C major {
 block 2 {
  v: F4/1
 }
}
```
**Observed:** bar 1 F natural (required); bar 2 (new signature printed, fifths 0) F natural in parentheses. Rule C1 says "the first note of that letter and octave whose pitch is the key's own, in the bar after one that ended altered away from the key"; the code compares bar 1's end against bar 1's key and bar 2's note against bar 2's key, so it fires. Going back the other way (altered note at the end of a scope, then the old key) does not fire when the pitch is the old key's own.
**Expected:** the contract does not say whether "the key" in C1 means the key of the bar that ended, or the key of the new bar. Both readings are defensible; a new signature already tells the player the pitch.
**Kind:** spec or contract gap
**Suggested fixture:** the input above, with Marshall's choice of expected sign for bar 2.

### E06 · note · F18 · A scope whose key is `C major`, in a piece with no header key, reprints a C major signature
**Input:**
```
block 1 {
 melody: F4/1
}
key C major {
 block 2 {
  melody: F4/1
 }
}
```
**Observed:** MusicXML has `<key><fifths>0</fifths><mode>major</mode></key>` in bar 1 and again in bar 2, although nothing changed (no key and C major draw the same). K4 says the new signature is printed at the first bar of the scope, so this follows the contract's words; it is only redundant. Two scopes of the same key in a row print the signature once (checked).
**Kind:** spec or contract gap
**Suggested fixture:** the input above; expect either one `<key>` or two, as Marshall decides.

### E07 · note · F20 · A written sign equal to the key's own, after a bar that ended altered, prints in parentheses
**Input:**
```
key G major
melody: F=4/1 | F#4/1
```
**Observed:** bar 2's written `#` prints `<accidental parentheses="yes">sharp</accidental>`, so the author's own sign appears as a reminder in brackets. 013f says a written `#` equal to the key's own prints no sign when nothing precedes it; K5 says "a required sign is never also a courtesy sign" and does not mention a written but unneeded sign. The result is sensible (it is a C1 reminder, and the plain `F4/1` form gives the same), but the contract is silent.
**Kind:** spec or contract gap
**Suggested fixture:** the input above, with the sign Marshall expects.

### E08 · note · F20 · A stale comment says courtesy signs "arrive in 0.2"
**Observed:** `crates/zy-musicxml/src/lib.rs` line 6: "Courtesy signs (P3) arrive in 0.2." The code below it implements them. Documentation only.
**Kind:** code (comment)
**Suggested fixture:** none.

### E09 · note · harness · What `./verify` cannot see about 0.2
Read from `tools/verify.py`, `tools/oracle.py`, `tools/protect.py` and `playground/tests/privacy.spec.mjs`; I did not exploit any of it.
- Layer 5 compares only the printed sign's text, so a required sign and a courtesy sign look the same to it, and the `<fifths>` value is not compared at all. The approved snapshots are the only check of the parentheses and of the key signature (the contract says so in section 5). If a snapshot were regenerated by a commit that carried an approval line, nothing else would notice; `protect.py` does protect `tests/snapshots/*`, and `protect.py range 06fbb59 HEAD` reports no violation.
- P13 scans text files of the types `html mjs js css txt` under `dist/`. The WebAssembly file, JSON and image files are not scanned, so an address compiled into `zy_wasm.wasm` would pass. The contract's wording lists the HTML, scripts, style sheet, adapter and Verovio's NOTICE, so this matches the contract; it is a limit worth knowing. The address pattern is ASCII only and needs the `@` sign, so a spelled-out address would also pass.
- `playground/src/*` (the page, `whatsnew.mjs`, `app.mjs`) is not a protected path; the browser tests guard it.
- The repository still holds the lookalike MEI strings only in the contract, progress and test comments (described, not quoted, in this file). I searched all tracked files for address-shaped text outside Verovio's script: the only hit is a placeholder address on a reserved invalid domain, used for a temporary git repository in `crates/zhiyin/tests/harness_protection.rs`.
**Kind:** harness gap (informational)

## Checked and held

- **F18, key maths.** I built `key T mode` with the melody C D E F G A B C for all 21 tonics (C D E F G A B, each plain, `#`, `b`) in both modes, and compared the printed `<fifths>`, music21's pitches and mido's key numbers with music21's own key signature. All 30 keys that need at most 7 accidentals agree: `<fifths>` is right, every plain letter takes the right alteration, and the minor keys use the natural-minor signature (A# minor 7 sharps, Ab minor 7 flats, Cb major 7 flats, C# major 7 sharps). The 12 that need more are errors.
- **F18, scopes.** The header key applies outside scopes; the scope overrides it; the old key returns after the scope (013e, 013g, and a three-scope piece G, D, G: three `<key>` elements, bar numbers continue). A header `key G minor` together with a `key G major` scope is accepted. Two parts keep their own courtesy state and both get the signature. A part named `key` (`part key violin`, `key: F4/1`) works. A tab-separated key line, CRLF endings, no final newline, a BOM, a comment after the key line, and a comment after the scope's `}` all work.
- **F19, E0502.** All 12 too-large keys give E0502 at 1:5 with the right count ("would need 8 sharps" and so on) and the right same-sounding key in the help: Cb minor to B minor (2 sharps), D# major to Eb major (3 flats), Db minor to C# minor (4 sharps), E# major to F major (1 flat), E# minor to F minor (4 flats), Fb major to E major (4 sharps), Fb minor to E minor (1 sharp), G# major to Ab major (4 flats), Gb minor to F# minor (3 sharps), A# major to Bb major (2 flats), B# major to C major ("has no sharps or flats"), B# minor to C minor (3 flats). Every help is a real equal-sounding key, and none writes output.
- **F19, other codes.** The 11 contract fixtures match the section 6 table exactly in code, position, message and help (compared by script). Also checked: E0203 for a second `key` line, E0201 for a `key` line, `tempo` or `part` after music or inside a scope, E0311 in both orders (staff line first, scope first), E0312 with one error, E0211 for a missing `}`, extra text after `}`, a staff line inside a scope, and a stray `}` (E0207 as in 0.1). `key: C4/1` still reaches the staff-name error, not a key error. An empty scope compiles with no output and exit 0.
- **MIDI unchanged (K6).** A `key G major` piece and the same piece written with `F#4` and no key give byte-identical `score.mid`; no key meta-event appears; `git diff 06fbb59..HEAD` touches none of `zy-midi`, `zy-wasm`, `zy-cli`.
- **R9 with keys.** `key C# major` with `B9` gives E0501 "B#9 is above the highest MIDI note, G9" (so the key-derived alteration is checked); `Cb0` is MIDI 11 and `B#8` is 120; `F9` in G major is 126. No panic.
- **F20, courtesy.** Rules C1 and C2 behave as K5 says on: key and no key, natural and sharp and flat, three octaves (once each), a courtesy that expires after one bar, a required sign never also a courtesy sign (013h, 014e), a note the key itself alters (014d), a flat key (Bb with B natural, then B5 and B3 get courtesy flats), a minor key with a raised seventh (A minor G#, G natural), and two parts with separate state.
- **Agreement.** For about 40 of my own inputs (all the keys above, courtesy cases, three parts of scopes, tempo 999, a 1/64 bar at tempo 4) music21 (MusicXML) and mido (MIDI) give the same notes at the same times and with the same key numbers.
- **WebAssembly.** Ten of my new inputs (valid keys, E0502, a one-line scope, CRLF, a Unicode accidental, Cb0, B#9, courtesy) give byte-identical MusicXML, MIDI and diagnostics through `tools/wasm_check.mjs` and `zy build`.
- **No panics.** 2500 random token combinations built from `key`, braces, blocks, headers, accents and sharps: every run exits 0 or 1.
- **F21.** The What's new dialog lists 0.2 first with the three entries (key, key scopes, reminder signs); "Try it" on the key-scope example loads it and draws two key signatures (checked in Chromium). The text matches the contract.
- **F22.** `#feedback` has 0 elements, no `a[href^="mailto:"]`, the buttons are Share, What's new, the dialog's close and Try it, and Play. `grep` finds no `mailto` in `playground/src` or `dist`. Share then edit: the address bar follows; a reload restores the edited text. Round trips through a share link hold for an empty file, emoji and accents, 20000 characters, and many bars; CRLF is normalised to LF by the textarea (not a Zhiyin issue). Broken links (`#!!!`, `#abc`, truncated percent escapes, `#AAAA`, a valid-looking 5000-character fragment, `#%%%`) show "This link could not be opened" and an empty editor, with no page error. A `/v0.2/` path is 404 (the version path is still `/v0.1/`, see Gate B).
- **Playground behaviour with keys.** `key G major` draws one `g.keySig` with one `g.keyAccid` and no accidental; `key Cb major` and `key A# minor` draw 7 each; a broken edit (`key G dorian`) keeps the last good score, marks it stale and lists the E0210 problem. Two parts at tempo 999 compile and play; the phone width (375 px) has no horizontal scroll and draws the new key signature at the start of the second bar, with a reminder signature at the end of the first line.
- **Contract amendments.** `REQUIRED_BROWSER_TESTS` is now P1 to P5 and P7 to P13; `protect.py range` over 06fbb59..HEAD reports no unapproved protected change; the two changed 0.1 fixtures (002b, 002c) match the contract table.

## For Marshall at Gate B

Things only a person can judge:
- **How it looks.** The key signature at the start and at a change of key (flat and sharp keys, 7 accidentals, a minor key, a change at a line break). Whether the parentheses around a reminder sign are drawn clearly and close to the note (014a, 014c, 014f, 002b, 002c in Verovio). Whether a new key signature after a C-major change should print cancel naturals (Verovio's choice here was not part of the contract).
- **How it sounds.** `key G major` melodies and a scope change in playback (the F is sharp in the sound; MIDI is the same as writing the sharp).
- **Readability of the playground** at phone width, in the What's new dialog, and with a long problem list.
- **Wording.** Whether the E0210 messages in E02 are acceptable, and whether a one-line scope should say what is wrong with the line (E01).
- **Decisions the findings need.** E05 (C1 across a key change), E06 (a redundant `C major` signature), E07 (a written but unneeded sign after an altered bar), E04 (key-span invariants in the IR spec).
- **Release items.** The playground's page title still says "0.1" and the workspace version is still 0.1.0, so the build lands at `/v0.1/`; both change when the version is set to 0.2.0. `loops/0.2/VERIFY.md` is not written yet. Marshall's own deploy task still needs the Verovio LGPL notice confirmed (0.1 Q8).
