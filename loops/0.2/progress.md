# Progress, 0.2

## 2026-12-03 Draft contract

- Drafted `CONTRACT.md` and `features.json` (status: draft) for Gate A, from the implementation plan (iteration 5), the spec's key and accidental rules, and the deploy moved from 0.1 (Q9).
- Expected results were worked out by hand from the rules; none of the fixtures exists yet.
- Hosting (Q1): Marshall sets it up himself, outside the plan; deploy left the contract. Open: Marshall's approval of the contract.

## 2026-12-19 Gate A: 0.2 approved

- Marshall approved the contract ("approve 0.2"), including K1 to K7 and the two changed 0.1 expectations (`002b`, `002c`). Hosting stays outside the plan (Q1).
- **Next:** F18, the `key` header and key scopes.

## 2026-12-19 F18: the key header and key scopes

- **Changed:** the parser reads `key G major` (header) and `key D major { block … }` (scope); each block carries the key of its scope. The resolver picks the key per block (scope, else header, else none), builds the IR's key timeline, and gives plain letters the key's alteration (A1). The MusicXML writer prints `<key>` at bar 1 and wherever the key changes, and starts each bar's accidental check from the key. `Key::fifths` and `Key::alter_for` are new pure helpers in `zy-ir`; no IR type or invariant changed (`Staff.keys` already existed, empty). MIDI is unchanged (K6).
- **Evidence:** `./verify` PASS 470/470 and `--selftest` PASS 2/2 at d566f2f. The nine `013*` fixtures pass layers 2 to 7, 9 and 10. All 35 new snapshots were read: key signatures `1, 1, -2, 1 minor, 0/1/0, 2, 1/0, 1` match the contract; printed signs match its tables; no existing snapshot changed.
- **Surprises:**
  - The parser already contains the F19 diagnostics (E0210, E0211, E0312, E0502, and E0201, E0203, E0311 for key lines), because a malformed `key` line has to produce some error. They have no fixtures yet; F19 adds them from the contract and watches for any that differ.
  - The contract is silent on a natural sign as a tonic (`key G= major`). It gets E0210 with the "at most one `#` or `b`" message, the conservative reading of K3; no fixture covers it.
  - A `key` scope's closing `}` followed by text, or text after the opening `{`, has no contract message; both use E0211 wording.
- **Next:** F19, the key errors.

## 2026-12-19 F19: key errors

- **Changed:** only fixtures and snapshots. The eleven `015-*` fixtures were copied from the contract; the parser written in F18 already gave each approved diagnostic exactly (layer 6 passed on the first run, so there was no failing state to watch; the missing snapshots were the only failure).
- **Evidence:** `./verify` PASS 536/536 and `--selftest` PASS 2/2 at e1c9e5f. Each of the 11 new snapshots holds the single approved diagnostic and nothing else; no existing snapshot changed.
- **Checked by hand, not fixtured:** the enharmonic help for `key B# major` ("C major sounds the same and has no sharps or flats"), `Fb major` (E major, 4 sharps) and `Db minor` (C# minor, 4 sharps); `key G= major` gives E0210.
- **Next:** F20, courtesy accidentals, which also changes the approved `002b` and `002c` expectations (K5, K7).

## 2026-12-19 F20: courtesy accidentals

- **Changed:** the MusicXML writer now prints a courtesy sign, `<accidental parentheses="yes">`, when a note needs no sign but (C1) it is the first note of its letter and octave in a bar after one that ended altered away from its key, or (C2) it is the first of its letter and octave in a bar in which the same letter was already altered in another octave. A required sign is never also a courtesy sign. Only the writer changed: pitches, the IR and MIDI do not.
- **Approved changes to 0.1:** `002b` (F5) and `002c` (bar 2 F4) changed their printed sign from `-` to `natural`, with their MusicXML snapshots (one added line each), as the contract lists. Their commit carries `approved-by: Marshall`. No other existing snapshot changed.
- **Evidence:** `./verify` PASS 572/572 and `--selftest` PASS 2/2 at 0a6c0ca. Six new fixtures (`014a` to `014f`); the schema check accepts the `parentheses` attribute. I also rendered `014a` and `014c` with Verovio and looked: the reminder shows in parentheses, once.
- **Limit:** layer 5 compares the sign's text only, so a courtesy sign and a required one look the same to it; the parentheses are checked by the snapshots and by eye.
- **Next:** F21, the playground's "What's new" for 0.2 and browser tests P11 and P12.

## 2026-12-19 F22 added; live v0.1 taken offline

- **Q2 (Marshall):** approved F22 (no Feedback button, no email in the playground) and taking the live `/v0.1/` offline. The contract and `features.json` now list F22 (P13; P6 deleted, P8 trimmed). The commit carries `approved-by: Marshall`. F22 is built after F21.
- **Takedown, done:** deleted `v0.1/` from the archive bucket; replaced the bucket's root page with a plain placeholder and published it to the Firebase site through its REST API; deleted Firebase's older stored version; removed public read from the bucket. Checked: `playground.zhiyin-lang.org/v0.1/` is 404, the bucket address is 403, and no served file contains an email address.
- **Not touched:** the email is still in git history and the `v0.1.0` tag of the private repository (your commits carry it as the author address).

## 2026-12-19 F21: What's new for 0.2, P11 and P12

- **Changed:** `whatsnew.mjs` gains a 0.2 section, newest first, with three entries (key, key scopes, reminder signs) and one example each; P7, which compiles every example, covers them. New tests in `playground/tests/pitch.spec.mjs`: **P11** (a key draws its signature, notes the key already alters have no printed sign, and changing `key G major` to `key C major` changes F from 66 to 65, read from compile's MIDI) and **P12** (bar 1's sharp is drawn plain, bar 2's natural is drawn between parentheses).
- **P12's selector (recorded as the contract asks):** Verovio draws a printed accidental as `g.accid` holding glyph `<use>` elements; a courtesy sign wraps the sign in the SMuFL parenthesis glyphs E26A and E26B (the natural is E261, the sharp E262). A key signature is `g.keySig` with one `g.keyAccid` per sign. Notes with no printed sign still have an empty `g.accid`, so the tests count only those that hold a glyph.
- **Harness:** `tools/verify.py` requires P1-P12 by name (was P1-P10), as the amended contract approves; the commit carries `approved-by: Marshall`.
- **Evidence:** `./verify` PASS 574/574 and `--selftest` PASS 2/2 at f300480. Mutation checks, run after a first invalid attempt (my shell did not rebuild the WebAssembly, so those tests ran on the unbroken build): with the key no longer altering plain letters, P11 fails; with courtesy signs switched off, P12 fails; both pass again once restored. I also looked at the What's new dialog in Chromium.
- **Surprise:** P11 and P12 passed the moment they were written, because F18 and F20 had already reached the playground through the WebAssembly build. Hence the mutation checks.
- **Next:** F22, no Feedback button and no email in the playground (P13; P6 deleted, P8 trimmed).

## 2026-12-19 F22: no feedback, no email address in the playground

- **Changed:** the Feedback link and all its code are gone from `index.html` and `app.mjs`; the address bar still follows edits after Share (now `followShare`). P6 is deleted and P8 trimmed to its Share half (approved, Q2). New **P13** (`privacy.spec.mjs`): no `#feedback`, no `mailto:` link, and no `mailto:` or email-shaped text in any served file Zhiyin writes, nor in Verovio's NOTICE. `tools/verify.py` now requires P1-P5 and P7-P13.
- **Q3:** Verovio's unmodified script holds six lookalike strings (MEI attribute names such as `att.beaming.vis@beam.rend`), so P13 as first written could never pass. Marshall chose option A: Verovio's two JavaScript files are not scanned. The contract's P13 row now says so.
- **Evidence:** `./verify` PASS 574/574 and `--selftest` PASS 2/2 at ee99b49. P13 was seen failing first (Feedback present), failed again with an address planted in `app.mjs`, and passes on the clean build.
- **Surprise:** my first P13 excluded Verovio by exact path, which never matched because files are served under `v0.1/verovio/`; fixed by matching the path's end.
- **Still true:** the playground's version label still says 0.1 until Gate B; the old address stays in git history (authored commits carry it).
- **Next:** all of F18-F22 pass. Run the evaluator, write `VERIFY.md`, then Gate B.

## 2026-12-19 F23: evaluation fixes (E01 to E04)

- **Changed:** one-line key scope now gives one E0211 (E01); E0210 names the real mistake for `key G major major`, `key g major` and `key G Major` (E02); a `{` on its own line gives one E0211 and its closing `}` adds no noise (E03); Core IR `validate` checks key spans, ordered, inside the staff, at most 7 accidentals (E04, spec invariant 6); the stale courtesy comment is fixed (E08). Six `016-*` fixtures; `016-E0210-natural` was dropped by Marshall.
- **Evidence:** `./verify` PASS 609/609 and `--selftest` PASS 2/2 at ef6c9c6. Every new snapshot was read and matches the approved table.
- **Surprise:** the table's IR message left out the "invalid Core IR: " prefix every IR error carries; Marshall chose to add it, and the contract row and fixture were corrected with his approval. `Major` and `g` reach `key_line` as other token kinds (an unknown word, a name), which is why they had fallen into the generic message.
- **Not changed (documented behaviour):** E05 to E07, the courtesy edge cases at a key change and for a sign equal to the key's own.
- **Next:** write VERIFY.md for Gate B.

## 2026-12-19 Gate B: version set to 0.2.0

- Marshall approved 0.2 ("I approve 0.2") after working through `VERIFY.md`. The workspace version is 0.2.0 and the playground heading says 0.2, so a build lands at `/v0.2/`.
- P5 asserted the 0.1 path, so it failed at the bump. At Marshall's choice it now derives `/v<major>.<minor>/#` from `Cargo.toml` (contract note added), so releases no longer need a test edit.
- Surprise: a playground server left running on port 4173 made 13 browser checks fail until Marshall stopped it; the harness reports that as a test failure, not as "port in use".
- No tag made: the `v0.2.0` tag (which triggers the deploy) waits for Marshall's request.

## 2026-12-19 History rewrite: private address removed

- At Marshall's request the author's personal email address was removed from all 106 commits (author, committer, two messages and old file contents), replaced by his GitHub noreply address, and `main` was force-pushed (old head ddb12ee, new head ab0a925). The final tree is identical.
- Every hash changed. The hashes quoted in `features.json` evidence and in some commit messages are the **old** ones; `loops/history-rewrite-map.txt` maps old to new.
- The first CI run after the push failed only at "Protected files changed only with approval", because that step compares against the pushed-over head's hash, which no longer exists. Later pushes compare against the new head.
- The old commits may stay reachable on GitHub by their hash until GitHub support removes them; any other clone must be re-cloned.
