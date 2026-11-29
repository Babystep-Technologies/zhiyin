//! Layer 3: snapshots of every stage for every fixture in tests/fixtures.
//!
//! New fixtures create new snapshots (reviewed at Gate B). A changed snapshot of
//! an approved fixture is a protected change and needs Marshall's approval.

use std::path::{Path, PathBuf};

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures")
}

fn input_of(dir: &Path) -> Option<PathBuf> {
    ["input.zy", "input.ir.json"]
        .iter()
        .map(|n| dir.join(n))
        .find(|p| p.exists())
}

#[test]
fn every_fixture_matches_its_snapshots() {
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(fixtures_dir())
        .expect("tests/fixtures exists")
        .map(|e| e.expect("readable entry").path())
        .filter(|p| p.is_dir() && !p.join(".selftest").exists())
        .collect();
    dirs.sort();
    assert!(!dirs.is_empty(), "no fixtures found");

    let mut settings = insta::Settings::clone_current();
    settings.set_snapshot_path("../../../tests/snapshots");
    settings.set_prepend_module_to_snapshot(false);
    settings.bind(|| {
        for dir in dirs {
            let id = dir.file_name().unwrap().to_string_lossy().to_string();
            let input =
                input_of(&dir).unwrap_or_else(|| panic!("{id}: no input.zy or input.ir.json"));
            let out = zhiyin::build_file(&input).expect("readable input");
            insta::assert_snapshot!(format!("{id}__diagnostics"), out.diagnostics_json());
            if let Some(ir) = &out.ir {
                insta::assert_snapshot!(format!("{id}__ir"), ir.to_json());
                insta::assert_snapshot!(format!("{id}__midi"), zy_midi_dump(ir));
            }
            if let Some(xml) = &out.musicxml {
                insta::assert_snapshot!(format!("{id}__musicxml"), xml);
            }
        }
    });
}

fn zy_midi_dump(ir: &zy_ir::Piece) -> String {
    zy_midi::dump(ir)
}
