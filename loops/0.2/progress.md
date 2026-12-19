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
