# 0.1 progress log

Append-only. One entry per session: feature, what changed, evidence, anything surprising.

## 2026-11-29 · F01 harness · PASS

- Rust workspace: `zy-ir` (Core IR types, JSON form, `validate`), `zy-musicxml` (score reading), `zy-midi` (sound reading, 960 ticks per quarter), `zhiyin` (public `compile`, `lower_ir`), `zy-cli` (`zy build`).
- `./verify` runs layers 1–7 and 9; layer 8 (browser) arrives with F13. Report in `target/verify/report.md`.
- Independent checks in `tools/oracle.py`: xmllint with the vendored MusicXML 4.0 XSD; music21 9.5.0 reads the MusicXML and mido 1.3.3 reads the MIDI file, both compared with `expected.notes`; Verovio 6.4.1 renders.
- Protection: `tools/protect.py` as a git commit-msg hook (installed by `./verify`) and as a CI step.
- CI: `.github/workflows/verify.yml`, pinned to Rust 1.97.0.
- Fixture `000-harness`: a C major arpeggio (C4 E4 G4 C5, quarters, 4/4, tempo 120), built directly as Core IR because the parser arrives in F03. Its expectation was not in the contract; Marshall to review at Gate B.
- Evidence: `./verify` PASS 9/9.
- Surprises: the sandbox cannot download Rust toolchains, so `rust-toolchain.toml` follows the installed stable and CI pins 1.97.0. music21 renames parts after their part name, so the reader takes part ids from the MusicXML file itself. Until F04, the score prints a sign on every altered note.

## 2026-11-29 F02: harness self-test

- Added two `.selftest` fixtures: `000-harness-broken` (one wrong expected pitch, caught at layer 5) and `000-harness-broken-diagnostics` (invalid IR whose bar overflows, caught at layer 6).
- Added `crates/zhiyin/tests/harness_protection.rs`: in a throwaway git repo it proves the commit-msg hook blocks an unapproved expectation change, allows it with `approved-by: Marshall`, and allows only passes/evidence changes in features.json. It runs in layer 2 every time.
- Layer 7 (Verovio) renders 000-harness to score.svg.
- Evidence: `./verify` PASS 9/9, `./verify --selftest` PASS 2/2.
