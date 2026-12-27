# zhiyin: guide for agents

zhiyin is a text language: one `.zy` file compiles to an engraved score (MusicXML) and to sound (MIDI). Work happens in versions (0.1, 0.2, …). Each version has a contract approved by Marshall, and you implement it **one feature per session**.

## Every session

1. **Orient.** Read `loops/<version>/CONTRACT.md`, `features.json`, the last entries of `progress.md`, and `git log -10`. The current version is the newest folder under `loops/` whose `features.json` has a feature with `"passes": false`.
2. **Baseline.** Run `./verify`. If something that used to pass now fails, fixing that regression is this session's task.
3. **Select** the first feature with `"passes": false` whose `depends_on` features all pass.
4. **Fixture first.** Create its fixtures in `tests/fixtures/<id>/` (`input.zy`, plus `expected.notes` or `expected.diagnostics`), copying expected results **exactly** from the contract's section 6. Run `./verify` and watch them fail.
5. **Implement** the smallest change that makes them pass.
6. **Verify.** Run the full `./verify`. Everything must pass, not only the new fixtures. New snapshots: create them with `INSTA_UPDATE=always cargo test`, read every new `.snap` file, and confirm it shows what the contract says.
7. **Record.** In `features.json` set `"passes": true` and `"evidence"` to the commit and report (`"verify PASS 41/41 at <commit>"`). Append a short entry to `progress.md`: what changed, the evidence, anything surprising.
8. **Check for private data, then commit and push** with a message starting with the feature id (`F07: carried octave and length`), then end the session. Before committing, `git diff --cached | grep -E '^\+' | grep -E '[A-Za-z0-9._-]+@[A-Za-z0-9-]+\.[A-Za-z]{2,}'` must print nothing (see the rule below).

## Stop and ask Marshall

Write the question to `loops/<version>/QUESTIONS.md`, commit, push, and end the session when:

- the contract or spec is ambiguous or silent on something the feature needs;
- an approved expected result looks wrong;
- a test, snapshot, expectation or verification tool would have to change or be weakened;
- `compile(source)` or a Core IR invariant would change;
- a new dependency is needed;
- the same feature has failed `./verify` three times in the session.

## Rules

- **Never** edit approved expectations, snapshots, contracts or `tools/` to make a check pass. The commit-msg hook and CI block it unless the commit says `approved-by: Marshall`, and only Marshall gives that approval, in his own words, in the conversation.
- **Never** use `git commit --no-verify` or skip a layer.
- A feature passes only with a green `./verify`, never on your judgement.
- Keep Core IR values immutable: functions return new values.
- **Never** write Marshall's email address, or any personal contact detail, into any file or commit message: contracts, `loops/`, the spec, docs, code, tests and playground files included. Say "Marshall" or "the author". If a feature seems to need an address (a `mailto:` link, a contact field), stop and ask Marshall.

## Where things are

| Path | What |
| --- | --- |
| `crates/zy-ir` | Core IR types and invariants (`validate`) |
| `crates/zy-musicxml` | Score reading: Core IR to MusicXML |
| `crates/zy-midi` | Sound reading: Core IR to MIDI (960 ticks per quarter) |
| `crates/zhiyin` | `compile(source)`, the public entry point; snapshot tests (package `zhiyin-compiler`, `zhiyin` in code) |
| `crates/zy-cli` | The `zy` command (package `zhiyin`): `zy build <input> --out <dir>` and the others |
| `tests/fixtures/` | One folder per fixture; `.selftest` marks deliberately broken ones |
| `tests/snapshots/` | Approved snapshots |
| `tools/` | `verify.py`, `oracle.py` (independent checks), `protect.py` (approvals) |
| `loops/<version>/` | Contract, feature list, progress log, questions |
| `spec/` | Language specification (to be added) |

`./verify --fixture <id>` checks one fixture; `./verify --selftest` proves the harness still catches deliberate errors.
